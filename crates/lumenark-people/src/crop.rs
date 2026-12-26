//! Square pieces of a photo, which can be turned.

use lumenark_image::{LinearImage, encode_srgb};

/// A photo, reduced to the size of masks. Values are encoded as sRGB.
pub struct Picture {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<[f32; 3]>,
}

impl Picture {
    pub fn new(image: &LinearImage, longest: u32) -> Self {
        /// Average brightness of a normal photo.
        const NORMAL: f32 = 0.15;
        const MOST: f32 = 8.0;

        let (width, height) = image.dimensions();
        let scale = (f64::from(longest) / f64::from(width.max(height))).min(1.0);
        let scaled = |side: u32| ((f64::from(side) * scale).round() as u32).max(1);
        let small = image.reduced_to(scaled(width), scaled(height));
        let (width, height) = small.dimensions();
        let positions = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        let light = positions.map(|(x, y)| {
            let [red, green, blue, _] = small.get(x, y);
            [red, green, blue].map(|light| light.clamp(0.0, 1.0))
        });
        let mut pixels: Vec<_> = light.collect();
        // RAW photos are often much darker than what the networks know.
        let sum: f64 = pixels.iter().map(|[_, green, _]| f64::from(*green)).sum();
        let average = (sum / pixels.len() as f64) as f32;
        let gain = (NORMAL / average.max(1e-6)).clamp(1.0, MOST);
        for pixel in &mut pixels {
            *pixel = pixel.map(|light| encode_srgb((light * gain).min(1.0)));
        }
        Self {
            width: width as usize,
            height: height as usize,
            pixels,
        }
    }

    pub fn longest(&self) -> f32 {
        self.width.max(self.height) as f32
    }

    /// The whole photo with an empty border at its shorter sides.
    pub fn whole(&self, quarter_turns: u8) -> Crop {
        Crop {
            center: [self.width, self.height].map(|side| side as f32 / 2.0),
            side: self.longest(),
            angle: upright_angle(quarter_turns),
        }
    }

    fn get(&self, x: f32, y: f32) -> [f32; 3] {
        let is_outside = x < 0.0 || y < 0.0;
        let (x, y) = (x as usize, y as usize);
        if is_outside || x >= self.width || y >= self.height {
            return [0.0; 3];
        }
        self.pixels[y * self.width + x]
    }

    /// Between the pixels (bilinear).
    fn between(&self, x: f32, y: f32) -> [f32; 3] {
        let (x, y) = (x - 0.5, y - 0.5);
        let (left, top) = (x.floor(), y.floor());
        let mix = |a: [f32; 3], b: [f32; 3], part: f32| -> [f32; 3] {
            std::array::from_fn(|i| a[i] + (b[i] - a[i]) * part)
        };
        let row = |y: f32| mix(self.get(left, y), self.get(left + 1.0, y), x - left);
        mix(row(top), row(top + 1.0), y - top)
    }
}

/// The angle of a crop that shows a photo upright which has to be turned clockwise.
fn upright_angle(quarter_turns: u8) -> f32 {
    -f32::from(quarter_turns) * std::f32::consts::FRAC_PI_2
}

/// A square in the photo. Positions and sizes are in pixels of the picture.
#[derive(Debug, Clone, Copy)]
pub struct Crop {
    pub center: [f32; 2],
    pub side: f32,
    /// Direction of its upper edge in the photo, clockwise in radians.
    pub angle: f32,
}

pub struct Pixels {
    pub side: usize,
    pub values: Vec<[f32; 3]>,
}

impl Crop {
    /// Where a position in the crop is in the photo. It is given as a part of the crop.
    pub fn to_photo(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let [right, down] = [x - 0.5, y - 0.5].map(|offset| offset * self.side);
        let (sin, cos) = self.angle.sin_cos();
        [
            self.center[0] + right * cos - down * sin,
            self.center[1] + right * sin + down * cos,
        ]
    }

    /// The opposite of [`to_photo`](Self::to_photo).
    pub fn to_crop(self, [x, y]: [f32; 2]) -> [f32; 2] {
        let (x, y) = (x - self.center[0], y - self.center[1]);
        let (sin, cos) = self.angle.sin_cos();
        [
            (x * cos + y * sin) / self.side + 0.5,
            (y * cos - x * sin) / self.side + 0.5,
        ]
    }

    /// The smallest upright area of a picture with this crop, as its first and last column
    /// and row. The last ones are not part of it.
    pub fn bounds(self, size: [usize; 2]) -> [[usize; 2]; 2] {
        let corners = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]];
        let corners = corners.map(|corner| self.to_photo(corner));
        let limit = |axis: usize, start: f32, choose: fn(f32, f32) -> f32| {
            let values = corners.iter().map(|corner| corner[axis]);
            values.fold(start, choose).clamp(0.0, size[axis] as f32)
        };
        [
            [0, 1].map(|axis| limit(axis, f32::MAX, f32::min).floor() as usize),
            [0, 1].map(|axis| limit(axis, f32::MIN, f32::max).ceil() as usize),
        ]
    }

    /// Cut this out of the photo, with `side` pixels in both directions.
    pub fn cut(self, picture: &Picture, side: usize) -> Pixels {
        // Reducing takes the average of several places.
        let steps = (self.side / side as f32).ceil().max(1.0) as usize;
        let fine = (side * steps) as f32;
        let value = |x: usize, y: usize| {
            if steps == 1 {
                let place = [x, y].map(|i| (i as f32 + 0.5) / fine);
                let [x, y] = self.to_photo(place);
                return picture.between(x, y);
            }
            let mut sum = [0.0; 3];
            for row in 0..steps {
                for column in 0..steps {
                    let place = [x * steps + column, y * steps + row];
                    let [x, y] = self.to_photo(place.map(|i| (i as f32 + 0.5) / fine));
                    let pixel = picture.get(x, y);
                    sum = std::array::from_fn(|i| sum[i] + pixel[i]);
                }
            }
            sum.map(|sum| sum / (steps * steps) as f32)
        };
        let places = (0..side).flat_map(|y| (0..side).map(move |x| (x, y)));
        Pixels {
            side,
            values: places.map(|(x, y)| value(x, y)).collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_places_in_a_turned_crop() {
        let crop = Crop {
            center: [100.0, 60.0],
            side: 40.0,
            angle: 0.7,
        };
        let [x, y] = crop.to_crop(crop.to_photo([0.2, 0.9]));
        assert!((x - 0.2).abs() < 1e-5 && (y - 0.9).abs() < 1e-5);
        let [from, to] = crop.bounds([110, 300]);
        assert!(from[0] < 80 && from[1] < 40 && to[0] == 110 && to[1] > 80);
    }

    #[test]
    fn test_cutting_a_photo_that_has_to_be_turned() {
        // White at the left side.
        let pixels = (0..64 * 32).map(|i| [f32::from(u8::from(i % 64 < 32)); 3]);
        let picture = Picture {
            width: 64,
            height: 32,
            pixels: pixels.collect(),
        };
        // After a turn clockwise, the left side is at the top.
        let cut = picture.whole(1).cut(&picture, 16);
        let at = |x: usize, y: usize| cut.values[y * 16 + x][0];
        assert_eq!([at(8, 3), at(8, 12)], [1.0, 0.0]);
        assert_eq!([at(1, 3), at(14, 3)], [0.0, 0.0]); // The border.
    }
}
