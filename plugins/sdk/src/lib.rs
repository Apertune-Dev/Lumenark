//! For writing plugins for Lumenark in Rust.
//!
//! A plugin is a function that changes an [`Image`], and a manifest in JSON:
//!
//! ```ignore
//! use lumenark_plugin_sdk::{Image, plugin};
//!
//! plugin!("manifest.json", darken);
//!
//! fn darken(image: &mut Image, values: &[f32]) {
//!     for pixel in image.pixels.iter_mut() {
//!         for light in &mut pixel[..3] {
//!             *light *= 1.0 - values[0] / 100.0;
//!         }
//!     }
//! }
//! ```
//!
//! `docs/plugins.md` in the repository of Lumenark describes the manifest.

/// A part of a photo. Lumenark divides photos to use all processor cores.
pub struct Image<'a> {
    pub width: usize,
    pub height: usize,
    /// Red, green, blue, and opacity, row by row.
    ///
    /// Colors are linear light with the primaries of sRGB. White is 1, but light can be brighter,
    /// and colors outside of sRGB have negative values. Changes of the opacity are ignored.
    pub pixels: &'a mut [[f32; 4]],
    /// Pixels here for each pixel of the photo. Previews are smaller than the photo, so distances
    /// and sizes must be multiplied by this.
    pub scale: f32,
    /// Where the top left corner is in the cropped photo, in its pixels.
    pub origin: [f32; 2],
    /// Width and height of the cropped photo in its pixels.
    pub photo: [f32; 2],
}

impl Image<'_> {
    /// Where the center of a pixel is in the cropped photo, from 0 to 1 for both axes.
    pub fn position(&self, x: usize, y: usize) -> [f32; 2] {
        let at = |axis: usize, index: usize| {
            (self.origin[axis] + (index as f32 + 0.5) / self.scale) / self.photo[axis]
        };
        [at(0, x), at(1, y)]
    }
}

/// How bright linear light with the primaries of sRGB is.
pub fn luminance([red, green, blue, _]: [f32; 4]) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

/// Convert linear light to sRGB, in which equal steps look equal.
pub fn encode(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
}

/// The reverse of [`encode`].
pub fn decode(value: f32) -> f32 {
    if value <= 0.040_45 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// Make a plugin from a manifest, whose path is relative to the source file, and a function
/// `fn(&mut Image, &[f32])`. It gets the values of all parameters in the order of the manifest.
#[macro_export]
macro_rules! plugin {
    ($manifest:literal, $run:path) => {
        #[cfg_attr(target_arch = "wasm32", unsafe(link_section = "lumenark-plugin"))]
        #[used]
        static LUMENARK_MANIFEST: [u8; include_bytes!($manifest).len()] =
            *include_bytes!($manifest);

        // Checks the type, also when testing without WebAssembly.
        const _: fn(&mut $crate::Image, &[f32]) = $run;

        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        extern "C" fn lumenark_allocate(size: usize) -> *mut u8 {
            $crate::allocate(size)
        }

        /// # Safety
        ///
        /// Lumenark calls it with memory from `lumenark_allocate`.
        #[cfg(target_arch = "wasm32")]
        #[unsafe(no_mangle)]
        unsafe extern "C" fn lumenark_run(
            pixels: *mut [f32; 4],
            width: usize,
            height: usize,
            place: *const [f32; 5],
            values: *const f32,
            value_count: usize,
        ) -> u32 {
            let run: fn(&mut $crate::Image, &[f32]) = $run;
            // SAFETY: Lumenark filled all three with these sizes, and does not use them before
            // this function returns.
            unsafe {
                $crate::run(run, pixels, [width, height], place, values, value_count);
            }
            0
        }
    };
}

/// Get memory that is never freed, because Lumenark starts the plugin again for every image.
#[doc(hidden)]
pub fn allocate(size: usize) -> *mut u8 {
    // 16 bytes each, for the alignment of pixels.
    let mut memory = Vec::<u128>::with_capacity(size.div_ceil(16).max(1));
    let address = memory.as_mut_ptr();
    std::mem::forget(memory);
    address.cast()
}

/// # Safety
///
/// All pointers must come from `allocate`, not overlap, and have initialized content of the
/// given sizes.
#[doc(hidden)]
pub unsafe fn run(
    run: fn(&mut Image, &[f32]),
    pixels: *mut [f32; 4],
    [width, height]: [usize; 2],
    place: *const [f32; 5],
    values: *const f32,
    value_count: usize,
) {
    // Lumenark does this to check whether a plugin starts.
    if width == 0 || height == 0 {
        return;
    }
    // SAFETY: the caller guarantees it.
    let (pixels, place, values) = unsafe {
        (
            std::slice::from_raw_parts_mut(pixels, width * height),
            *place,
            std::slice::from_raw_parts(values, value_count),
        )
    };
    let [scale, left, top, photo_width, photo_height] = place;
    let mut image = Image {
        width,
        height,
        pixels,
        scale,
        origin: [left, top],
        photo: [photo_width, photo_height],
    };
    run(&mut image, values);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_run() {
        let floats = |values: &[f32]| {
            let address = allocate(size_of_val(values)).cast::<f32>();
            // SAFETY: there is enough memory, and it is aligned.
            unsafe { address.copy_from_nonoverlapping(values.as_ptr(), values.len()) };
            address
        };
        let pixels = floats(&[1.0; 8]).cast::<[f32; 4]>();
        let place = floats(&[0.5, 10.0, 0.0, 14.0, 2.0]).cast();
        let values = floats(&[3.0]);
        let gain = |image: &mut Image, values: &[f32]| {
            assert_eq!(image.position(0, 0), [11.0 / 14.0, 0.5]);
            image.pixels[1][0] *= values[0];
        };
        // SAFETY: the memory comes from `allocate` and is initialized.
        let result = unsafe {
            run(gain, pixels, [2, 1], place, values, 1);
            *pixels.add(1)
        };
        assert_eq!(result, [3.0, 1.0, 1.0, 1.0]);
    }

    #[test]
    fn test_encode() {
        for light in [0.0, 0.001, 0.2, 1.0, 3.0] {
            assert!((decode(encode(light)) - light).abs() < 1e-5);
        }
    }
}
