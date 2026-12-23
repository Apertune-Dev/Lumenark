//! Automatic dust spot detection.
//!
//! Dust on the sensor appears as small, localized deviations from the
//! surrounding area, most visible in uniform regions like sky. This module
//! detects them by comparing each pixel to the median of its neighborhood:
//! dust spots deviate significantly while edges and textures do not.
//!
//! Detection runs on a reduced image for speed. The returned positions are
//! fractions of the image size, ready to be used as repair locations.

use crate::linear_image::LinearImage;

/// Maximum dimension of the image used for detection. Larger photos are
/// reduced to this size first, which also suppresses noise.
const DETECTION_SIZE: u32 = 512;

/// Radius of the median filter kernel, in detection pixels. Dust spots are
/// smaller than this, so the median ignores them.
const MEDIAN_RADIUS: u32 = 4;

/// Minimum absolute difference from the local median, in linear light,
/// for a pixel to count as dust. About 2% brightness difference.
pub const DEFAULT_DUST_THRESHOLD: f32 = 0.02;

/// Minimum and maximum spot size in detection pixels. Smaller is probably
/// noise, larger is probably a real feature of the scene.
const MIN_SPOT_PIXELS: usize = 1;
const MAX_SPOT_PIXELS: usize = 200;

/// A detected dust spot.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DustSpot {
    /// Center of the spot, as fractions of the image size.
    pub center: [f32; 2],
    /// Radius of the spot, as a fraction of the image width.
    pub radius: f32,
}

/// Detect dust spots in an image.
///
/// Returns the center and approximate radius of each spot, as fractions of
/// the image size. The image is reduced to [`DETECTION_SIZE`] first, so this
/// is fast enough to run on the full photo.
///
/// `threshold` is the minimum brightness difference from the local median,
/// in linear light. Lower values find more spots but also more false
/// positives. The default is [`DEFAULT_DUST_THRESHOLD`].
pub fn detect_dust(image: &LinearImage, threshold: f32) -> Vec<DustSpot> {
    let (width, height) = image.dimensions();
    if width == 0 || height == 0 {
        return Vec::new();
    }

    // Reduce to detection size, keeping the aspect ratio.
    let scale = DETECTION_SIZE as f32 / width.max(height) as f32;
    let scale = scale.min(1.0);
    let det_width = ((width as f32 * scale).round() as u32).max(1);
    let det_height = ((height as f32 * scale).round() as u32).max(1);
    let reduced = if det_width == width && det_height == height {
        image.clone()
    } else {
        image.reduced_to(det_width, det_height)
    };

    let w = det_width as usize;
    let h = det_height as usize;

    // Extract luminance for each pixel.
    let mut luminance = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let [r, g, b, _] = reduced.get(x as u32, y as u32);
            luminance.push(0.2126 * r + 0.7152 * g + 0.0722 * b);
        }
    }

    // Compute the median of the neighborhood for each pixel.
    let radius = MEDIAN_RADIUS as i32;
    let mut is_dust = vec![false; w * h];
    let mut window = Vec::with_capacity(((2 * radius + 1) * (2 * radius + 1)) as usize);

    for y in 0..h as i32 {
        for x in 0..w as i32 {
            window.clear();
            for dy in -radius..=radius {
                for dx in -radius..=radius {
                    let nx = (x + dx).clamp(0, w as i32 - 1) as usize;
                    let ny = (y + dy).clamp(0, h as i32 - 1) as usize;
                    window.push(luminance[ny * w + nx]);
                }
            }
            window.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let median = window[window.len() / 2];
            let center = luminance[y as usize * w + x as usize];
            if (center - median).abs() > threshold {
                is_dust[y as usize * w + x as usize] = true;
            }
        }
    }

    // Group adjacent dust pixels into spots (connected components).
    let spots = cluster_spots(&is_dust, w, h);

    // Convert to fractions of the original image size.
    spots
        .into_iter()
        .filter(|spot| spot.pixel_count >= MIN_SPOT_PIXELS && spot.pixel_count <= MAX_SPOT_PIXELS)
        .map(|spot| {
            let cx = spot.sum_x as f32 / spot.pixel_count as f32;
            let cy = spot.sum_y as f32 / spot.pixel_count as f32;
            // Radius from the pixel count, assuming a round spot.
            let radius_px = (spot.pixel_count as f32 / std::f32::consts::PI).sqrt();
            DustSpot {
                center: [cx / w as f32, cy / h as f32],
                radius: (radius_px / w as f32).max(0.002),
            }
        })
        .collect()
}

