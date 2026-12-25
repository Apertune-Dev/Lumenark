//! Decodes HEVC pictures with libheif, which is loaded when it is needed. It is under the LGPL,
//! and its decoder is a separate package in many distributions because of patents.
#![allow(unsafe_code)]

use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::{null, null_mut};
use std::sync::OnceLock;

use image::{DynamicImage, ImageBuffer};
use libloading::Library;

use crate::HeifError;

const MISSING: &str = "HEIC photos need libheif with a decoder for HEVC. On Fedora, install \
    libheif-freeworld from RPM Fusion; on Ubuntu and Debian, libheif1 and \
    libheif-plugin-libde265. Then restart the app";

/// Types whose content is only known to the library.
#[repr(C)]
struct Context {
    _private: [u8; 0],
}

#[repr(C)]
struct Handle {
    _private: [u8; 0],
}

#[repr(C)]
struct Image {
    _private: [u8; 0],
}

#[repr(C)]
struct Status {
    code: c_int,
    detail: c_int,
    /// Belongs to the library.
    message: *const c_char,
}

const HEVC: c_int = 1;
const COLORSPACE_RGB: c_int = 1;
const CHROMA_RGB_8: c_int = 10;
/// Two bytes per number, the lower one first.
const CHROMA_RGB_16: c_int = 14;
const CHANNEL_ALL: c_int = 10;
const UNSUPPORTED_CODEC: c_int = 3000;

macro_rules! functions {
    ($($name:ident($($argument:ty),*) $(-> $result:ty)?;)*) => {
        /// The functions of the library. They exist since version 1.13.
        struct Api {
            $($name: unsafe extern "C" fn($($argument),*) $(-> $result)?,)*
        }

        impl Api {
            /// # Safety
            ///
            /// `library` must be libheif with the interface of version 1, and must stay loaded as
            /// long as the functions are used.
            unsafe fn new(library: &Library) -> Result<Self, libloading::Error> {
                Ok(Self {
                    // SAFETY: the caller promises that the functions have these types.
                    $($name: unsafe {
                        *library.get(concat!(stringify!($name), "\0").as_bytes())?
                    },)*
                })
            }
        }
    };
}

functions! {
    heif_init(*mut c_void) -> Status;
    heif_have_decoder_for_format(c_int) -> c_int;
    heif_context_alloc() -> *mut Context;
    heif_context_free(*mut Context);
    heif_context_read_from_memory_without_copy(
        *mut Context, *const c_void, usize, *const c_void
    ) -> Status;
    heif_context_get_primary_image_handle(*mut Context, *mut *mut Handle) -> Status;
    heif_image_handle_release(*const Handle);
    heif_image_handle_get_luma_bits_per_pixel(*const Handle) -> c_int;
    heif_decode_image(*const Handle, *mut *mut Image, c_int, c_int, *const c_void) -> Status;
    heif_image_release(*const Image);
    heif_image_get_width(*const Image, c_int) -> c_int;
    heif_image_get_height(*const Image, c_int) -> c_int;
    heif_image_get_bits_per_pixel_range(*const Image, c_int) -> c_int;
    heif_image_get_plane_readonly(*const Image, c_int, *mut c_int) -> *const u8;
}

struct Loaded {
    api: Api,
    _library: Library,
}

/// The library stays loaded, because loading it takes time.
fn load() -> Option<&'static Api> {
    static LOADED: OnceLock<Option<Loaded>> = OnceLock::new();

    let loaded = LOADED.get_or_init(|| {
        // SAFETY: Loading the library only runs its own preparations, which have no requirements.
        let library = unsafe { Library::new("libheif.so.1") }
            .inspect_err(|e| tracing::info!(error = %e, "libheif is not available"))
            .ok()?;
        // SAFETY: The name of the file contains the version of the interface. The library is kept
        // together with the functions.
        let api = unsafe { Api::new(&library) }
            .inspect_err(|e| tracing::warn!(error = %e, "libheif is too old"))
            .ok()?;
        // SAFETY: Null stands for the usual parameters. This also loads its decoders.
        let status = unsafe { (api.heif_init)(null_mut()) };
        check_status(&status).ok()?;
        Some(Loaded {
            api,
            _library: library,
        })
    });
    loaded.as_ref().map(|loaded| &loaded.api)
}

fn check_status(status: &Status) -> Result<(), HeifError> {
    if status.code == 0 {
        return Ok(());
    }
    if status.detail == UNSUPPORTED_CODEC {
        return Err(HeifError::MissingDecoder(MISSING));
    }
    if status.message.is_null() {
        return Err(HeifError::Decoder(format!("libheif error {}", status.code)));
    }
    // SAFETY: The message is a text that ends with zero, and exists until the next call.
    let message = unsafe { CStr::from_ptr(status.message) };
    Err(HeifError::Decoder(message.to_string_lossy().into_owned()))
}

