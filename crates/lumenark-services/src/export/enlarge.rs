//! Enlarges exported and printed photos with a neural network that is part of the app (ADR-060, 063).

use lumenark_core::{ImageFormat, ResizeTarget};
use lumenark_image::{LinearImage, add_details, enlarge_smoothly, enlarge_square, resize_to};

use crate::develop::network::{Network, NetworkFile, OnProgress, SquareWork};
use crate::error::ServiceError;

/// How far around a pixel the network looks.
const MARGIN: u32 = 24;
const SIDE_ON_CARD: u32 = 512;
const SIDE_ON_PROCESSOR: u32 = 304;
/// The network always calculates a whole square, also for the tiny photos of tests.
const SIDE_IN_TESTS: u32 = 112;
/// The most pixels of an enlarged photo. Each needs 8 bytes, and more while it is encoded.
const MOST_PIXELS: u64 = 400_000_000;

const FILE: NetworkFile = NetworkFile {
    name: "enlarge.onnx",
    bytes: include_bytes!("../../../../assets/enlarge/enlarge.onnx"),
    scale: 2,
};
static NETWORK: Network = Network::new(
    &FILE,
    SIDE_ON_CARD,
    if cfg!(test) {
        SIDE_IN_TESTS
    } else {
        SIDE_ON_PROCESSOR
    },
);

struct Double<'a>(&'a LinearImage);

impl SquareWork for Double<'_> {
    type Output = LinearImage;

    fn size(&self) -> [u32; 2] {
        self.0.dimensions().into()
    }

    fn margin(&self) -> u32 {
        MARGIN
    }

    fn start(&self) -> LinearImage {
        enlarge_smoothly(self.0)
    }

    fn square(&self, start: [i32; 2], side: u32) -> Vec<f32> {
        enlarge_square(self.0, start, side)
    }

    fn add(&self, large: &mut LinearImage, start: [i32; 2], side: u32, values: &[f32]) {
        add_details(large, start, side, MARGIN, values);
    }
}

fn has_too_many_pixels(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) > MOST_PIXELS
}

/// The size of the enlarged photo. `None` if it is large enough.
fn enlarged_size(target: ResizeTarget, old: (u32, u32)) -> Option<(u32, u32)> {
    let (width, height) = target.enlarged(old.0, old.1)?;
    // Rounding to whole pixels can make a photo with the most megapixels slightly too large.
    let is_rounded_up = matches!(target, ResizeTarget::Megapixels { .. })
        && has_too_many_pixels(width, height)
        && !has_too_many_pixels(width - 1, height - 1);
    if !is_rounded_up {
        return Some((width, height));
    }
    let size = (width - 1, height - 1);
    (size.0 > old.0 && size.1 > old.1).then_some(size)
}

/// The most pixels that a side can have in a file.
pub(super) fn longest_side(format: Option<ImageFormat>) -> u32 {
    match format {
        Some(ImageFormat::Webp) => 16_383,
        _ => 65_535,
    }
}

/// Enlarge a photo that is smaller than `target`, with new details. `None` if it is large enough.
/// This takes seconds with a graphics card, and minutes without one.
pub(super) fn enlarge(
    image: &LinearImage,
    target: ResizeTarget,
    longest_side: u32,
    on_progress: OnProgress<'_>,
) -> Result<Option<LinearImage>, ServiceError> {
    let Some((width, height)) = enlarged_size(target, image.dimensions()) else {
        return Ok(None);
    };
    if width.max(height) > longest_side {
        return Err(ServiceError::TooLargeToEnlarge { width, height });
    }
    enlarge_to(image, (width, height), on_progress).map(Some)
}

