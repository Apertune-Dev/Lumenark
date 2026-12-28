//! Makes seams invisible. Large differences in brightness and color are spread over a wide area, and details over
//! a narrow one (Burt and Adelson). This happens with small pictures, and gives how much each photo has to change.

use super::Tile;
use super::seams::NONE;
use crate::parallel::for_each_row;

/// Each level has half of the size of the one before.
const LEVELS: usize = 6;

/// Three colors, and how much they count.
#[derive(Clone)]
struct Layer {
    width: usize,
    height: usize,
    cells: Vec<[f32; 4]>,
}

impl Layer {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![[0.0; 4]; width * height],
        }
    }

    fn filled(width: usize, height: usize, f: impl Fn(usize, usize) -> [f32; 4] + Sync) -> Self {
        let mut result = Self::new(width, height);
        for_each_row(&mut result.cells, width as u32, |y, row, _: &mut ()| {
            for (x, cell) in row.iter_mut().enumerate() {
                *cell = f(x, y as usize);
            }
        });
        result
    }

    /// Half of the size, with the weights 1, 3, 3, 1.
    fn halved(&self) -> Self {
        const WEIGHTS: [f32; 4] = [0.125, 0.375, 0.375, 0.125];
        let near =
            |place: usize, k: usize, size: usize| (2 * place + k).saturating_sub(1).min(size - 1);
        let (width, height) = (self.width.div_ceil(2), self.height.div_ceil(2));
        Self::filled(width, height, |x, y| {
            let mut sum = [0.0; 4];
            for (j, down) in WEIGHTS.into_iter().enumerate() {
                let row = near(y, j, self.height) * self.width;
                for (i, across) in WEIGHTS.into_iter().enumerate() {
                    let cell = self.cells[row + near(x, i, self.width)];
                    for k in 0..4 {
                        sum[k] += cell[k] * down * across;
                    }
                }
            }
            sum
        })
    }

    /// Between the cells. `x` and `y` are in cells, whose middle is at the whole numbers.
    fn between(&self, x: f32, y: f32) -> [f32; 4] {
        let place = |place: f32, size: usize| {
            let place = place.clamp(0.0, (size - 1) as f32);
            let before = place as usize;
            (before, (before + 1).min(size - 1), place - before as f32)
        };
        let (left, right, u) = place(x, self.width);
        let (top, bottom, v) = place(y, self.height);
        let cell = |x: usize, y: usize| self.cells[y * self.width + x];
        let (a, b, c, d) = (
            cell(left, top),
            cell(right, top),
            cell(left, bottom),
            cell(right, bottom),
        );
        std::array::from_fn(|k| {
            (a[k] * (1.0 - u) + b[k] * u) * (1.0 - v) + (c[k] * (1.0 - u) + d[k] * u) * v
        })
    }

    /// Twice the size of the other layer, as far as `width` and `height`.
    fn doubled(&self, width: usize, height: usize) -> Self {
        Self::filled(width, height, |x, y| {
            self.between(x as f32 / 2.0 - 0.25, y as f32 / 2.0 - 0.25)
        })
    }

    /// Give cells that do not count the colors of those around them.
    fn without_holes(&self) -> Self {
        // Colors are multiplied with how much they count.
        let mut levels = vec![Self::filled(self.width, self.height, |x, y| {
            let [r, g, b, weight] = self.cells[y * self.width + x];
            if weight > 0.0 {
                [r, g, b, 1.0]
            } else {
                [0.0; 4]
            }
        })];
        while levels
            .last()
            .is_some_and(|last| last.width > 1 || last.height > 1)
        {
            levels.extend(levels.last().map(Self::halved));
        }
        let mut result = levels.pop().unwrap_or_else(|| self.clone());
        result.divide();
        while let Some(level) = levels.pop() {
            let below = result.doubled(level.width, level.height);
            result = level;
            for (cell, below) in result.cells.iter_mut().zip(below.cells) {
                // Cells that count completely keep their color.
                let missing = 1.0 - cell[3].min(1.0);
                for k in 0..3 {
                    cell[k] += below[k] * missing;
                }
                cell[3] = 1.0;
            }
        }
        result
    }

    fn divide(&mut self) {
        for cell in &mut self.cells {
            let weight = cell[3].max(1e-6);
            *cell = [cell[0] / weight, cell[1] / weight, cell[2] / weight, 1.0];
        }
    }
}