/// A group of connected dust pixels found during clustering.
struct SpotCluster {
    sum_x: usize,
    sum_y: usize,
    pixel_count: usize,
}

/// Group adjacent dust pixels into clusters using flood fill.
fn cluster_spots(is_dust: &[bool], width: usize, height: usize) -> Vec<SpotCluster> {
    let mut visited = vec![false; width * height];
    let mut clusters = Vec::new();
    let mut stack = Vec::new();

    for start in 0..width * height {
        if !is_dust[start] || visited[start] {
            continue;
        }

        let mut cluster = SpotCluster {
            sum_x: 0,
            sum_y: 0,
            pixel_count: 0,
        };
        stack.push(start);
        visited[start] = true;

        while let Some(index) = stack.pop() {
            let x = index % width;
            let y = index / width;
            cluster.sum_x += x;
            cluster.sum_y += y;
            cluster.pixel_count += 1;

            // Check 8-connected neighbors.
            for dy in [-1i32, 0, 1] {
                for dx in [-1i32, 0, 1] {
                    if dx == 0 && dy == 0 {
                        continue;
                    }
                    let nx = x as i32 + dx;
                    let ny = y as i32 + dy;
                    if nx < 0 || ny < 0 || nx >= width as i32 || ny >= height as i32 {
                        continue;
                    }
                    let neighbor = ny as usize * width + nx as usize;
                    if is_dust[neighbor] && !visited[neighbor] {
                        visited[neighbor] = true;
                        stack.push(neighbor);
                    }
                }
            }
        }
        clusters.push(cluster);
    }
    clusters
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::linear_image::LinearImage;
    use half::f16;

    /// Create a uniform gray image with a dark spot at the given position.
    fn image_with_spot(
        width: u32,
        height: u32,
        spot_x: u32,
        spot_y: u32,
        spot_radius: u32,
    ) -> LinearImage {
        let pixels: Vec<[f16; 4]> = (0..height)
            .flat_map(|y| {
                (0..width).map(move |x| {
                    let dx = x as i32 - spot_x as i32;
                    let dy = y as i32 - spot_y as i32;
                    let in_spot = dx * dx + dy * dy <= (spot_radius * spot_radius) as i32;
                    let value = if in_spot { 0.3_f32 } else { 0.5_f32 };
                    [value, value, value, 1.0].map(f16::from_f32)
                })
            })
            .collect();
        LinearImage::from_pixels(width, height, pixels).unwrap()
    }

    /// Create a uniform gray image.
    fn uniform_image(width: u32, height: u32, value: f32) -> LinearImage {
        let pixels: Vec<[f16; 4]> = (0..width * height)
            .map(|_| [value, value, value, 1.0].map(f16::from_f32))
            .collect();
        LinearImage::from_pixels(width, height, pixels).unwrap()
    }

    #[test]
    fn test_detects_a_dark_spot() {
        let image = image_with_spot(128, 128, 64, 64, 3);
        let spots = detect_dust(&image, DEFAULT_DUST_THRESHOLD);
        assert!(!spots.is_empty(), "should detect the spot");
        let spot = &spots[0];
        assert!(
            (spot.center[0] - 0.5).abs() < 0.1,
            "spot x should be near center: {}",
            spot.center[0]
        );
        assert!(
            (spot.center[1] - 0.5).abs() < 0.1,
            "spot y should be near center: {}",
            spot.center[1]
        );
    }

    #[test]
    fn test_uniform_image_has_no_dust() {
        let image = uniform_image(64, 64, 0.5);
        let spots = detect_dust(&image, DEFAULT_DUST_THRESHOLD);
        assert!(spots.is_empty(), "uniform image should have no dust");
    }

    #[test]
    fn test_empty_image() {
        let image = LinearImage::new(0, 0);
        let spots = detect_dust(&image, DEFAULT_DUST_THRESHOLD);
        assert!(spots.is_empty());
    }

    #[test]
    fn test_higher_threshold_finds_fewer_spots() {
        let image = image_with_spot(128, 128, 64, 64, 3);
        let low = detect_dust(&image, 0.01);
        let high = detect_dust(&image, 0.5);
        assert!(
            low.len() >= high.len(),
            "lower threshold should find at least as many spots"
        );
    }
}
