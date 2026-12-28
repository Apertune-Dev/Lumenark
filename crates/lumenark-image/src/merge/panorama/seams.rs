//! Chooses which photo is shown where. Seams run where the photos look the same, so that things
//! that moved are not cut.

use std::collections::VecDeque;

use super::Tile;

/// No photo.
pub(super) const NONE: u8 = u8::MAX;

/// The number of the photo for each cell of the canvas, which has this many columns and rows. The photos are added
/// in this order.
pub(super) fn choose(tiles: &[Tile], order: &[usize], [width, height]: [usize; 2]) -> Vec<u8> {
    let mut chosen = vec![NONE; width * height];
    for photo in order {
        add(&mut chosen, width, tiles, *photo);
    }
    chosen
}

/// Whether a cell shows the photos before, the new one, or whether it can be both.
#[derive(Clone, Copy, PartialEq)]
enum Cell {
    Empty,
    Old,
    New,
    Both,
}

fn add(chosen: &mut [u8], width: usize, tiles: &[Tile], photo: usize) {
    let tile = &tiles[photo];
    // One more on each side, to see what is next to the tile.
    let height = chosen.len() / width;
    let (left, top) = (tile.x.saturating_sub(1), tile.y.saturating_sub(1));
    let (right, bottom) = (
        (tile.x + tile.width + 1).min(width),
        (tile.y + tile.height + 1).min(height),
    );
    let (columns, rows) = (right - left, bottom - top);
    let global = |index: usize| (top + index / columns) * width + left + index % columns;
    let place = |index: usize| (left + index % columns, top + index / columns);
    let mut cells = vec![Cell::Empty; columns * rows];
    let mut differences = vec![0.0_f32; cells.len()];
    for (index, cell) in cells.iter_mut().enumerate() {
        let (x, y) = place(index);
        let (old, new) = (chosen[global(index)], tile.at(x, y));
        *cell = match (old, new) {
            (NONE, None) => Cell::Empty,
            (NONE, Some(_)) => Cell::New,
            (_, None) => Cell::Old,
            (old, Some(new)) => {
                let old = tiles[usize::from(old)].at(x, y).unwrap_or(new);
                let parts = (0..3).map(|k| (old[k] - new[k]).abs());
                differences[index] = parts.sum::<f32>().min(3.0);
                Cell::Both
            }
        };
    }
    let is_new = find_seam(&cells, &differences, columns);
    for (index, cell) in cells.iter().enumerate() {
        if *cell == Cell::New || (*cell == Cell::Both && is_new[index]) {
            chosen[global(index)] = photo as u8;
        }
    }
}

/// Which cells show the new photo. In large pictures, the seam is found in a smaller one first, and then only moved a little,
/// because the time grows much faster than the number of cells.
fn find_seam(cells: &[Cell], differences: &[f32], columns: usize) -> Vec<bool> {
    const ENOUGH: usize = 8_000;
    /// Cells on each side of one in the smaller picture.
    const SIDE: usize = 3;

    let both = cells.iter().filter(|cell| **cell == Cell::Both).count();
    if both <= ENOUGH {
        return cut(cells, differences, columns);
    }
    let rows = cells.len() / columns;
    let (few_columns, few_rows) = (columns.div_ceil(SIDE), rows.div_ceil(SIDE));
    let count = few_columns * few_rows;
    let mut few = vec![Cell::Empty; count];
    let mut sums = vec![(0.0, 0.0); count];
    let large = |index: usize| index / columns / SIDE * few_columns + index % columns / SIDE;
    for (index, cell) in cells.iter().enumerate() {
        let to = &mut few[large(index)];
        // What only one photo shows stays with it.
        *to = match (*to, *cell) {
            (Cell::Old, _) | (_, Cell::Old) => Cell::Old,
            (Cell::New, _) | (_, Cell::New) => Cell::New,
            (Cell::Both, _) | (_, Cell::Both) => Cell::Both,
            _ => Cell::Empty,
        };
        let sum = &mut sums[large(index)];
        *sum = (sum.0 + differences[index], sum.1 + 1.0);
    }
    let few_differences: Vec<f32> = sums.iter().map(|(sum, count)| sum / count).collect();
    let is_new = find_seam(&few, &few_differences, few_columns);
    let is_new =
        |index: usize| few[index] == Cell::New || few[index] == Cell::Both && is_new[index];
    // Away from the seam, it is decided.
    let is_same = |index: usize| {
        let (x, y) = (index % few_columns, index / few_columns);
        let mut near = (y.saturating_sub(1)..(y + 2).min(few_rows)).flat_map(|y| {
            (x.saturating_sub(1)..(x + 2).min(few_columns)).map(move |x| y * few_columns + x)
        });
        near.all(|other| few[other] == Cell::Empty || is_new(other) == is_new(index))
    };
    let decided: Vec<Option<bool>> = (0..count)
        .map(|index| is_same(index).then(|| is_new(index)))
        .collect();
    let left: Vec<Cell> = cells
        .iter()
        .enumerate()
        .map(|(index, cell)| match (cell, decided[large(index)]) {
            (Cell::Both, Some(true)) => Cell::New,
            (Cell::Both, Some(false)) => Cell::Old,
            _ => *cell,
        })
        .collect();
    let is_new = cut(&left, differences, columns);
    let is_new = is_new.into_iter().zip(&left);
    is_new
        .map(|(is_new, cell)| *cell == Cell::New || *cell == Cell::Both && is_new)
        .collect()
}