/// Enlarge a photo to exactly this size, with new details. At most four times the width and height.
pub(crate) fn enlarge_to(
    image: &LinearImage,
    (width, height): (u32, u32),
    on_progress: OnProgress<'_>,
) -> Result<LinearImage, ServiceError> {
    if has_too_many_pixels(width, height) {
        return Err(ServiceError::TooLargeToEnlarge { width, height });
    }
    let (old_width, old_height) = image.dimensions();
    let sized = |image: LinearImage, width, height| {
        if image.dimensions() == (width, height) {
            image
        } else {
            resize_to(&image, width, height)
        }
    };
    let is_twice = width > old_width * 2 || height > old_height * 2;
    // The second time takes up to four times as long.
    let first = if is_twice { 0.2 } else { 1.0 };
    let mut large = NETWORK
        .run(&Double(image), &|done| on_progress(done * first))?
        .0;
    if is_twice {
        // Not larger than necessary, because four times the size is 16 times the memory.
        let half = sized(large, width.div_ceil(2), height.div_ceil(2));
        let on_progress = |done| on_progress(first + done * (1.0 - first));
        large = NETWORK.run(&Double(&half), &on_progress)?.0;
    }
    Ok(sized(large, width, height))
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    const MOST: u32 = 65_535;

    #[test]
    fn test_the_most_megapixels_are_not_too_many() {
        let is_too_large = |target, size| {
            let (width, height) = enlarged_size(target, size).unwrap();
            has_too_many_pixels(width, height)
        };
        // The first is rounded up to 400,011,174 pixels.
        for size in [(6000, 4500), (8256, 5504), (9504, 6336), (4672, 7008)] {
            let [most, more] = [4000, 4010].map(|tenths| ResizeTarget::Megapixels { tenths });
            assert!(!is_too_large(most, size), "{size:?}");
            assert!(is_too_large(more, size), "{size:?}");
        }
        // This would be rounded up to more than the limit, and has no room to grow.
        let most = ResizeTarget::Megapixels { tenths: 4000 };
        assert_eq!(enlarged_size(most, (15_000, 26_664)), None);
        // Other sizes are exact, or refused.
        assert!(is_too_large(ResizeTarget::Width(20_001), (10_000, 10_000)));
    }

    /// Black and white stripes that lean to the side, with soft edges, in a photo with `size` pixels for one
    /// unit.
    fn stripes(width: u32, height: u32, size: f32) -> LinearImage {
        let light = |x: u32, y: u32| {
            // The average of the area of a pixel.
            let parts = (0..64).map(|part| {
                let x = (x as f32 + (part % 8) as f32 / 8.0 + 0.0625) / size;
                let y = (y as f32 + (part / 8) as f32 / 8.0 + 0.0625) / size;
                f32::from(u8::from((x + y * 0.4).rem_euclid(12.0) < 6.0))
            });
            0.05 + parts.sum::<f32>() / 64.0 * 0.6
        };
        let mut image = image::Rgba32FImage::new(width, height);
        for (x, y, pixel) in image.enumerate_pixels_mut() {
            let light = light(x, y);
            *pixel = Rgba([light, light, light, 1.0]);
        }
        LinearImage::from_rgba32f(image)
    }

    fn difference(a: &LinearImage, b: &LinearImage) -> f32 {
        assert_eq!(a.dimensions(), b.dimensions());
        let (width, height) = a.dimensions();
        let places = (8..height - 8).flat_map(|y| (8..width - 8).map(move |x| (x, y)));
        let differences: Vec<f32> = places
            .map(|(x, y)| (a.get(x, y)[1] - b.get(x, y)[1]).powi(2))
            .collect();
        differences.iter().sum::<f32>() / differences.len() as f32
    }

    #[test]
    fn test_edges_are_sharper_than_with_interpolation() {
        let small = stripes(120, 90, 1.0);
        let real = stripes(240, 180, 2.0);
        let large = enlarge(&small, ResizeTarget::Percent(200), MOST, &|_| true);
        let large = large.unwrap().unwrap();
        let smooth = enlarge_smoothly(&small);
        let (with, without) = (difference(&large, &real), difference(&smooth, &real));
        assert!(with < without * 0.6, "{with} {without}");
    }

    #[test]
    fn test_sizes() {
        let small = stripes(41, 30, 1.0);
        let size = |target| {
            let large = enlarge(&small, target, MOST, &|_| true).unwrap();
            large.map(|image| image.dimensions())
        };
        assert_eq!(size(ResizeTarget::LongEdge(41)), None);
        assert_eq!(size(ResizeTarget::Percent(50)), None);
        assert_eq!(size(ResizeTarget::Width(61)), Some((61, 45)));
        assert_eq!(size(ResizeTarget::Percent(300)), Some((123, 90)));
        assert_eq!(size(ResizeTarget::LongEdge(9000)), Some((164, 120)));
    }

    #[test]
    fn test_progress_grows() {
        let seen = std::sync::Mutex::new(vec![0.0]);
        let on_progress = |done| {
            seen.lock().unwrap().push(done);
            true
        };
        enlarge(
            &stripes(20, 20, 1.0),
            ResizeTarget::Percent(400),
            MOST,
            &on_progress,
        )
        .unwrap();
        let seen = seen.into_inner().unwrap();
        assert!(
            seen.is_sorted() && (seen.last().unwrap() - 1.0).abs() < 1e-3,
            "{seen:?}"
        );
    }

    #[test]
    fn test_grey_stays_grey() {
        let image: LinearImage = RgbaImage::from_pixel(40, 40, Rgba([118, 118, 118, 255])).into();
        let large = enlarge(&image, ResizeTarget::Percent(400), MOST, &|_| true);
        let large = large.unwrap().unwrap().to_rgba8();
        for value in large.pixels().flat_map(|pixel| &pixel.0[..3]) {
            assert!(value.abs_diff(118) <= 2, "{value}");
        }
    }

    #[test]
    fn test_stopping_and_photos_that_are_too_large() {
        let image = stripes(20, 20, 1.0);
        let result = enlarge(&image, ResizeTarget::Percent(200), MOST, &|_| false);
        assert!(matches!(result, Err(ServiceError::Cancelled)));
        let image = LinearImage::new(6000, 5000);
        let result = enlarge(&image, ResizeTarget::Percent(400), MOST, &|_| true);
        assert!(matches!(
            result,
            Err(ServiceError::TooLargeToEnlarge {
                width: 24_000,
                height: 20_000
            })
        ));
        // WebP files have a limit.
        let image = LinearImage::new(9000, 10);
        let most = longest_side(Some(ImageFormat::Webp));
        let result = enlarge(&image, ResizeTarget::Percent(200), most, &|_| true);
        assert!(matches!(
            result,
            Err(ServiceError::TooLargeToEnlarge { .. })
        ));
    }

    /// Wrong margins would show the borders of the squares.
    #[test]
    fn test_squares_fit_together() {
        /// With the size that the app uses.
        static NETWORK: Network = Network::new(&FILE, SIDE_ON_CARD, SIDE_ON_PROCESSOR);
        let step = SIDE_ON_PROCESSOR - 2 * MARGIN;
        let image = stripes(step + 60, 40, 1.3);
        let network = &NETWORK.on_processor;
        let together = network.run_all(&Double(&image), 2, &|_| true).unwrap();

        // The place where two squares meet is in the middle of this one.
        let start = [step as i32 - SIDE_ON_PROCESSOR as i32 / 2, -(MARGIN as i32)];
        let square = enlarge_square(&image, start, SIDE_ON_PROCESSOR);
        let values = network.run(&square).unwrap();
        let mut middle = enlarge_smoothly(&image);
        add_details(&mut middle, start, SIDE_ON_PROCESSOR, MARGIN, &values);
        for y in 0..80 {
            for x in step * 2 - 30..step * 2 + 30 {
                let (one, other) = (together.get(x, y)[1], middle.get(x, y)[1]);
                assert!((one - other).abs() < 0.005, "{x} {y} {one} {other}");
            }
        }
    }
}