fn api() -> Result<&'static Api, HeifError> {
    let api = load().ok_or(HeifError::MissingDecoder(MISSING))?;
    // SAFETY: The function has no requirements after `heif_init`.
    if unsafe { (api.heif_have_decoder_for_format)(HEVC) } == 0 {
        return Err(HeifError::MissingDecoder(MISSING));
    }
    Ok(api)
}

pub fn check() -> Result<(), HeifError> {
    api().map(|_| ())
}

/// Calls a function for an object when it is dropped.
struct Owned<T> {
    object: *mut T,
    free: unsafe extern "C" fn(*const T),
}

impl<T> Drop for Owned<T> {
    fn drop(&mut self) {
        if !self.object.is_null() {
            // SAFETY: The object is from the library, and not used afterwards.
            unsafe { (self.free)(self.object) };
        }
    }
}

struct OwnedContext(*mut Context, &'static Api);

impl Drop for OwnedContext {
    fn drop(&mut self) {
        // SAFETY: The context is from the library, and not used afterwards. Null is allowed.
        unsafe { (self.1.heif_context_free)(self.0) };
    }
}

/// Decode the main picture of `file`, with 16 bits per channel if it has more than 8.
pub fn decode(file: &[u8]) -> Result<DynamicImage, HeifError> {
    let api = api()?;
    // SAFETY: All pointers are from the library or valid during the calls. The file and the
    // context exist longer than what is made from them.
    unsafe {
        let context = OwnedContext((api.heif_context_alloc)(), api);
        if context.0.is_null() {
            return Err(HeifError::Decoder("out of memory".to_string()));
        }
        let read = api.heif_context_read_from_memory_without_copy;
        check_status(&read(context.0, file.as_ptr().cast(), file.len(), null()))?;

        let mut handle = Owned {
            object: null_mut(),
            free: api.heif_image_handle_release,
        };
        let get = api.heif_context_get_primary_image_handle;
        check_status(&get(context.0, &raw mut handle.object))?;

        let is_large = (api.heif_image_handle_get_luma_bits_per_pixel)(handle.object) > 8;
        let chroma = if is_large {
            CHROMA_RGB_16
        } else {
            CHROMA_RGB_8
        };
        let mut image = Owned {
            object: null_mut(),
            free: api.heif_image_release,
        };
        check_status(&(api.heif_decode_image)(
            handle.object,
            &raw mut image.object,
            COLORSPACE_RGB,
            chroma,
            null(),
        ))?;
        copy(api, image.object, is_large)
    }
}

/// # Safety
///
/// `image` must be a decoded image of the library, with all channels in one plane. They must have
/// 2 bytes if it `is_large`, and otherwise 1.
unsafe fn copy(api: &Api, image: *const Image, is_large: bool) -> Result<DynamicImage, HeifError> {
    let mut stride = 0;
    // SAFETY: The caller promises that the image is valid.
    let (width, height, bits, pixels) = unsafe {
        (
            (api.heif_image_get_width)(image, CHANNEL_ALL),
            (api.heif_image_get_height)(image, CHANNEL_ALL),
            (api.heif_image_get_bits_per_pixel_range)(image, CHANNEL_ALL),
            (api.heif_image_get_plane_readonly)(image, CHANNEL_ALL, &raw mut stride),
        )
    };
    let (Ok(width), Ok(height), Ok(stride)) = (
        u32::try_from(width),
        u32::try_from(height),
        usize::try_from(stride),
    ) else {
        return Err(HeifError::Damaged);
    };
    let length = width as usize * 3 * if is_large { 2 } else { 1 };
    if pixels.is_null() || stride < length || height == 0 {
        return Err(HeifError::Damaged);
    }
    let rows = (0..height as usize).map(|y| {
        // SAFETY: The plane has `height` rows with `stride` bytes between them, which are at least
        // as long as the pixels. They exist as long as the image.
        unsafe { std::slice::from_raw_parts(pixels.add(y * stride), length) }
    });
    let image = if is_large {
        if !(9..=16).contains(&bits) {
            return Err(HeifError::Damaged);
        }
        let highest = (1_u32 << bits) - 1;
        let mut numbers = Vec::with_capacity(width as usize * 3 * height as usize);
        for row in rows {
            let (row, _) = row.as_chunks();
            numbers.extend(row.iter().map(|bytes| {
                let number = u32::from(u16::from_le_bytes(*bytes)).min(highest);
                ((number * 65535 + highest / 2) / highest) as u16
            }));
        }
        ImageBuffer::from_raw(width, height, numbers).map(DynamicImage::ImageRgb16)
    } else {
        let mut numbers = Vec::with_capacity(length * height as usize);
        rows.for_each(|row| numbers.extend_from_slice(row));
        ImageBuffer::from_raw(width, height, numbers).map(DynamicImage::ImageRgb8)
    };
    image.ok_or(HeifError::Damaged)
}