/// How much the logarithm of the light of a photo must change in each cell, and how much the photo counts there.
pub(super) struct Correction {
    x: usize,
    y: usize,
    layer: Layer,
}

impl Correction {
    /// `x` and `y` are in cells of the canvas. `None` if the photo is not shown there.
    pub fn at(&self, x: f32, y: f32) -> Option<([f32; 3], f32)> {
        let (x, y) = (x - self.x as f32, y - self.y as f32);
        let is_inside =
            x > -1.0 && y > -1.0 && x < self.layer.width as f32 && y < self.layer.height as f32;
        if !is_inside {
            return None;
        }
        let [r, g, b, weight] = self.layer.between(x, y);
        (weight > 0.0).then_some(([r, g, b], weight))
    }

    /// The rows of cells that show the photo.
    pub fn rows(&self) -> std::ops::Range<usize> {
        self.y..self.y + self.layer.height
    }
}

/// Find the corrections for all photos. `chosen` says which photo each cell of the canvas shows.
pub(super) fn corrections(
    tiles: &[Tile],
    chosen: &[u8],
    [width, height]: [usize; 2],
) -> Vec<Correction> {
    let mut sums: Vec<Layer> = Vec::new();
    let (mut w, mut h) = (width, height);
    for _ in 0..=LEVELS {
        sums.push(Layer::new(w, h));
        (w, h) = (w.div_ceil(2), h.div_ceil(2));
    }
    let shows = |photo: usize, x: usize, y: usize| {
        x < width && y < height && chosen[y * width + x] == photo as u8
    };
    for (photo, tile) in tiles.iter().enumerate() {
        let (x, y, area) = wide_area(tile, [width, height]);
        // Outside of the photo, the colors continue, so that its edge does not count as a detail.
        let mut colors = area.without_holes();
        let mut mask = Layer::filled(area.width, area.height, |u, v| {
            [if shows(photo, x + u, y + v) { 1.0 } else { 0.0 }; 4]
        });
        for (level, sum) in sums.iter_mut().enumerate() {
            let smaller = (level < LEVELS).then(|| colors.halved());
            let below = smaller
                .as_ref()
                .map(|smaller| smaller.doubled(colors.width, colors.height));
            let (left, top) = (x >> level, y >> level);
            for v in 0..colors.height.min(sum.height - top) {
                for u in 0..colors.width.min(sum.width - left) {
                    let index = v * colors.width + u;
                    let weight = mask.cells[index][3];
                    let to = &mut sum.cells[(top + v) * sum.width + left + u];
                    for k in 0..3 {
                        let below = below.as_ref().map_or(0.0, |below| below.cells[index][k]);
                        to[k] += (colors.cells[index][k] - below) * weight;
                    }
                    to[3] += weight;
                }
            }
            if let Some(smaller) = smaller {
                (colors, mask) = (smaller, mask.halved());
            }
        }
    }
    let mut result: Option<Layer> = None;
    for mut sum in sums.into_iter().rev() {
        sum.divide();
        if let Some(below) = result {
            let below = below.doubled(sum.width, sum.height);
            for (cell, below) in sum.cells.iter_mut().zip(below.cells) {
                for k in 0..3 {
                    cell[k] += below[k];
                }
            }
        }
        result = Some(sum);
    }
    let blended = result.unwrap_or_else(|| Layer::new(width, height));
    let photos = tiles.iter().enumerate();
    photos
        .map(|(photo, tile)| {
            let differences = Layer::filled(tile.width, tile.height, |u, v| {
                let (x, y) = (tile.x + u, tile.y + v);
                match tile.at(x, y) {
                    Some(light) if shows(photo, x, y) => {
                        let wanted = blended.cells[y * width + x];
                        [
                            wanted[0] - light[0],
                            wanted[1] - light[1],
                            wanted[2] - light[2],
                            1.0,
                        ]
                    }
                    _ => [0.0; 4],
                }
            });
            // Next to a seam, both photos count. Beyond it, the correction continues.
            let continued = differences.without_holes();
            let layer = Layer::filled(tile.width, tile.height, |u, v| {
                let mut weight = 0.0;
                for (j, down) in [0.25, 0.5, 0.25].into_iter().enumerate() {
                    for (i, across) in [0.25, 0.5, 0.25].into_iter().enumerate() {
                        let near = |place: usize, k: usize, size: usize| {
                            (place + k).saturating_sub(1).min(size - 1)
                        };
                        let index = near(v, j, tile.height) * tile.width + near(u, i, tile.width);
                        weight += differences.cells[index][3] * down * across;
                    }
                }
                let [r, g, b, _] = continued.cells[v * tile.width + u];
                [r, g, b, weight]
            });
            Correction {
                x: tile.x,
                y: tile.y,
                layer,
            }
        })
        .collect()
}

