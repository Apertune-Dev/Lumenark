//! Distribution of tones in an edited photo.

use bytemuck::{Pod, Zeroable};
use half::f16;
use image::RgbaImage;

use crate::color::{decode, encode, luminance};
use crate::linear_image::LinearImage;
use crate::view::View;

/// Number of samples along the longer side of a photo for GPU histogram.
const SAMPLES: u32 = 1024;

/// Number of samples along the longer side for CPU fallback histogram.
/// Lower than GPU to keep CPU computation under 10ms even with many layers.
const CPU_SAMPLES: u32 = 512;

/// How often each 8-bit sRGB value occurs, followed by values for light above white.
///
/// A stop above white has about as many values as the one below it, so that curves go on there.
///
/// Counts a regular grid of pixels, not all of them. Fully transparent pixels
/// are left out.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq, Pod, Zeroable)]
pub struct Histogram {
    // The shader writes these counters in this order.
    pub red: [u32; Histogram::VALUES],
    pub green: [u32; Histogram::VALUES],
    pub blue: [u32; Histogram::VALUES],
    pub luminosity: [u32; Histogram::VALUES],
    clipped_shadows: u32,
    clipped_highlights: u32,
    pixel_count: u32,
    /// 1 if light above white was counted, which happens for a high dynamic range.
    is_bright: u32,
}

impl Histogram {
    /// How many values end at white.
    pub const WHITE: usize = 256;
    /// Values for each stop above white.
    pub const PER_STOP: usize = 64;
    /// Stops above white. The last value also counts all brighter light.
    pub const STOPS: usize = 3;
    pub const VALUES: usize = Self::WHITE + Self::PER_STOP * Self::STOPS;

    /// Count the pixels of an image whose light can be up to `headroom` times as bright as white.
    pub(crate) fn of_bright(image: &LinearImage, headroom: f32) -> Self {
        let mut histogram = Self {
            is_bright: 1,
            ..Self::zeroed()
        };
        for pixel in image.pixels() {
            let [red, green, blue, alpha] = pixel.map(f16::to_f32);
            if alpha == 0.0 {
                continue;
            }
            let light = [red, green, blue].map(|light| light.max(0.0));
            let values = light.map(Self::value);
            histogram.red[values[0]] += 1;
            histogram.green[values[1]] += 1;
            histogram.blue[values[2]] += 1;
            histogram.luminosity[Self::value(luminance(light))] += 1;
            histogram.clipped_shadows += u32::from(values.contains(&0));
            let is_clipped = light.iter().any(|light| *light > headroom);
            histogram.clipped_highlights += u32::from(is_clipped);
            histogram.pixel_count += 1;
        }
        histogram
    }

    /// The value that counts some light. Must match `value_of` in `histogram.wgsl`.
    fn value(light: f32) -> usize {
        if light <= 1.0 {
            return (encode(light) * 255.0 + 0.5) as usize;
        }
        let above = (light.log2() * Self::PER_STOP as f32) as usize;
        (Self::WHITE + above).min(Self::VALUES - 1)
    }

    /// Whether light above white was counted.
    pub fn is_bright(&self) -> bool {
        self.is_bright != 0
    }

    /// Count the pixels of an image.
    pub(crate) fn of(image: &RgbaImage) -> Self {
        let light: [f32; 256] = std::array::from_fn(|value| decode(value as f32 / 255.0));
        let mut histogram = Self::zeroed();
        for pixel in image.pixels() {
            let [red, green, blue, alpha] = pixel.0;
            if alpha == 0 {
                continue;
            }
            let color = [red, green, blue];
            let light = color.map(|value| light[usize::from(value)]);
            let luminosity = (encode(luminance(light)) * 255.0).round() as u8;
            histogram.red[usize::from(red)] += 1;
            histogram.green[usize::from(green)] += 1;
            histogram.blue[usize::from(blue)] += 1;
            histogram.luminosity[usize::from(luminosity)] += 1;
            histogram.clipped_shadows += u32::from(color.contains(&0));
            histogram.clipped_highlights += u32::from(color.contains(&255));
            histogram.pixel_count += 1;
        }
        histogram
    }

