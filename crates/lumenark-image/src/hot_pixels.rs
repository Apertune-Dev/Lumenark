//! Finds pixels of a sensor that are much too bright, and repairs them (ADR-033).
//!
//! The values of the sensor tell them apart from small lights: a lens always spreads light
//! over several pixels, but a hot pixel does not change its neighbors. The decoder does not
//! allow changing these values, so the interpolated photo is repaired.

use flashraw::{
    CfaColor, CfaPattern, DecodeOptions, FlashRaw, OutputFormat, RawFrame, RawPixelData, Rect,
};
use half::f16;

use crate::color::Rgb;
use crate::parallel::for_each_part;

/// How far away the pixels are that a pixel is compared with.
const REACH: i32 = 3;
/// How far interpolation spreads a pixel.
const SPREAD: i32 = 2;
/// Smallest difference to the brightest pixel around, as part of the range of the sensor.
const LEAST_EXCESS: f32 = 0.005;
/// The same, compared with the differences between the pixels around.
const LEAST_CONTRAST: f32 = 2.0;
/// How much brighter direct neighbors can be, as part of the difference.
const MOST_LIGHT: f32 = 0.04;
/// With more hot pixels than this part of all, something else is going on.
const MOST_PIXELS: f32 = 0.002;

/// Positions of hot pixels in the decoded photo, before it is turned upright.
pub struct HotPixels(Vec<[u32; 2]>);

impl HotPixels {
    /// Read the values of the sensor and check them.
    pub fn find(raw: &FlashRaw) -> flashraw::Result<Self> {
        let is_mosaic = raw.frame_info().cfa.is_some_and(is_supported);
        if !is_mosaic {
            return Ok(Self(Vec::new()));
        }
        let frame = raw.decode(DecodeOptions::new(OutputFormat::RawU16))?;
        Ok(Self(find(&frame).unwrap_or_default()))
    }

    /// Replace the pixels in a photo, which must have its full size.
    pub fn repair(&self, frame: &mut RawFrame) {
        let size = [frame.width as i32, frame.height as i32];
        if let RawPixelData::F16(samples) = &mut frame.data {
            let (pixels, _) = samples.as_chunks_mut::<3>();
            for position in &self.0 {
                repair(pixels, size, position.map(|v| v as i32));
            }
        }
    }
}

fn is_supported(pattern: CfaPattern) -> bool {
    pattern.is_bayer() || (pattern.width(), pattern.height()) == (6, 6)
}

/// Which pixels to compare, as offsets, for one position in the pattern.
struct Site {
    /// The closest pixels of the same color.
    same: Vec<isize>,
    /// For each direct neighbor, and the pixels of its color further away.
    neighbors: Vec<(isize, Vec<isize>)>,
}

impl Site {
    fn new(pattern: CfaPattern, [x, y]: [usize; 2], width: usize) -> Self {
        // Patterns are at most this large, so no position is negative.
        const PERIOD: i32 = 6;

        let color = |dx: i32, dy: i32| -> CfaColor {
            pattern.color_at(x + (PERIOD + dx) as usize, y + (PERIOD + dy) as usize)
        };
        let around = |reach: i32| {
            (-reach..=reach).flat_map(move |dy| (-reach..=reach).map(move |dx| [dx, dy]))
        };
        let offset = |[dx, dy]: [i32; 2]| dy as isize * width as isize + dx as isize;
        let same = around(2)
            .filter(|&[dx, dy]| [dx, dy] != [0; 2] && color(dx, dy) == color(0, 0))
            .map(offset)
            .collect();
        let neighbors = [[-1, 0], [1, 0], [0, -1], [0, 1]].map(|neighbor| {
            let [nx, ny] = neighbor;
            let further = around(REACH)
                .filter(|&[dx, dy]| dx.abs().max(dy.abs()) >= 2 && color(dx, dy) == color(nx, ny))
                .map(offset)
                .collect();
            (offset(neighbor), further)
        });
        Self {
            same,
            neighbors: neighbors.into(),
        }
    }

