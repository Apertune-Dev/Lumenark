//! The brightness of a photo, for finding things in it.

use crate::color::{encode, luminance};
use crate::linear_image::LinearImage;
use crate::parallel::for_each_row;

/// The brightness as it is seen.
pub(crate) struct Brightness {
    pub width: usize,
    pub height: usize,
    pub values: Vec<f32>,
}

impl Brightness {
    pub fn new(image: &LinearImage) -> Self {
        let (width, height) = image.dimensions();
        let mut values = vec![0.0; width as usize * height as usize];
        for_each_row(&mut values, width, |y, row, _: &mut ()| {
            for (x, value) in (0..).zip(row) {
                let [red, green, blue, _] = image.get(x, y);
                *value = encode(luminance([red, green, blue]).max(0.0));
            }
        });
        Self {
            width: width as usize,
            height: height as usize,
            values,
        }
    }

    /// Average each pixel with its neighbors, against noise.
    pub fn smoothed(&self) -> Self {
        let mut values = vec![0.0; self.values.len()];
        for_each_row(&mut values, self.width as u32, |y, row, _: &mut ()| {
            for (x, value) in row.iter_mut().enumerate() {
                let rows = (y as usize).saturating_sub(1)..(y as usize + 2).min(self.height);
                let columns = x.saturating_sub(1)..(x + 2).min(self.width);
                let count = (rows.len() * columns.len()) as f32;
                let sum: f32 = rows
                    .flat_map(|y| self.values[y * self.width..][columns.clone()].iter())
                    .sum();
                *value = sum / count;
            }
        });
        Self { values, ..*self }
    }
}
