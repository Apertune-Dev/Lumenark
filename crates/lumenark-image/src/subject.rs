//! Finds a subject inside an area that the user marked, without a trained model.
//!
//! This is the GrabCut method (Rother, Kolmogorov, and Blake, 2004): learn the colors
//! inside and outside, cut where it costs least, and repeat with the better guess.

use lumenark_core::MaskImage;

use crate::color::encode;
use crate::linear_image::LinearImage;
use crate::max_flow::{DIRECTIONS, Grid};

/// Longer side of the picture that is cut.
const CUT_SIDE: u32 = 320;
/// Longer side of the mask.
pub const MASK_SIDE: u32 = 640;
const ROUNDS: usize = 6;
/// Colors that describe the subject, and as many for the rest.
const CLUSTERS: usize = 5;
/// How strongly the cut prefers edges in the photo.
const SMOOTHNESS: f64 = 50.0;
/// Smaller than any area that belongs to the subject, as a part of the subject.
const SPECK: f32 = 0.03;

type Color = [f64; 3];

/// A photo with colors as they are seen.
struct Picture {
    width: usize,
    height: usize,
    colors: Vec<Color>,
}

impl Picture {
    fn new(image: &LinearImage, side: u32) -> Self {
        let (width, height) = image.dimensions();
        let scale = f64::from(side) / f64::from(width.max(height));
        let scaled = |length: u32| (f64::from(length) * scale).round().max(1.0) as u32;
        let small = image.reduced_to(scaled(width), scaled(height));
        let (width, height) = small.dimensions();
        let positions = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        let colors = positions.map(|(x, y)| {
            let [red, green, blue, _] = small.get(x, y);
            [red, green, blue].map(|light| f64::from(encode(light.clamp(0.0, 1.0))))
        });
        Self {
            width: width as usize,
            height: height as usize,
            colors: colors.collect(),
        }
    }
}

/// Find the subject in `area`, given as the top left and bottom right corner in fractions
/// of the photo. `None` if nothing stands out.
pub fn find(image: &LinearImage, area: [[f32; 2]; 2]) -> Option<MaskImage> {
    let picture = Picture::new(image, CUT_SIDE);
    let is_inside = marked(&picture, area);
    let mut is_subject = is_inside.clone();
    for _ in 0..ROUNDS {
        let subject = ColorModel::new(&picture, &is_subject, true)?;
        let rest = ColorModel::new(&picture, &is_subject, false)?;
        let next = cut(&picture, &is_inside, &subject, &rest);
        if next == is_subject {
            break;
        }
        is_subject = next;
    }
    remove_specks(&mut is_subject, picture.width);
    if !is_subject.contains(&true) {
        return None;
    }
    let guide = Picture::new(image, MASK_SIDE);
    let values = refine(&guide, &picture, &is_subject);
    MaskImage::new(guide.width as u32, guide.height as u32, values)
}

/// Pixels in the area. The border of the photo never counts, so that there is always
/// something to compare with.
fn marked(picture: &Picture, [from, to]: [[f32; 2]; 2]) -> Vec<bool> {
    const BORDER: usize = 2;
    let (width, height) = (picture.width, picture.height);
    let is_between = |index: usize, side: usize, axis: usize| {
        let position = (index as f32 + 0.5) / side as f32;
        (from[axis]..=to[axis]).contains(&position)
            && (BORDER..side.saturating_sub(BORDER)).contains(&index)
    };
    (0..width * height)
        .map(|index| is_between(index % width, width, 0) && is_between(index / width, height, 1))
        .collect()
}

/// A few typical colors and how much each of them varies.
struct ColorModel(Vec<Cluster>);

struct Cluster {
    mean: Color,
    /// Inverse of the covariance.
    inverse: [Color; 3],
    /// Logarithm of the weight and of what makes the density add up to 1.
    offset: f64,
}