/// The tile with space around it, so that its smallest level fits to that of the canvas.
fn wide_area(tile: &Tile, [width, height]: [usize; 2]) -> (usize, usize, Layer) {
    const STEP: usize = 1 << LEVELS;
    let start = |place: usize| (place / STEP).saturating_sub(2) * STEP;
    let end =
        |place: usize, size: usize| (place.div_ceil(STEP) + 2).min(size.div_ceil(STEP)) * STEP;
    let (left, top) = (start(tile.x), start(tile.y));
    let (right, bottom) = (
        end(tile.x + tile.width, width),
        end(tile.y + tile.height, height),
    );
    let area = Layer::filled(right - left, bottom - top, |u, v| {
        let light = tile.at(left + u, top + v);
        light.map_or([0.0; 4], |[r, g, b]| [r, g, b, 1.0])
    });
    (left, top, area)
}

/// The largest rectangle in which every cell shows a photo: its first column and row, and its size.
pub(super) fn full_rectangle(chosen: &[u8], width: usize) -> Option<([usize; 2], [usize; 2])> {
    let mut best = (0, None);
    // How many cells above each one are full, and the same rectangle for each row.
    let mut heights = vec![0; width + 1];
    for (y, row) in chosen.chunks_exact(width).enumerate() {
        for (height, photo) in heights.iter_mut().zip(row) {
            *height = if *photo == NONE { 0 } else { *height + 1 };
        }
        // Columns whose rectangle did not end yet, with their height.
        let mut open: Vec<(usize, usize)> = Vec::new();
        for (x, height) in heights.iter().copied().enumerate() {
            let mut start = x;
            while let Some((from, open_height)) = open.pop_if(|(_, open)| *open >= height) {
                let area = open_height * (x - from);
                if area > best.0 {
                    let place = [from, y + 1 - open_height];
                    best = (area, Some((place, [x - from, open_height])));
                }
                start = from;
            }
            open.push((start, height));
        }
    }
    best.1
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tile(x: usize, width: usize, light: f32) -> Tile {
        Tile {
            x,
            y: 0,
            width,
            height: 100,
            cells: vec![[light; 3]; width * 100],
        }
    }

    #[test]
    fn test_spreads_differences() {
        let tiles = [tile(0, 300, 1.0), tile(200, 300, 2.0)];
        let chosen: Vec<u8> = (0..500 * 100)
            .map(|index| u8::from(index % 500 >= 250))
            .collect();
        let corrections = corrections(&tiles, &chosen, [500, 100]);
        let light = |photo: usize, x: f32| {
            let (change, weight) = corrections[photo].at(x, 50.0)?;
            Some((change[1] + tiles[photo].cells[0][0], weight))
        };
        assert!((light(0, 0.0).unwrap().0 - 1.0).abs() < 0.1);
        assert!((light(1, 499.0).unwrap().0 - 2.0).abs() < 0.1);
        // There is no step at the seam, and both photos count there.
        let (first, second) = (light(0, 249.5).unwrap(), light(1, 249.5).unwrap());
        assert!((first.0 - second.0).abs() < 0.1, "{first:?} {second:?}");
        assert!((first.1 - 0.5).abs() < 0.01 && (second.1 - 0.5).abs() < 0.01);
        assert_eq!(light(0, 260.0), None);
        let steps =
            (0..249).map(|x| light(0, x as f32 + 1.0).unwrap().0 - light(0, x as f32).unwrap().0);
        assert!(steps.fold(0.0_f32, |a, b| a.max(b.abs())) < 0.04);
    }

    #[test]
    fn test_full_rectangle() {
        let rows = ["....#", ".####", "#####", "####.", "....."];
        let chosen: Vec<u8> = rows
            .iter()
            .flat_map(|row| row.bytes().map(|cell| if cell == b'#' { 0 } else { NONE }))
            .collect();
        assert_eq!(full_rectangle(&chosen, 5), Some(([1, 1], [3, 3])));
        assert_eq!(full_rectangle(&[NONE; 6], 3), None);
    }
}
