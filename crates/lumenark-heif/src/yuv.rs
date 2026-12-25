//! Converts brightness and color, as AV1 stores them, to red, green, and blue (ITU-T H.273).

use image::{DynamicImage, ImageBuffer};

use crate::HeifError;

/// The meaning of the numbers in a picture, as the codes in ITU-T H.273.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Coding {
    pub primaries: u16,
    pub transfer: u16,
    pub matrix: u16,
    /// Whether all numbers are used. Video leaves some out at both ends.
    pub is_full_range: bool,
}

pub struct Plane {
    pub width: usize,
    pub numbers: Vec<u16>,
}

pub struct Planes {
    pub height: usize,
    pub bits: u32,
    pub brightness: Plane,
    /// Blue and red. Can have half the width, or half the width and height. Missing for grey.
    pub color: Option<[Plane; 2]>,
    /// What the picture says about itself. The file has priority.
    pub coding: Coding,
}

/// How to get red, green, and blue.
#[derive(Clone, Copy)]
enum Method {
    /// The planes are green, blue, and red.
    Direct,
    YCgCo,
    /// The parts of red and blue in the brightness.
    Weights(f32, f32),
}

impl Method {
    fn new(coding: Coding) -> Result<Self, HeifError> {
        Ok(match coding.matrix {
            0 => Self::Direct,
            1 => Self::Weights(0.2126, 0.0722),
            4 => Self::Weights(0.30, 0.11),
            // Also for unknown ones, like in other software.
            2 | 3 | 5 | 6 => Self::Weights(0.299, 0.114),
            7 => Self::Weights(0.212, 0.087),
            8 => Self::YCgCo,
            9 => Self::Weights(0.2627, 0.0593),
            // Depends on the primaries.
            12 => match coding.primaries {
                9 => Self::Weights(0.2627, 0.0593),
                11 | 12 => Self::Weights(0.228_975, 0.079_287),
                _ => Self::Weights(0.2126, 0.0722),
            },
            other => return Err(HeifError::Unsupported(format!("color matrix {other}"))),
        })
    }

    /// `y` is from 0 to 1, and the others from -0.5 to 0.5, except for [`Self::Direct`].
    fn to_rgb(self, y: f32, blue: f32, red: f32) -> [f32; 3] {
        match self {
            Self::Direct => [red, y, blue],
            // The first color is green, and the second one orange.
            Self::YCgCo => {
                let rest = y - blue;
                [rest + red, y + blue, rest - red]
            }
            Self::Weights(kr, kb) => {
                let r = y + 2.0 * (1.0 - kr) * red;
                let b = y + 2.0 * (1.0 - kb) * blue;
                [r, (y - kr * r - kb * b) / (1.0 - kr - kb), b]
            }
        }
    }
}

/// Where a number starts, and how much of it is the full value.
fn range(bits: u32, is_full: bool, is_color: bool) -> (f32, f32) {
    let scale = (1_u32 << (bits - 8)) as f32;
    let highest = ((1_u32 << bits) - 1) as f32;
    match (is_full, is_color) {
        (true, false) => (0.0, highest),
        (true, true) => (128.0 * scale, highest),
        (false, false) => (16.0 * scale, 219.0 * scale),
        (false, true) => (128.0 * scale, 224.0 * scale),
    }
}

impl Planes {
    /// Convert to 8 bits, or to 16 bits if there are more than 8. Without color, the result is
    /// grey.
    pub fn to_image(&self, coding: Coding) -> Result<DynamicImage, HeifError> {
        if !(8..=16).contains(&self.bits) {
            return Err(HeifError::Damaged);
        }
        if self.bits == 8 {
            self.convert(coding, |value| (value * 255.0).round() as u8)
        } else {
            self.convert(coding, |value| (value * 65535.0).round() as u16)
        }
    }

    fn convert<T>(
        &self,
        coding: Coding,
        quantize: impl Fn(f32) -> T + Copy + Sync,
    ) -> Result<DynamicImage, HeifError>
    where
        T: Copy + Default + Send + image::Primitive,
        DynamicImage:
            From<ImageBuffer<image::Rgb<T>, Vec<T>>> + From<ImageBuffer<image::Luma<T>, Vec<T>>>,
        image::Rgb<T>: image::Pixel<Subpixel = T>,
        image::Luma<T>: image::Pixel<Subpixel = T>,
    {
        let width = self.brightness.width;
        let size = (width as u32, self.height as u32);
        let (black, white) = range(self.bits, coding.is_full_range, false);
        let light = |x: usize, y: usize| {
            (f32::from(self.brightness.numbers[y * width + x]) - black) / white
        };
        let Some([blue, red]) = &self.color else {
            let mut result = vec![T::default(); width * self.height];
            in_parallel(&mut result, width, |y, row| {
                for (x, result) in row.iter_mut().enumerate() {
                    *result = quantize(light(x, y).clamp(0.0, 1.0));
                }
            });
            let result: Option<ImageBuffer<image::Luma<T>, _>> =
                ImageBuffer::from_raw(size.0, size.1, result);
            return result.map(Into::into).ok_or(HeifError::Damaged);
        };
        let method = Method::new(coding)?;
        let is_direct = matches!(method, Method::Direct);
        let (middle, full) = range(self.bits, coding.is_full_range, !is_direct);
        let rows = blue.numbers.len() / blue.width.max(1);
        let is_narrow = blue.width < width;
        let is_low = rows < self.height;
        let mut result = vec![T::default(); width * self.height * 3];
        in_parallel(&mut result, width * 3, |y, row| {
            let lines = neighbors(y, rows, is_low, false);
            let (pixels, _) = row.as_chunks_mut::<3>();
            for (x, pixel) in pixels.iter_mut().enumerate() {
                let columns = neighbors(x, blue.width, is_narrow, true);
                let value = |plane: &Plane| {
                    let mut sum = 0.0;
                    for (line, part) in lines {
                        for (column, share) in columns {
                            let number = plane.numbers[line * plane.width + column];
                            sum += f32::from(number) * part * share;
                        }
                    }
                    (sum - middle) / full
                };
                let color = method.to_rgb(light(x, y), value(blue), value(red));
                *pixel = color.map(|value| quantize(value.clamp(0.0, 1.0)));
            }
        });
        let result: Option<ImageBuffer<image::Rgb<T>, _>> =
            ImageBuffer::from_raw(size.0, size.1, result);
        result.map(Into::into).ok_or(HeifError::Damaged)
    }
}