impl ColorModel {
    /// Learn from the pixels whose mark equals `wanted`. `None` if there are too few.
    fn new(picture: &Picture, marks: &[bool], wanted: bool) -> Option<Self> {
        let pixels = picture.colors.iter().zip(marks);
        let colors: Vec<_> = pixels
            .filter(|(_, mark)| **mark == wanted)
            .map(|(color, _)| *color)
            .collect();
        if colors.len() < CLUSTERS * 4 {
            return None;
        }
        let groups = group(&colors);
        let clusters = (0..CLUSTERS).filter_map(|number| {
            let members = colors.iter().zip(&groups);
            let members: Vec<_> = members
                .filter(|(_, group)| **group == number)
                .map(|(color, _)| *color)
                .collect();
            Cluster::new(&members, colors.len())
        });
        Some(Self(clusters.collect()))
    }

    /// How unlikely a color is.
    fn cost(&self, color: Color) -> f64 {
        let density: f64 = self.0.iter().map(|cluster| cluster.density(color)).sum();
        -density.max(1e-12).ln()
    }
}

impl Cluster {
    fn new(members: &[Color], total: usize) -> Option<Self> {
        /// Keeps areas of a single color from being infinitely narrow.
        const LEAST_VARIANCE: f64 = 2e-4;

        if members.is_empty() {
            return None;
        }
        let count = members.len() as f64;
        let mean = average(members);
        let mut covariance = [[0.0; 3]; 3];
        for color in members {
            let offset = difference(*color, mean);
            for (row, a) in covariance.iter_mut().zip(offset) {
                for (value, b) in row.iter_mut().zip(offset) {
                    *value += a * b / count;
                }
            }
        }
        for (i, row) in covariance.iter_mut().enumerate() {
            row[i] += LEAST_VARIANCE;
        }
        let (inverse, determinant) = invert(&covariance);
        Some(Self {
            mean,
            inverse,
            offset: (count / total as f64).ln() - 0.5 * determinant.ln(),
        })
    }

    fn density(&self, color: Color) -> f64 {
        let offset = difference(color, self.mean);
        let rows = self.inverse.iter().zip(offset);
        let distance: f64 = rows.map(|(row, value)| dot(*row, offset) * value).sum();
        (self.offset - 0.5 * distance).exp()
    }
}

/// Put similar colors into the same group (k-means).
fn group(colors: &[Color]) -> Vec<usize> {
    const STEPS: usize = 8;

    // Start with colors that are far from each other.
    let mut centers = vec![average(colors)];
    let nearest = |centers: &[Color], color: &Color| {
        let distances = centers.iter().map(|center| {
            let offset = difference(*color, *center);
            dot(offset, offset)
        });
        distances
            .enumerate()
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .unwrap_or_default()
    };
    while centers.len() < CLUSTERS {
        let farthest = colors
            .iter()
            .max_by(|a, b| nearest(&centers, a).1.total_cmp(&nearest(&centers, b).1));
        centers.extend(farthest);
    }
    let mut groups = Vec::new();
    for _ in 0..STEPS {
        groups = colors.iter().map(|c| nearest(&centers, c).0).collect();
        for (number, center) in centers.iter_mut().enumerate() {
            let members = colors.iter().zip(&groups);
            let members = members.filter(|(_, group)| **group == number);
            let members: Vec<_> = members.map(|(color, _)| *color).collect();
            if !members.is_empty() {
                *center = average(&members);
            }
        }
    }
    groups
}

/// Decide for every pixel at once whether it belongs to the subject.
fn cut(
    picture: &Picture,
    is_inside: &[bool],
    subject: &ColorModel,
    rest: &ColorModel,
) -> Vec<bool> {
    /// More than all neighbors together, so that nothing outside is selected.
    const NEVER: f32 = -1e6;

    let mut grid = Grid::new(picture.width, picture.height);
    let contrast = |a: usize, b: usize| {
        let offset = difference(picture.colors[a], picture.colors[b]);
        dot(offset, offset)
    };
    let mut edges = Vec::new();
    for index in 0..picture.colors.len() {
        for direction in (0..8).step_by(2) {
            if let Some(other) = grid.neighbor(index, direction) {
                edges.push((index, direction, contrast(index, other)));
            }
        }
    }
    let typical = edges.iter().map(|edge| edge.2).sum::<f64>() / edges.len().max(1) as f64;
    let sharpness = 1.0 / (2.0 * typical).max(1e-9);
    for (index, direction, contrast) in edges {
        let [across, down] = DIRECTIONS[direction].map(f64::from);
        let cost = SMOOTHNESS / across.hypot(down) * (-sharpness * contrast).exp();
        grid.connect(index, direction, cost as f32);
    }
    for (index, color) in picture.colors.iter().enumerate() {
        let preference = if is_inside[index] {
            (rest.cost(*color) - subject.cost(*color)) as f32
        } else {
            NEVER
        };
        grid.set_terminal(index, preference);
    }
    grid.cut()
}

