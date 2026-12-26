//! Finds out who a pixel belongs to, if there are several people.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::areas::{Areas, Class};
use crate::crop::Picture;
use crate::faces::Face;

/// Longer side of the grid that is searched.
const GRID_SIDE: usize = 256;

/// The number of a face for each cell of a grid over the photo.
pub struct Owners {
    /// Pixels in each cell, in both directions.
    step: usize,
    grid: [usize; 2],
    numbers: Vec<u8>,
}

impl Owners {
    /// `None` if there are less than two people.
    ///
    /// Starting at the faces, areas grow over people quickly, and slowly over everything else
    /// and across edges in the photo. That separates people who do not touch each other, and is
    /// a good guess for others.
    pub fn find(picture: &Picture, areas: &Areas, faces: &[Face]) -> Option<Self> {
        if faces.len() < 2 {
            return None;
        }
        let size = [picture.width, picture.height];
        let person = areas.sum(&Class::ALL);
        let step = size[0].max(size[1]).div_ceil(GRID_SIDE);
        let grid = size.map(|side| side.div_ceil(step));
        let cells = (0..grid[0] * grid[1]).map(|index| {
            let cell = [index % grid[0], index / grid[0]];
            let [x, y] = [0, 1].map(|axis| (cell[axis] * step + step / 2).min(size[axis] - 1));
            let pixel = y * size[0] + x;
            Cell {
                is_person: person[pixel] > 0.5,
                color: picture.pixels[pixel],
            }
        });
        let starts = faces.iter().map(|face| {
            // Bigger people are closer, and their areas are bigger.
            let speed = step as f32 / face.size.max(1.0);
            (face.center.map(|value| value / step as f32), speed)
        });
        let cells: Vec<_> = cells.collect();
        let numbers = grow(&cells, grid, &starts.collect::<Vec<_>>());
        Some(Self {
            step,
            grid,
            numbers,
        })
    }

    /// How much a pixel belongs to the chosen people. The border is soft.
    pub fn share(&self, chosen: &[usize], [x, y]: [usize; 2]) -> f32 {
        let place = |pixel: usize, axis: usize| {
            let position = (pixel as f32 + 0.5) / self.step as f32 - 0.5;
            let position = position.clamp(0.0, (self.grid[axis] - 1) as f32);
            let first = position as usize;
            let next = (first + 1).min(self.grid[axis] - 1);
            (first, next, position - first as f32)
        };
        let (left, right, across) = place(x, 0);
        let (top, bottom, down) = place(y, 1);
        let value = |x: usize, y: usize| {
            let number = usize::from(self.numbers[y * self.grid[0] + x]);
            f32::from(u8::from(chosen.contains(&number)))
        };
        let row = |y: usize| value(left, y) + (value(right, y) - value(left, y)) * across;
        row(top) + (row(bottom) - row(top)) * down
    }
}

struct Cell {
    is_person: bool,
    /// Red, green, and blue.
    color: [f32; 3],
}

fn grow(cells: &[Cell], grid: [usize; 2], starts: &[([f32; 2], f32)]) -> Vec<u8> {
    /// How much further it is outside of people.
    const OUTSIDE: f32 = 20.0;
    /// How much further it is from black to white.
    const EDGE: f32 = 60.0;
    /// Whole numbers can be sorted.
    const PRECISION: f32 = 10_000.0;

    let mut owners = vec![u8::MAX; cells.len()];
    let mut queue = BinaryHeap::new();
    for (number, (center, _)) in starts.iter().enumerate() {
        let [x, y] = [0, 1].map(|axis| (center[axis].max(0.0) as usize).min(grid[axis] - 1));
        queue.push(Reverse((0_u64, number, y * grid[0] + x)));
    }
    while let Some(Reverse((distance, number, index))) = queue.pop() {
        if owners[index] != u8::MAX {
            continue;
        }
        owners[index] = number as u8;
        let (x, y) = (index % grid[0], index / grid[0]);
        for (right, down) in (-1..=1).flat_map(|down| (-1..=1).map(move |right| (right, down))) {
            let place = (x.checked_add_signed(right), y.checked_add_signed(down));
            let (Some(x), Some(y)) = place else { continue };
            if x >= grid[0] || y >= grid[1] {
                continue;
            }
            let other = y * grid[0] + x;
            if owners[other] == u8::MAX {
                let length = (right as f32).hypot(down as f32) * starts[number].1;
                let [red, green, blue] =
                    [0, 1, 2].map(|i| (cells[other].color[i] - cells[index].color[i]).abs());
                let edge = 1.0 + red.max(green).max(blue) * EDGE;
                let outside = if cells[other].is_person { 1.0 } else { OUTSIDE };
                let length = length * edge * outside;
                let next = distance + (length * PRECISION) as u64;
                queue.push(Reverse((next, number, other)));
            }
        }
    }
    owners
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_who_an_arm_belongs_to() {
        // The person on the left reaches below the one on the right.
        let rows = [
            "XX....XX", //
            "XX....XX", //
            "XX......", //
            "XXXXXXXX",
        ];
        let cells = rows.iter().flat_map(|row| row.chars()).map(|letter| Cell {
            is_person: letter != '.',
            color: [f32::from(u8::from(letter == 'O')); 3],
        });
        let cells: Vec<_> = cells.collect();
        let owners = grow(&cells, [8, 4], &[([0.5, 0.5], 0.5), ([7.5, 0.5], 0.5)]);
        assert_eq!(owners[24..], [0; 8]);
        assert_eq!(owners[6..8], [1; 2]);
        assert!(!owners.contains(&u8::MAX));

        // Their clothes have different colors.
        let cells: Vec<_> = (0..8)
            .map(|x| Cell {
                is_person: true,
                color: [if x < 2 { 0.2 } else { 0.8 }; 3],
            })
            .collect();
        let numbers = grow(&cells, [8, 1], &[([0.5, 0.5], 0.5), ([7.5, 0.5], 0.5)]);
        assert_eq!(numbers, [0, 0, 1, 1, 1, 1, 1, 1]);
        let owners = Owners {
            step: 4,
            grid: [8, 1],
            numbers,
        };
        let shares = [0, 7, 8, 30].map(|x| owners.share(&[1], [x, 0]));
        assert_eq!(shares, [0.0, 0.375, 0.625, 1.0]);
    }
}