    /// Whether the pixel at `index` is hot. `least` is the smallest difference.
    fn is_hot(&self, values: &[u16], index: usize, least: f32) -> bool {
        let at = |offset: &isize| f32::from(values[index.wrapping_add_signed(*offset)]);
        let range = |offsets: &[isize]| {
            let start = (f32::MAX, 0.0_f32);
            let extend = |(low, high): (f32, f32), value: f32| (low.min(value), high.max(value));
            offsets.iter().map(at).fold(start, extend)
        };
        let value = f32::from(values[index]);
        // Most pixels fail here.
        if self.same.iter().any(|offset| value - at(offset) < least) {
            return false;
        }
        let (low, high) = range(&self.same);
        let excess = value - high;
        let mut contrast = high - low;
        let mut light = 0.0;
        for (neighbor, further) in &self.neighbors {
            let (low, high) = range(further);
            contrast = contrast.max(high - low);
            let average = further.iter().map(at).sum::<f32>() / further.len() as f32;
            light += (at(neighbor) - average) / self.neighbors.len() as f32;
        }
        excess >= LEAST_CONTRAST * contrast && light <= MOST_LIGHT * excess
    }
}

/// `None` if the photo cannot be checked.
fn find(frame: &RawFrame) -> Option<Vec<[u32; 2]>> {
    let pattern = frame.cfa.filter(|_| frame.cpp == 1)?;
    let values = frame.data.as_u16()?;
    let width = frame.width as usize;
    let (columns, rows) = (pattern.width(), pattern.height());
    let sites: Vec<_> = (0..rows)
        .flat_map(|y| (0..columns).map(move |x| [x, y]))
        .map(|position| Site::new(pattern, position, width))
        .collect();
    let black = frame.black_level.values.iter().copied().fold(0.0, f32::max);
    let least = LEAST_EXCESS * (frame.white_level.max() as f32 - black).max(1.0);

    let Rect {
        x: left,
        y: top,
        width: crop_width,
        height: crop_height,
    } = frame.crop;
    let area = frame.active_area;
    let border = REACH as u32;
    // Pixels at the edges have too few neighbors.
    let inside = |start: u32, size: u32, crop: u32, length: u32| {
        (start + border).max(crop)..(start + size).saturating_sub(border).min(crop + length)
    };
    let across = inside(area.x, area.width, left, crop_width);
    let down: Vec<_> = inside(area.y, area.height, top, crop_height).collect();
    let found = for_each_part(&down, |rows_of_part| {
        let mut found = Vec::new();
        for &y in rows_of_part {
            let start = y as usize * width;
            let sites = &sites[y as usize % rows * columns..][..columns];
            for x in across.clone() {
                let site = &sites[x as usize % columns];
                if site.is_hot(values, start + x as usize, least) {
                    found.push([x - left, y - top]);
                }
            }
        }
        found
    });
    let found: Vec<_> = found.into_iter().flatten().collect();
    let most = MOST_PIXELS * crop_width as f32 * crop_height as f32;
    Some(found).filter(|found| found.len() as f32 <= most.max(1.0))
}

/// Interpolate the area around a hot pixel from its border, along the direction with the
/// smallest difference. This continues edges.
fn repair(pixels: &mut [[u16; 3]], size: [i32; 2], center: [i32; 2]) {
    const DIRECTIONS: [[i32; 2]; 8] = [
        [1, 0],
        [0, 1],
        [1, 1],
        [1, -1],
        [2, 1],
        [1, 2],
        [2, -1],
        [1, -2],
    ];
    let index = |[x, y]: [i32; 2]| (y * size[0] + x) as usize;
    let is_inside = |[x, y]: [i32; 2]| (0..size[0]).contains(&x) && (0..size[1]).contains(&y);
    let is_changed = |[x, y]: [i32; 2]| (x - center[0]).abs().max((y - center[1]).abs()) <= SPREAD;
    let mut results = Vec::new();
    for y in center[1] - SPREAD..=center[1] + SPREAD {
        for x in center[0] - SPREAD..=center[0] + SPREAD {
            if !is_inside([x, y]) {
                continue;
            }
            // The first unchanged pixel on a side, and how many steps it is away.
            let end = |[dx, dy]: [i32; 2]| {
                let mut steps = (1..).map(|step| (step, [x + step * dx, y + step * dy]));
                let (step, position) = steps.find(|(_, position)| !is_changed(*position))?;
                let color = is_inside(position).then(|| to_color(pixels[index(position)]))?;
                Some((step as f32, color))
            };
            let (mut sum, mut total) = ([0.0; 3], 0.0);
            for [dx, dy] in DIRECTIONS {
                let (Some((before, a)), Some((after, b))) = (end([-dx, -dy]), end([dx, dy])) else {
                    continue;
                };
                let brightness: f32 = (0..3).map(|i| a[i] + b[i]).sum::<f32>().max(1e-4);
                let difference = (0..3).map(|i| (a[i] - b[i]).abs()).sum::<f32>() / brightness;
                let weight = 1.0 / (0.01 + difference * difference) / (before + after);
                total += weight;
                for i in 0..3 {
                    sum[i] += weight * (a[i] * after + b[i] * before) / (before + after);
                }
            }
            if total > 0.0 {
                let color = sum.map(|value| f16::from_f32(value / total).to_bits());
                results.push((index([x, y]), color));
            }
        }
    }
    for (index, color) in results {
        pixels[index] = color;
    }
}