/// Drop small separate pieces, and fill small holes.
fn remove_specks(marks: &mut [bool], width: usize) {
    let smallest = marks.iter().filter(|mark| **mark).count() as f32 * SPECK;
    let height = marks.len() / width;
    let mut is_done = vec![false; marks.len()];
    for start in 0..marks.len() {
        if is_done[start] {
            continue;
        }
        is_done[start] = true;
        let mut piece = vec![start];
        let mut next = 0;
        while let Some(&index) = piece.get(next) {
            next += 1;
            let (x, y) = (index % width, index / width);
            let neighbors = [
                (x > 0).then(|| index - 1),
                (x + 1 < width).then(|| index + 1),
                (y > 0).then(|| index - width),
                (y + 1 < height).then(|| index + width),
            ];
            for other in neighbors.into_iter().flatten() {
                if !is_done[other] && marks[other] == marks[start] {
                    is_done[other] = true;
                    piece.push(other);
                }
            }
        }
        if (piece.len() as f32) < smallest {
            let mark = marks[start];
            for index in piece {
                marks[index] = !mark;
            }
        }
    }
}

/// Enlarge the cut and let its edge follow the photo.
fn refine(guide: &Picture, cut: &Picture, is_subject: &[bool]) -> Vec<u8> {
    const RADIUS: usize = 5;

    let (width, height) = (guide.width, guide.height);
    let brightness: Vec<f32> = guide
        .colors
        .iter()
        .map(|[red, green, blue]| (red * 0.3 + green * 0.6 + blue * 0.1) as f32)
        .collect();
    let rough: Vec<f32> = (0..width * height)
        .map(|index| {
            let x = (index % width) * cut.width / width;
            let y = (index / width) * cut.height / height;
            f32::from(u8::from(is_subject[y * cut.width + x]))
        })
        .collect();
    let values = follow_edges(&brightness, &rough, width, RADIUS).into_iter();
    // Almost nothing and almost everything are noise.
    let clear = values.map(|value| ((value - 0.1) / 0.8).clamp(0.0, 1.0));
    clear.map(|value| (value * 255.0).round() as u8).collect()
}

/// Let the edges of a rough mask follow the photo (guided filter by He, Sun, and Tang, 2010).
///
/// Both are rows of `width` values. The brightness is encoded as sRGB. Edges move up to
/// about `radius` values.
pub fn follow_edges(brightness: &[f32], rough: &[f32], width: usize, radius: usize) -> Vec<f32> {
    /// Differences in brightness below its square root do not count as edges.
    const NOISE: f32 = 4e-4;

    let count = brightness.len();
    let product =
        |a: &[f32], b: &[f32]| -> Vec<f32> { a.iter().zip(b).map(|(a, b)| a * b).collect() };
    let smooth = |values: &[f32]| blur(values, width, radius);
    let mean_guide = smooth(brightness);
    let mean_mask = smooth(rough);
    let mean_square = smooth(&product(brightness, brightness));
    let mean_product = smooth(&product(brightness, rough));
    let slope: Vec<f32> = (0..count)
        .map(|i| {
            let variance = mean_square[i] - mean_guide[i] * mean_guide[i];
            (mean_product[i] - mean_guide[i] * mean_mask[i]) / (variance.max(0.0) + NOISE)
        })
        .collect();
    let offset: Vec<f32> = (0..count)
        .map(|i| mean_mask[i] - slope[i] * mean_guide[i])
        .collect();
    let (slope, offset) = (smooth(&slope), smooth(&offset));
    (0..count)
        .map(|i| slope[i] * brightness[i] + offset[i])
        .collect()
}