/// The way from a cell to its neighbors: right, down, left, up.
fn neighbor(index: usize, side: usize, columns: usize, count: usize) -> Option<usize> {
    match side {
        0 => (index % columns + 1 < columns).then_some(index + 1),
        1 => (index + columns < count).then_some(index + columns),
        2 => (!index.is_multiple_of(columns)).then(|| index - 1),
        _ => index.checked_sub(columns),
    }
}

/// Which cells show the new photo, so that the sum of the differences along the seam is smallest: the
/// smallest cut between the cells next to the old and to the new part (Dinic).
fn cut(cells: &[Cell], differences: &[f32], columns: usize) -> Vec<bool> {
    let count = cells.len();
    let near = |index, side| neighbor(index, side, columns, count);
    let touches = |index: usize, kind: Cell| {
        (0..4).any(|side| near(index, side).is_some_and(|next| cells[next] == kind))
    };
    let both = |index: usize| cells[index] == Cell::Both;
    let starts: Vec<usize> = (0..count)
        .filter(|index| both(*index) && touches(*index, Cell::Old))
        .collect();
    let is_end = |index| both(index) && touches(index, Cell::New) && !touches(index, Cell::Old);
    let is_end: Vec<bool> = (0..count).map(is_end).collect();
    // How much may still flow from each cell to its neighbors.
    let mut room = vec![[0_i32; 4]; count];
    for index in 0..count {
        for (side, room) in room[index].iter_mut().enumerate() {
            if let Some(next) = near(index, side).filter(|next| both(index) && both(*next)) {
                // A short seam is better, if there is no other difference.
                *room = ((differences[index] + differences[next]) * 1000.0) as i32 + 15;
            }
        }
    }
    let mut level = vec![-1_i32; count];
    loop {
        level.fill(-1);
        let mut open: VecDeque<usize> = starts.iter().copied().collect();
        starts.iter().for_each(|index| level[*index] = 0);
        let mut has_end = false;
        while let Some(index) = open.pop_front() {
            if is_end[index] {
                has_end = true;
                continue;
            }
            for (side, room) in room[index].iter().enumerate() {
                if *room > 0
                    && let Some(next) = near(index, side)
                    && level[next] < 0
                {
                    level[next] = level[index] + 1;
                    open.push_back(next);
                }
            }
        }
        if !has_end {
            break;
        }
        let mut tried = vec![0_u8; count];
        for start in &starts {
            push(*start, &mut room, &level, &is_end, &mut tried, columns);
        }
    }
    // What can still be reached belongs to the old part.
    level.into_iter().map(|level| level < 0).collect()
}

