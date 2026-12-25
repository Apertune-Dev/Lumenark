//! Decodes HEVC pictures with the Windows Imaging Component. It needs two extensions from the
//! Microsoft Store, which many computers already have.
#![allow(unsafe_code)]

use std::sync::OnceLock;

use image::{DynamicImage, ImageBuffer};
use windows::Win32::Graphics::Imaging::{
    CLSID_WICImagingFactory, GUID_WICPixelFormat48bppRGB, IWICImagingFactory,
    WICBitmapDitherTypeNone, WICBitmapPaletteTypeCustom, WICDecodeMetadataCacheOnDemand,
};
use windows::Win32::System::Com::{
    CLSCTX_INPROC_SERVER, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize,
};
use windows::core::HRESULT;

use crate::HeifError;

const MISSING: &str = "HEIC photos need “HEIF Image Extensions” and “HEVC Video Extensions” from \
    the Microsoft Store. Then restart the app";

/// Windows does not know the format, or cannot decode it.
const NO_DECODER: [HRESULT; 4] = [
    // WINCODEC_ERR_COMPONENTNOTFOUND, WINCODEC_ERR_UNKNOWNIMAGEFORMAT
    HRESULT(0x88982F50_u32.cast_signed()),
    HRESULT(0x88982F07_u32.cast_signed()),
    // MF_E_TOPO_CODEC_NOT_FOUND, MF_E_INVALIDMEDIATYPE
    HRESULT(0xC00D5212_u32.cast_signed()),
    HRESULT(0xC00D36B4_u32.cast_signed()),
];

fn failure(error: windows::core::Error) -> HeifError {
    if NO_DECODER.contains(&error.code()) {
        HeifError::MissingDecoder(MISSING)
    } else {
        HeifError::Decoder(error.message())
    }
}

/// Ends the use of COM on this thread.
struct Com;

impl Com {
    fn start() -> Option<Self> {
        // SAFETY: Every success is followed by one `CoUninitialize` on the same thread.
        // It fails if the thread already uses COM in another way, which works as well.
        unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
            .is_ok()
            .then_some(Self)
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        // SAFETY: Follows a successful `CoInitializeEx`.
        unsafe { CoUninitialize() };
    }
}

/// Decodes a very small photo once, because Windows only finds out while decoding. Nothing is wrong
/// with this photo, so any error means that the decoder is missing.
pub fn check() -> Result<(), HeifError> {
    const SAMPLE: &[u8] = include_bytes!("sample.heic");
    static RESULT: OnceLock<Result<(), HeifError>> = OnceLock::new();

    let decode_sample = || match decode(SAMPLE) {
        Ok(_) => Ok(()),
        Err(e) => {
            tracing::info!(error = %e, "Windows cannot decode HEIC photos");
            Err(HeifError::MissingDecoder(MISSING))
        }
    };
    RESULT.get_or_init(decode_sample).clone()
}

/// Decode the main picture of `file` with 16 bits per channel.
pub fn decode(file: &[u8]) -> Result<DynamicImage, HeifError> {
    let _com = Com::start();
    let (width, height, numbers) = read(file).map_err(failure)?;
    ImageBuffer::from_raw(width, height, numbers)
        .map(DynamicImage::ImageRgb16)
        .ok_or(HeifError::Damaged)
}

fn read(file: &[u8]) -> windows::core::Result<(u32, u32, Vec<u16>)> {
    // SAFETY: COM is ready on this thread. The file exists until the end of the function, longer
    // than the stream that uses it. The buffer has as many bytes as the size and the format need.
    unsafe {
        let factory: IWICImagingFactory =
            CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?;
        let stream = factory.CreateStream()?;
        stream.InitializeFromMemory(file)?;
        let decoder = factory.CreateDecoderFromStream(
            &stream,
            std::ptr::null(),
            WICDecodeMetadataCacheOnDemand,
        )?;
        let frame = decoder.GetFrame(0)?;
        let converter = factory.CreateFormatConverter()?;
        converter.Initialize(
            &frame,
            &GUID_WICPixelFormat48bppRGB,
            WICBitmapDitherTypeNone,
            None,
            0.0,
            WICBitmapPaletteTypeCustom,
        )?;
        let (mut width, mut height) = (0, 0);
        converter.GetSize(&mut width, &mut height)?;
        let row = width as usize * 3;
        let mut numbers = vec![0_u16; row * height as usize];
        // One call can only fill 4 GB. This also keeps other limits away.
        for (y, row) in (0..).zip(numbers.chunks_exact_mut(row.max(1))) {
            let area = windows::Win32::Graphics::Imaging::WICRect {
                X: 0,
                Y: y,
                Width: width.cast_signed(),
                Height: 1,
            };
            let bytes = std::slice::from_raw_parts_mut(row.as_mut_ptr().cast(), row.len() * 2);
            converter.CopyPixels(&area, bytes.len() as u32, bytes)?;
        }
        Ok((width, height, numbers))
    }
}
