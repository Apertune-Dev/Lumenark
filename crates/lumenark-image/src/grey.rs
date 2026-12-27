//! Measures something that should be grey, for the white balance.

use lumenark_core::{ADJUSTMENT_RANGE, Adjustments, EditGraph, WhiteBalance};

use crate::adjust::{Adjust, neutralize};
use crate::camera_profile::Development;
use crate::color::{Rgb, encode};
use crate::error::ImageError;
use crate::renderer::Photo;

/// About 253 of 255 when encoded. Burned out areas have lost their color.
const TOO_BRIGHT: f32 = 0.98;

/// Why a place says nothing about the color of the light.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GreyProblem {
    TooDark,
    TooBright,
}

/// The color of a small area around a place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GreySample {
    /// In sRGB from 0 to 1, as the photo looks with a white balance but without other edits.
    pub color: [f32; 3],
    /// What makes it grey, as far as the range allows.
    pub white_balance: Result<WhiteBalance, GreyProblem>,
}

impl GreySample {
    /// Whether the color is so strong that it cannot become grey.
    pub fn is_out_of_range(&self) -> bool {
        self.white_balance.is_ok_and(|found| {
            [found.temperature, found.tint]
                .iter()
                .any(|value| value.abs() >= *ADJUSTMENT_RANGE.end())
        })
    }

    /// Whether it is grey already, apart from differences that nobody sees.
    pub fn is_grey(&self) -> bool {
        let highest = self.color.into_iter().fold(0.0, f32::max);
        let lowest = self.color.into_iter().fold(1.0, f32::min);
        highest - lowest < 0.012
    }
}

impl Photo {
    /// Measure the photo at a position given as fractions of its size. `shown` is the white
    /// balance that its color is returned with.
    pub fn grey_sample(
        &self,
        position: [f32; 2],
        graph: &EditGraph,
        shown: WhiteBalance,
    ) -> Result<GreySample, ImageError> {
        let mut color = self.average_color(position, graph)?;
        // One burned out channel is enough to change the color. In RAW photos, red and blue can be
        // above white and still right. Green reaches its limit first, and is estimated from there.
        let is_burned_out = match self.shared_look() {
            Some(_) => color[1] >= TOO_BRIGHT,
            None => color.iter().any(|light| *light >= TOO_BRIGHT),
        };
        // The white balance comes after the profile of the camera. The photo is shown without a
        // profile that is missing.
        let development = match self.shared_look() {
            Some(look) => Development::new(look, &graph.profile)
                .unwrap_or_else(|_| Development::standard(look)),
            None => Development::default(),
        };
        if let Some(table) = &development.before {
            color = table.apply(color);
        }
        let white_balance = match neutralize(color) {
            _ if is_burned_out => Err(GreyProblem::TooBright),
            Some([temperature, tint]) => Ok(WhiteBalance { temperature, tint }),
            None => Err(GreyProblem::TooDark),
        };
        let adjustments = Adjustments {
            white_balance: shown,
            ..Adjustments::default()
        };
        let mut color: Rgb = Adjust::new(&adjustments).apply(color);
        if let Some(curve) = &development.curve {
            color = curve.apply(color);
        }
        Ok(GreySample {
            color: color.map(|light| encode(light.clamp(0.0, 1.0))),
            white_balance,
        })
    }
}

#[cfg(test)]
mod tests {
    use half::f16;
    use lumenark_core::ImageId;

    use super::*;
    use crate::linear_image::LinearImage;
    use crate::look::Look;

    fn sample(color: Rgb, look: Option<Look>, shown: WhiteBalance) -> GreySample {
        let mut image = LinearImage::new(8, 8);
        image.for_each_row(|_, row, _: &mut ()| {
            row.fill([color[0], color[1], color[2], 1.0].map(f16::from_f32));
        });
        let graph = EditGraph::new(ImageId::new());
        let photo = Photo::new(image, look);
        photo.grey_sample([0.5, 0.5], &graph, shown).unwrap()
    }

    #[test]
    fn test_color_becomes_grey() {
        let warm = [0.4, 0.3, 0.2];
        let before = sample(warm, None, WhiteBalance::default());
        assert!(!before.is_grey() && !before.is_out_of_range());
        assert!((before.color[0] - encode(0.4)).abs() < 1e-3);
        let after = sample(warm, None, before.white_balance.unwrap());
        assert!(after.is_grey(), "{:?}", after.color);
        // The answer does not depend on what is shown.
        assert_eq!(after.white_balance, before.white_balance);

        let red = sample([0.9, 0.05, 0.02], None, WhiteBalance::default());
        assert!(red.is_out_of_range());
    }

    #[test]
    fn test_places_without_a_color() {
        let problem = |color, look| sample(color, look, WhiteBalance::default()).white_balance;
        assert_eq!(problem([0.001; 3], None), Err(GreyProblem::TooDark));
        assert_eq!(problem([1.0, 0.9, 0.7], None), Err(GreyProblem::TooBright));
        let raw = || Look::new(&[[0.0, 0.0], [1.0, 1.0]]);
        assert!(problem([1.2, 0.9, 0.7], raw()).is_ok());
        assert_eq!(problem([1.2, 1.0, 0.7], raw()), Err(GreyProblem::TooBright));
    }
}