/// The two numbers around a position, and how much each of them counts.
///
/// Colors with half the size are at the left one of two pixels, and between the upper and the
/// lower one.
fn neighbors(
    position: usize,
    length: usize,
    is_half: bool,
    is_at_first: bool,
) -> [(usize, f32); 2] {
    if !is_half {
        return [(position, 1.0), (position, 0.0)];
    }
    let near = position / 2;
    let is_second = position % 2 == 1;
    let (other, share) = match (is_at_first, is_second) {
        (true, false) => (near, 0.0),
        (true, true) => (near + 1, 0.5),
        (false, false) => (near.saturating_sub(1), 0.25),
        (false, true) => (near + 1, 0.25),
    };
    [(near, 1.0 - share), (other.min(length - 1), share)]
}

/// Call `f` with the number and content of every row, using all CPU cores.
fn in_parallel<T: Send>(data: &mut [T], row: usize, f: impl Fn(usize, &mut [T]) + Sync) {
    if row == 0 {
        return;
    }
    let threads = std::thread::available_parallelism().map_or(1, usize::from);
    let rows = (data.len() / row).div_ceil(threads).max(1);
    std::thread::scope(|scope| {
        for (part, data) in data.chunks_mut(rows * row).enumerate() {
            let f = &f;
            scope.spawn(move || {
                for (index, data) in data.chunks_mut(row).enumerate() {
                    f(part * rows + index, data);
                }
            });
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn coding(matrix: u16, is_full_range: bool) -> Coding {
        Coding {
            primaries: 1,
            transfer: 13,
            matrix,
            is_full_range,
        }
    }

    /// A picture with 2×2 pixels of one color.
    fn planes(bits: u32, [y, blue, red]: [u16; 3]) -> Planes {
        let color = |number| Plane {
            width: 1,
            numbers: vec![number],
        };
        Planes {
            height: 2,
            bits,
            brightness: Plane {
                width: 2,
                numbers: vec![y; 4],
            },
            color: Some([color(blue), color(red)]),
            coding: coding(1, true),
        }
    }

    #[test]
    fn test_colors_are_those_of_the_standards() {
        let convert = |bits, numbers, coding| {
            let image = planes(bits, numbers).to_image(coding).unwrap();
            image.to_rgb16().get_pixel(1, 1).0.map(|n| (n / 257) as u8)
        };
        // Red, as JPEG files and videos store it.
        assert_eq!(convert(8, [76, 85, 255], coding(6, true)), [254, 0, 0]);
        assert_eq!(convert(8, [63, 102, 240], coding(1, false)), [255, 1, 0]);
        // White and black of videos with 10 bits.
        assert_eq!(convert(10, [940, 512, 512], coding(9, false)), [255; 3]);
        assert_eq!(convert(10, [64, 512, 512], coding(9, false)), [0; 3]);
        // Stored as green, blue, and red.
        assert_eq!(convert(8, [10, 20, 30], coding(0, true)), [30, 10, 20]);
        assert!(planes(8, [0; 3]).to_image(coding(14, true)).is_err());
    }

    #[test]
    fn test_smaller_colors_are_interpolated() {
        assert_eq!(neighbors(5, 9, false, true), [(5, 1.0), (5, 0.0)]);
        assert_eq!(neighbors(4, 9, true, true)[0], (2, 1.0));
        assert_eq!(neighbors(5, 9, true, true), [(2, 0.5), (3, 0.5)]);
        assert_eq!(neighbors(4, 9, true, false), [(2, 0.75), (1, 0.25)]);
        assert_eq!(neighbors(5, 9, true, false), [(2, 0.75), (3, 0.25)]);
        // Nothing is outside of the photo.
        assert_eq!(neighbors(0, 9, true, false)[1].0, 0);
        assert_eq!(neighbors(17, 9, true, false)[1].0, 8);
    }
}
