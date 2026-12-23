//! Pixels in linear light, with enough precision for editing (ADR-018).

use half::f16;
use image::{DynamicImage, ImageBuffer, Rgba, RgbaImage};
use lumenark_core::ColorSpace;

use crate::color::decode;
use crate::parallel::{for_each_part, for_each_row};
use crate::profile::{Decoder, Encoder, FileProfile, Profile, convert_to_pro_photo};

/// An image with 16 bits per channel.
pub type Rgba16Image = ImageBuffer<Rgba<u16>, Vec<u16>>;

/// Red, green, blue, and alpha.
pub type Pixel = [f16; 4];

/// An image in linear light with 16-bit floating point numbers.
///
/// White is 1. Brighter light is kept, and so are colors outside of sRGB, which have
/// negative values.
#[derive(Clone, PartialEq)]
pub struct LinearImage {
    width: u32,
    height: u32,
    pixels: Vec<Pixel>,
}

impl LinearImage {
    /// An image that is black and transparent.
    pub fn new(width: u32, height: u32) -> Self {
        Self {
            width,
            height,
            pixels: vec![Pixel::default(); width as usize * height as usize],
        }
    }

    /// `None` if the number of pixels does not match the size.
    pub(crate) fn from_pixels(width: u32, height: u32, pixels: Vec<Pixel>) -> Option<Self> {
        (pixels.len() == width as usize * height as usize).then_some(Self {
            width,
            height,
            pixels,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Width and height.
    pub fn dimensions(&self) -> (u32, u32) {
        (self.width, self.height)
    }

    /// Linear light and alpha of one pixel.
    pub fn get(&self, x: u32, y: u32) -> [f32; 4] {
        self.pixels[y as usize * self.width as usize + x as usize].map(f16::to_f32)
    }

    pub(crate) fn pixels(&self) -> &[Pixel] {
        &self.pixels
    }

    pub(crate) fn pixels_mut(&mut self) -> &mut [Pixel] {
        &mut self.pixels
    }

    /// Call `f` with the number and pixels of every row, using all CPU cores.
    pub(crate) fn for_each_row<S: Default>(
        &mut self,
        f: impl Fn(u32, &mut [Pixel], &mut S) + Sync,
    ) {
        for_each_row(&mut self.pixels, self.width, f);
    }

    /// Copy `tile` to the position `[x, y]`, without the part that does not fit.
    pub(crate) fn copy_tile(&mut self, tile: &Self, [x, y]: [u32; 2]) {
        let start = x as usize;
        let length = tile.width.min(self.width - x) as usize;
        let rows = self.pixels.chunks_exact_mut(self.width as usize);
        let tile_rows = tile.pixels.chunks_exact(tile.width as usize);
        for (from, to) in tile_rows.zip(rows.skip(y as usize)) {
            to[start..start + length].copy_from_slice(&from[..length]);
        }
    }

    /// Reduce the size by averaging light. Never enlarges.
    pub fn reduced_to(&self, width: u32, height: u32) -> Self {
        let size = [width.clamp(1, self.width), height.clamp(1, self.height)];
        // The pixels that one pixel of the result covers.
        let range = |index: u32, from: u32, to: u32| {
            let edge = |index: u32| (u64::from(index) * u64::from(from) / u64::from(to)) as u32;
            edge(index)..edge(index + 1)
        };
        let mut result = Self::new(size[0], size[1]);
        result.for_each_row(|y, row, _: &mut ()| {
            let lines = range(y, self.height, size[1]);
            for (x, pixel) in (0..).zip(row) {
                let columns = range(x, self.width, size[0]);
                let mut sum = [0.0; 4];
                for line in lines.clone() {
                    for column in columns.clone() {
                        let values = self.get(column, line);
                        sum = std::array::from_fn(|i| sum[i] + values[i]);
                    }
                }
                let count = (lines.len() * columns.len()) as f32;
                *pixel = sum.map(|sum| f16::from_f32(sum / count));
            }
        });
        result
    }

    /// From the numbers in a file.
    pub(crate) fn from_file(image: DynamicImage, profile: &FileProfile) -> Option<Self> {
        let is_16_bit = image.color().bytes_per_pixel() > image.color().channel_count();
        Some(match profile {
            FileProfile::Simple(profile) if is_16_bit => {
                from_integers(&image.into_rgba16(), &Decoder::new(profile, u16::MAX))
            }
            FileProfile::Simple(profile) => {
                from_integers(&image.into_rgba8(), &Decoder::new(profile, u8::MAX.into()))
            }
            FileProfile::Tables(profile) => {
                let image = image.into_rgba16();
                let (width, height) = image.dimensions();
                let pixels = convert_to_pro_photo(profile, &image)?;
                let profile = Profile::of(ColorSpace::ProPhotoRgb);
                from_integers(
                    &Rgba16Image::from_raw(width, height, pixels)?,
                    &Decoder::new(&profile, u16::MAX),
                )
            }
        })
    }

    /// Encode as sRGB with 8 bits per channel. Clips other colors.
    pub fn to_rgba8(&self) -> RgbaImage {
        self.encode_8(Encoder::srgb())
    }

    /// Raw linear light as 32-bit floats, for resampling.
    ///
    /// Values are in linear ProPhoto RGB, which can hold negative and
    /// greater-than-one values. Alpha is linear 0.0–1.0.
    pub fn to_rgba32f(&self) -> image::Rgba32FImage {
        let mut result = image::Rgba32FImage::new(self.width, self.height);
        let (pixels, _) = result.as_chunks_mut::<4>();
        for_each_row(pixels, self.width, |y, row, _: &mut ()| {
            let source = &self.pixels[y as usize * self.width as usize..];
            for (result, pixel) in row.iter_mut().zip(source) {
                *result = pixel.map(f16::to_f32);
            }
        });
        result
    }

    /// From raw linear light 32-bit floats, as produced by [`Self::to_rgba32f`].
    pub fn from_rgba32f(image: image::Rgba32FImage) -> Self {
        let (width, height) = image.dimensions();
        let mut result = Self::new(width, height);
        let (pixels, _) = image.as_raw().as_chunks::<4>();
        result.for_each_row(|y, row, _: &mut ()| {
            for (pixel, numbers) in row.iter_mut().zip(&pixels[y as usize * width as usize..]) {
                *pixel = numbers.map(f16::from_f32);
            }
        });
        result
    }

    pub(crate) fn encode_8(&self, encoder: &Encoder) -> RgbaImage {
        self.convert(encoder, |value| (value * 255.0).round() as u8)
    }

    /// Encode as flat sRGB RGBA f32 values (0.0–1.0).
    /// Used by the soft proof transform, which operates on sRGB-encoded numbers.
    pub(crate) fn encode_srgb_f32(&self) -> Vec<f32> {
        self.encode_f32(Encoder::srgb())
    }

    /// Encode as flat RGBA f32 values (0.0–1.0) using the given encoder.
    fn encode_f32(&self, encoder: &Encoder) -> Vec<f32> {
        let mut result = vec![0.0f32; self.width as usize * self.height as usize * 4];
        let (pixels, _) = result.as_chunks_mut::<4>();
        for_each_row(pixels, self.width, |y, row, _: &mut ()| {
            let source = &self.pixels[y as usize * self.width as usize..];
            for (result, pixel) in row.iter_mut().zip(source) {
                let [r, g, b, a] = pixel.map(f16::to_f32);
                let [r, g, b] = encoder.apply([r, g, b]);
                *result = [r, g, b, a.clamp(0.0, 1.0)];
            }
        });
        result
    }

    /// Build a `LinearImage` from flat sRGB RGBA f32 values (0.0–1.0).
    /// The inverse of [`Self::encode_srgb_f32`].
    pub(crate) fn from_srgb_f32(width: u32, height: u32, pixels: &[f32]) -> Option<Self> {
        if pixels.len() != width as usize * height as usize * 4 {
            return None;
        }
        let mut result = Self::new(width, height);
        let (chunks, _) = pixels.as_chunks::<4>();
        for_each_row(&mut result.pixels, width, |y, row, _: &mut ()| {
            for (pixel, numbers) in row.iter_mut().zip(&chunks[y as usize * width as usize..]) {
                let [r, g, b, a] = *numbers;
                *pixel = [
                    f16::from_f32(decode(r.clamp(0.0, 1.0))),
                    f16::from_f32(decode(g.clamp(0.0, 1.0))),
                    f16::from_f32(decode(b.clamp(0.0, 1.0))),
                    f16::from_f32(a.clamp(0.0, 1.0)),
                ];
            }
        });
        Some(result)
    }

    pub(crate) fn encode_16(&self, encoder: &Encoder) -> Rgba16Image {
        self.convert(encoder, |value| (value * 65535.0).round() as u16)
    }

    /// `quantize` gets values from 0 to 1.
    fn convert<T>(
        &self,
        encoder: &Encoder,
        quantize: impl Fn(f32) -> T + Sync,
    ) -> ImageBuffer<Rgba<T>, Vec<T>>
    where
        T: Send,
        Rgba<T>: image::Pixel<Subpixel = T>,
    {
        let mut result = ImageBuffer::new(self.width, self.height);
        let (pixels, _) = result.as_chunks_mut::<4>();
        for_each_row(pixels, self.width, |y, row, _: &mut ()| {
            let source = &self.pixels[y as usize * self.width as usize..];
            for (result, pixel) in row.iter_mut().zip(source) {
                let [r, g, b, a] = pixel.map(f16::to_f32);
                let [r, g, b] = encoder.apply([r, g, b]);
                *result = [r, g, b, a.clamp(0.0, 1.0)].map(&quantize);
            }
        });
        result
    }

    pub(crate) fn is_opaque(&self) -> bool {
        for_each_part(&self.pixels, |part| {
            part.iter().all(|pixel| pixel[3] >= f16::ONE)
        })
        .into_iter()
        .all(|is_opaque| is_opaque)
    }
}

impl std::fmt::Debug for LinearImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LinearImage({}×{})", self.width, self.height)
    }
}

/// From sRGB.
impl From<RgbaImage> for LinearImage {
    fn from(image: RgbaImage) -> Self {
        from_integers(&image, &Decoder::srgb(u8::MAX.into()))
    }
}

/// From sRGB.
impl From<Rgba16Image> for LinearImage {
    fn from(image: Rgba16Image) -> Self {
        from_integers(&image, &Decoder::srgb(u16::MAX))
    }
}

fn from_integers<T>(image: &ImageBuffer<Rgba<T>, Vec<T>>, decoder: &Decoder) -> LinearImage
where
    T: image::Primitive + Into<u16> + Sync,
    Rgba<T>: image::Pixel<Subpixel = T>,
{
    let (width, height) = image.dimensions();
    let highest: u16 = T::DEFAULT_MAX_VALUE.into();
    let mut result = LinearImage::new(width, height);
    let (pixels, _) = image.as_raw().as_chunks::<4>();
    result.for_each_row(|y, row, _: &mut ()| {
        for (pixel, numbers) in row.iter_mut().zip(&pixels[y as usize * width as usize..]) {
            let [r, g, b, a]: [u16; 4] = numbers.map(Into::into);
            let [r, g, b] = decoder.apply([r, g, b].map(usize::from));
            *pixel = [r, g, b, f32::from(a) / f32::from(highest)].map(f16::from_f32);
        }
    });
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_8_bit_images_stay_exactly_the_same() {
        let image = RgbaImage::from_fn(256, 2, |x, y| {
            let value = x as u8;
            Rgba([
                value,
                255 - value,
                value / 2,
                if y == 0 { 255 } else { value },
            ])
        });
        assert_eq!(LinearImage::from(image.clone()).to_rgba8(), image);
    }

    #[test]
    fn test_16_bit_images_keep_fine_steps() {
        let image = Rgba16Image::from_fn(65536 / 8, 1, |x, _| {
            let value = (x * 8) as u16;
            Rgba([value, value, value, u16::MAX])
        });
        let result = LinearImage::from(image.clone()).encode_16(Encoder::srgb());
        let errors = image.iter().zip(result.iter()).map(|(a, b)| a.abs_diff(*b));
        // Much finer than a step of an 8-bit image, which is 257.
        assert!(errors.max().unwrap() <= 16);
    }

    #[test]
    fn test_out_of_range_values_are_clipped() {
        let pixel = [2.0, -1.0, f32::NAN, 1.0].map(f16::from_f32);
        let image = LinearImage::from_pixels(1, 1, vec![pixel]).unwrap();
        assert_eq!(image.get(0, 0)[0], 2.0);
        assert_eq!(image.to_rgba8().as_raw(), &[255, 0, 0, 255]);
        assert_eq!(
            image.encode_16(Encoder::srgb()).as_raw(),
            &[65535, 0, 0, 65535]
        );
        assert!(LinearImage::from_pixels(2, 1, vec![pixel]).is_none());
    }

    #[test]
    fn test_reducing_averages_light() {
        let stripes = RgbaImage::from_fn(9, 4, |x, _| {
            let value = if x % 2 == 0 { 255 } else { 0 };
            Rgba([value, value, value, 255])
        });
        let image = LinearImage::from(stripes);
        let reduced = image.reduced_to(4, 2);
        assert_eq!(reduced.dimensions(), (4, 2));
        assert_eq!(reduced.get(0, 0), [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(image.reduced_to(100, 2).dimensions(), (9, 2));
    }
}