/// Send as much as possible from `start` to the ends, on ways that get closer to them with each step.
fn push(
    start: usize,
    room: &mut [[i32; 4]],
    level: &[i32],
    is_end: &[bool],
    tried: &mut [u8],
    columns: usize,
) {
    let count = room.len();
    let mut way: Vec<(usize, usize)> = Vec::new();
    let mut index = start;
    loop {
        if is_end[index] {
            let amount = way.iter().map(|(index, side)| room[*index][*side]).min();
            // Without a way, the start is an end itself.
            let Some(amount) = amount else { return };
            for (index, side) in &way {
                room[*index][*side] -= amount;
                if let Some(next) = neighbor(*index, *side, columns, count) {
                    room[next][(side + 2) % 4] += amount;
                }
            }
            // Go on where the way is still open.
            let full = way
                .iter()
                .position(|(index, side)| room[*index][*side] == 0);
            let full = full.unwrap_or(0);
            index = way[full].0;
            way.truncate(full);
        }
        let side = usize::from(tried[index]);
        if side == 4 {
            // A dead end.
            let Some((before, _)) = way.pop() else { return };
            tried[before] += 1;
            index = before;
            continue;
        }
        let next = neighbor(index, side, columns, count)
            .filter(|next| room[index][side] > 0 && level[*next] == level[index] + 1);
        if let Some(next) = next {
            way.push((index, side));
            index = next;
        } else {
            tried[index] += 1;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A photo of 30 × 20 cells. `light` gets the place on the canvas.
    fn tile(x: usize, light: impl Fn(usize, usize) -> f32) -> Tile {
        let cells = (0..600).map(|index| {
            let light = light(x + index % 30, index / 30);
            [light; 3]
        });
        Tile {
            x,
            y: 0,
            width: 30,
            height: 20,
            cells: cells.collect(),
        }
    }

    #[test]
    fn test_goes_around_what_moved() {
        // Somebody was only there in the first photo.
        let person = |x: usize, y: usize| (22..28).contains(&x) && y > 5;
        let first = tile(0, |x, y| if person(x, y) { 1.0 } else { 0.0 });
        let second = tile(20, |_, _| 0.0);
        let chosen = choose(&[first, second], &[0, 1], [50, 20]);
        assert!(chosen.iter().all(|photo| *photo != NONE));
        for y in 0..20 {
            assert_eq!((chosen[y * 50 + 5], chosen[y * 50 + 45]), (0, 1));
            let row = (20..30).filter(|x| person(*x, y));
            let photos: Vec<_> = row.map(|x| chosen[y * 50 + x]).collect();
            assert!(photos.windows(2).all(|two| two[0] == two[1]), "{photos:?}");
        }
    }

    #[test]
    fn test_large_pictures_have_the_same_seam() {
        // A narrow way in which both photos look the same, which goes up and down.
        let (columns, rows) = (300, 200);
        let way = |x: usize| 100.0 + 60.0 * (x as f32 / 40.0).sin();
        let cells: Vec<Cell> = (0..columns * rows)
            .map(|index| match index / columns {
                0 => Cell::Old,
                199 => Cell::New,
                _ => Cell::Both,
            })
            .collect();
        let differences: Vec<f32> = (0..cells.len())
            .map(|index| {
                let far = ((index / columns) as f32 - way(index % columns)).abs();
                if far < 5.0 { 0.0 } else { 1.0 }
            })
            .collect();
        let is_new = find_seam(&cells, &differences, columns);
        for x in 0..columns {
            let seam = (0..rows).position(|y| is_new[y * columns + x]).unwrap() as f32;
            assert!((seam - way(x)).abs() < 7.0, "{seam} {} at {x}", way(x));
            assert!((seam as usize..rows).all(|y| is_new[y * columns + x]));
        }
    }

    #[test]
    fn test_seam_is_short() {
        let tiles = [tile(0, |_, _| 0.0), tile(20, |_, _| 0.0)];
        let chosen = choose(&tiles, &[0, 1], [60, 20]);
        let changes = (0..20).filter(|y| {
            let row = &chosen[y * 60..][..60];
            row.windows(2).filter(|two| two[0] != two[1]).count() == 2
        });
        assert_eq!(changes.count(), 20);
        let same = chosen[..50].iter().filter(|photo| **photo == 0).count();
        assert!(
            (0..20).all(|y| chosen[y * 60..][..50].iter().filter(|p| **p == 0).count() == same)
        );
        assert_eq!(chosen[55], NONE);
    }
}