    /// Part of the photo with a channel at 0, from 0.0 to 1.0.
    pub fn clipped_shadows(&self) -> f32 {
        self.part(self.clipped_shadows)
    }

    /// Part of the photo with a channel at the maximum, or brighter than the screen can show, from 0.0 to 1.0.
    pub fn clipped_highlights(&self) -> f32 {
        self.part(self.clipped_highlights)
    }

    fn part(&self, count: u32) -> f32 {
        count as f32 / self.pixel_count.max(1) as f32
    }
}

/// The pixels to count: every n-th pixel of the photo in both directions.
///
/// They are not averaged, because that would hide small clipped areas.
pub(crate) fn sample_view(size: [u32; 2]) -> View {
    sample_view_with_limit(size, SAMPLES)
}

/// Sample view with a reduced limit for CPU fallback (faster, less accurate).
pub(crate) fn cpu_sample_view(size: [u32; 2]) -> View {
    sample_view_with_limit(size, CPU_SAMPLES)
}

fn sample_view_with_limit(size: [u32; 2], limit: u32) -> View {
    let step = size[0].max(size[1]).div_ceil(limit).max(1);
    let output = size.map(|side| (side / step).max(1));
    // Move the sample positions to the exact center of a pixel.
    let offset = if step.is_multiple_of(2) { 0.5 } else { 0.0 };
    View {
        origin: [offset; 2],
        size: output.map(|side| (side * step) as f32),
        output,
        full_detail: true,
    }
}

#[cfg(test)]
mod tests {
    use image::Rgba;

    use super::*;

    #[test]
    fn test_counts_values_and_clipping() {
        let mut image = RgbaImage::from_pixel(4, 1, Rgba([10, 20, 30, 255]));
        image.put_pixel(1, 0, Rgba([255, 20, 30, 255]));
        image.put_pixel(2, 0, Rgba([0, 0, 0, 255]));
        image.put_pixel(3, 0, Rgba([255, 255, 255, 0]));
        let histogram = Histogram::of(&image);

        assert_eq!(histogram.red[10], 1);
        assert_eq!(histogram.green[20], 2);
        assert_eq!(histogram.blue[30], 2);
        assert_eq!(histogram.luminosity[0], 1);
        assert_eq!(histogram.luminosity[255], 0, "transparent");
        assert_eq!(histogram.clipped_shadows(), 1.0 / 3.0);
        assert_eq!(histogram.clipped_highlights(), 1.0 / 3.0);
    }

    #[test]
    fn test_light_above_white_is_counted_separately() {
        let light = |light: f32| [light, light, light, 1.0].map(f16::from_f32);
        let pixels = [0.0, 1.0, 1.01, 2.0, 7.97, 100.0].map(light).to_vec();
        let image = LinearImage::from_pixels(6, 1, pixels).unwrap();
        let histogram = Histogram::of_bright(&image, 4.0);
        assert!(histogram.is_bright());
        for value in [0, 255, 256, 256 + 64] {
            assert_eq!(histogram.green[value], 1, "{value}");
            assert_eq!(histogram.luminosity[value], 1, "{value}");
        }
        assert_eq!(histogram.red[Histogram::VALUES - 1], 2);
        assert_eq!(histogram.clipped_shadows(), 1.0 / 6.0);
        assert_eq!(histogram.clipped_highlights(), 2.0 / 6.0);
    }

    #[test]
    fn test_samples_are_exact_pixels_inside_the_photo() {
        for size in [[9504, 6336], [3000, 2000], [1024, 5], [1, 1], [60000, 3]] {
            let view = sample_view(size);
            let step = view.pixel_step();
            for axis in [0, 1] {
                let first = view.origin[axis] + 0.5 * step[axis];
                let last = view.origin[axis] + (view.output[axis] as f32 - 0.5) * step[axis];
                assert_eq!(first.fract(), 0.5, "{size:?}");
                assert!(view.output[axis] <= SAMPLES);
                // A thin side has one row, whose samples repeat the edge.
                assert!(last < size[axis] as f32 || view.output[axis] == 1);
            }
        }
    }
}
