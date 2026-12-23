//! Pixels in linear light, with enough precision for editing (ADR-018).

use std::sync::LazyLock;

use half::f16;
use image::{ImageBuffer, Rgba, RgbaImage};

use crate::color::{decode, encode};
use crate::parallel::for_each_row;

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

    /// Encode as sRGB with 8 bits per channel. Clips to the range from black to white.
    pub fn to_rgba8(&self) -> RgbaImage {
        static TABLE: LazyLock<Table<u8>> =
            LazyLock::new(|| Table::new(|value| (value * 255.0).round() as u8));
        TABLE.convert(self)
    }

    /// Like [`Self::to_rgba8`], with 16 bits per channel.
    pub fn to_rgba16(&self) -> Rgba16Image {
        static TABLE: LazyLock<Table<u16>> =
            LazyLock::new(|| Table::new(|value| (value * 65535.0).round() as u16));
        TABLE.convert(self)
    }
}

impl std::fmt::Debug for LinearImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "LinearImage({}×{})", self.width, self.height)
    }
}

impl From<RgbaImage> for LinearImage {
    fn from(image: RgbaImage) -> Self {
        let table: Vec<f16> = (0..=u8::MAX)
            .map(|value| f16::from_f32(decode(f32::from(value) / 255.0)))
            .collect();
        let alpha = |value: u8| f16::from_f32(f32::from(value) / 255.0);
        from_integers(
            image.dimensions(),
            &image,
            |value| table[usize::from(value)],
            alpha,
        )
    }
}

impl From<Rgba16Image> for LinearImage {
    fn from(image: Rgba16Image) -> Self {
        let table: Vec<f16> = (0..=u16::MAX)
            .map(|value| f16::from_f32(decode(f32::from(value) / 65535.0)))
            .collect();
        let alpha = |value: u16| f16::from_f32(f32::from(value) / 65535.0);
        from_integers(
            image.dimensions(),
            &image,
            |value| table[usize::from(value)],
            alpha,
        )
    }
}

fn from_integers<T: Copy + Sync>(
    (width, height): (u32, u32),
    pixels: &[T],
    color: impl Fn(T) -> f16 + Sync,
    alpha: impl Fn(T) -> f16 + Sync,
) -> LinearImage {
    let mut result = LinearImage::new(width, height);
    let (pixels, _) = pixels.as_chunks::<4>();
    result.for_each_row(|y, row, _: &mut ()| {
        for (pixel, [r, g, b, a]) in row.iter_mut().zip(&pixels[y as usize * width as usize..]) {
            *pixel = [color(*r), color(*g), color(*b), alpha(*a)];
        }
    });
    result
}

/// Results for all possible 16-bit floating point numbers.
struct Table<T> {
    color: Vec<T>,
    alpha: Vec<T>,
}

impl<T> Table<T>
where
    T: Copy + Send + Sync,
    Rgba<T>: image::Pixel<Subpixel = T>,
{
    /// `quantize` gets values from 0 to 1.
    fn new(quantize: impl Fn(f32) -> T) -> Self {
        let values = || {
            (0..=u16::MAX).map(|bits| {
                let value = f16::from_bits(bits).to_f32();
                if value.is_nan() {
                    0.0
                } else {
                    value.clamp(0.0, 1.0)
                }
            })
        };
        Self {
            color: values().map(|light| quantize(encode(light))).collect(),
            alpha: values().map(quantize).collect(),
        }
    }

    fn convert(&self, image: &LinearImage) -> ImageBuffer<Rgba<T>, Vec<T>> {
        let (width, height) = image.dimensions();
        let mut result = ImageBuffer::new(width, height);
        let (pixels, _) = result.as_chunks_mut::<4>();
        for_each_row(pixels, width, |y, row, _: &mut ()| {
            let source = &image.pixels[y as usize * width as usize..];
            for (result, pixel) in row.iter_mut().zip(source) {
                let [r, g, b, a] = pixel.map(|value| usize::from(value.to_bits()));
                *result = [self.color[r], self.color[g], self.color[b], self.alpha[a]];
            }
        });
        result
    }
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
        let result = LinearImage::from(image.clone()).to_rgba16();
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
        assert_eq!(image.to_rgba16().as_raw(), &[65535, 0, 0, 65535]);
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