/// The average of all values up to `radius` away, in rows of `width` values.
pub fn blur(values: &[f32], width: usize, radius: usize) -> Vec<f32> {
    let height = values.len() / width;
    let mut rows = vec![0.0; values.len()];
    for (from, to) in values.chunks(width).zip(rows.chunks_mut(width)) {
        average_line(|i| from[i], |i, value| to[i] = value, width, radius);
    }
    let mut result = vec![0.0; values.len()];
    for x in 0..width {
        average_line(
            |y| rows[y * width + x],
            |y, value| result[y * width + x] = value,
            height,
            radius,
        );
    }
    result
}

fn average_line(
    get: impl Fn(usize) -> f32,
    mut set: impl FnMut(usize, f32),
    length: usize,
    radius: usize,
) {
    let mut sum: f64 = (0..radius.min(length)).map(|i| f64::from(get(i))).sum();
    for index in 0..length {
        if index + radius < length {
            sum += f64::from(get(index + radius));
        }
        if index > radius {
            sum -= f64::from(get(index - radius - 1));
        }
        let first = index.saturating_sub(radius);
        let last = (index + radius).min(length - 1);
        set(index, (sum / (last - first + 1) as f64) as f32);
    }
}

fn average(colors: &[Color]) -> Color {
    let sum = colors.iter().fold([0.0; 3], |sum: Color, color| {
        std::array::from_fn(|i| sum[i] + color[i])
    });
    sum.map(|value| value / colors.len().max(1) as f64)
}

fn difference(a: Color, b: Color) -> Color {
    std::array::from_fn(|i| a[i] - b[i])
}

fn dot(a: Color, b: Color) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

/// The inverse and the determinant.
fn invert(m: &[Color; 3]) -> ([Color; 3], f64) {
    let minor = |row: usize, column: usize| {
        let [a, b] = [(row + 1) % 3, (row + 2) % 3];
        let [c, d] = [(column + 1) % 3, (column + 2) % 3];
        m[a][c] * m[b][d] - m[a][d] * m[b][c]
    };
    let determinant: f64 = (0..3).map(|i| m[0][i] * minor(0, i)).sum();
    let inverse =
        std::array::from_fn(|row| std::array::from_fn(|column| minor(column, row) / determinant));
    (inverse, determinant)
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};

    use super::*;

    #[test]
    fn test_finds_a_disc_in_a_loose_box() {
        let is_disc = |x: u32, y: u32| (x as f32 - 200.0).hypot(y as f32 - 150.0) < 60.0;
        let image = RgbaImage::from_fn(400, 300, |x, y| {
            let noise = ((x * 31 + y * 17) % 23) as u8;
            if is_disc(x, y) {
                Rgba([190 + noise, 90 + noise, 60, 255])
            } else {
                Rgba([60, 100 + noise, 120 + (y / 4) as u8, 255])
            }
        });
        let mask = find(&image.into(), [[0.25, 0.2], [0.75, 0.8]]).unwrap();
        assert_eq!((mask.width(), mask.height()), (400, 300));
        let wrong = mask.values().iter().enumerate().filter(|(index, value)| {
            let (x, y) = (*index as u32 % 400, *index as u32 / 400);
            (**value > 127) != is_disc(x, y)
        });
        // Less than one pixel along the edge.
        assert!(wrong.count() < 380);
    }

    #[test]
    fn test_nothing_to_find() {
        let grey = LinearImage::from(RgbaImage::from_pixel(40, 30, Rgba([90, 90, 90, 255])));
        find(&grey, [[0.2, 0.2], [0.8, 0.8]]);
        assert!(find(&grey, [[0.5, 0.5], [0.5, 0.5]]).is_none());
        let tiny = LinearImage::from(RgbaImage::from_pixel(1, 1, Rgba([90, 90, 90, 255])));
        assert!(find(&tiny, [[0.0, 0.0], [1.0, 1.0]]).is_none());
    }

    #[test]
    fn test_blur() {
        assert_eq!(
            blur(&[0.0, 0.0, 3.0, 0.0, 0.0], 5, 1),
            [0.0, 1.0, 1.0, 1.0, 0.0]
        );
        assert_eq!(blur(&[4.0, 2.0], 1, 3), [3.0, 3.0]);
    }
}