fn to_color(pixel: [u16; 3]) -> Rgb {
    pixel.map(|bits| f16::from_bits(bits).to_f32())
}

#[cfg(test)]
mod tests {
    use crate::decode::decode_image;
    use crate::linear_image::LinearImage;
    use crate::test_support::sample_dng;

    const WIDTH: u32 = 64;
    const GRAY: u16 = 6000;

    /// Decode a gray photo with noise and these values of the sensor.
    fn decode(orientation: u32, values: &[(u32, u32, u16)]) -> LinearImage {
        let mut content = sample_dng(WIDTH, 48, orientation, [GRAY; 4]);
        let start = content.len() - (WIDTH * 48 * 2) as usize;
        let mut set = |x: u32, y: u32, value: u16| {
            let index = start + ((y * WIDTH + x) * 2) as usize;
            content[index..index + 2].copy_from_slice(&value.to_le_bytes());
        };
        for y in 0..48 {
            for x in 0..WIDTH {
                set(x, y, GRAY + (x * 37 + y * 101 + x * y * 7) as u16 % 200);
            }
        }
        for (x, y, value) in values {
            set(*x, *y, *value);
        }
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.dng");
        std::fs::write(&path, content).unwrap();
        decode_image(&path).unwrap().image
    }

    /// The largest difference between two photos.
    fn difference(a: &LinearImage, b: &LinearImage) -> f32 {
        let pixels = a.pixels().iter().zip(b.pixels());
        pixels
            .flat_map(|(a, b)| (0..3).map(|i| (a[i].to_f32() - b[i].to_f32()).abs()))
            .fold(0.0, f32::max)
    }

    #[test]
    fn test_hot_pixels_disappear() {
        // One of each color.
        let hot = [(20, 20, 60000), (31, 20, 30000), (21, 33, 65535)];
        for orientation in [1, 6] {
            let clean = decode(orientation, &[]);
            let repaired = decode(orientation, &hot);
            let difference = difference(&clean, &repaired);
            assert!(difference < 0.01, "{difference}");
        }
    }

    #[test]
    fn test_small_lights_stay() {
        // A star also reaches the pixels around it.
        let mut star = vec![(20, 20, 60000)];
        star.extend([(19, 20), (21, 20), (20, 19), (20, 21)].map(|(x, y)| (x, y, 14000)));
        let changed = difference(&decode(1, &[]), &decode(1, &star));
        assert!(changed > 0.2, "{changed}");
        // Neither are edges and lines hot pixels.
        let line: Vec<_> = (0..48).map(|y| (20, y, 60000)).collect();
        let changed = difference(&decode(1, &[]), &decode(1, &line));
        assert!(changed > 0.2, "{changed}");
    }

    #[test]
    fn test_other_patterns() {
        use flashraw::CfaPattern;

        let pattern = "GGRGGBGGBGGRBRGRBGGGBGGRGGRGGBRBGBRG";
        let pattern = CfaPattern::parse(pattern).unwrap();
        let mut values = vec![1000_u16; 40 * 40];
        let sites: Vec<_> = (0..36)
            .map(|index| super::Site::new(pattern, [index % 6, index / 6], 40))
            .collect();
        let is_hot = |values: &[u16], x: usize, y: usize| {
            sites[y % 6 * 6 + x % 6].is_hot(values, y * 40 + x, 100.0)
        };
        for (x, y) in (10..16).flat_map(|x| (10..16).map(move |y| (x, y))) {
            assert!(!is_hot(&values, x, y));
            values[y * 40 + x] = 9000;
            assert!(is_hot(&values, x, y), "{x} {y}");
            values[y * 40 + x + 1] = 3000;
            assert!(!is_hot(&values, x, y), "{x} {y}");
            values[y * 40 + x..][..2].fill(1000);
        }
    }
}
