//! Prepares colors for the screen (ADR-019).

use image::RgbaImage;

use crate::color::Matrix;
use crate::linear_image::LinearImage;
use crate::profile::{Encoder, Profile};

/// Table entries for a range of 1.
const STEPS: usize = 4096;

/// Converts photos to the colors of a screen.
#[derive(Debug, Clone)]
pub struct Display {
    encoder: Encoder,
    /// Values of each channel for light with evenly spaced square roots, for the shader.
    table: Vec<[f32; 4]>,
    is_srgb: bool,
}

impl Default for Display {
    /// A screen that shows sRGB.
    fn default() -> Self {
        Self {
            is_srgb: true,
            ..Self::from_encoder(Encoder::srgb().clone())
        }
    }
}

impl Display {
    pub fn new(profile: &Profile) -> Self {
        Self::from_encoder(Encoder::new(profile))
    }

    fn from_encoder(encoder: Encoder) -> Self {
        let table = (0..=STEPS).map(|step| {
            let light = (step as f32 / STEPS as f32).powi(2);
            let [red, green, blue] = std::array::from_fn(|i| encoder.look_up(i, light));
            [red, green, blue, 0.0]
        });
        Self {
            table: table.collect(),
            encoder,
            is_srgb: false,
        }
    }

    pub(crate) fn matrix(&self) -> &Matrix {
        &self.encoder.from_linear
    }

    pub(crate) fn table(&self) -> &[[f32; 4]] {
        &self.table
    }

    pub(crate) fn convert(&self, image: &LinearImage) -> RgbaImage {
        image.encode_8(&self.encoder)
    }

    /// Convert an image in sRGB, for example a thumbnail.
    pub fn convert_srgb(&self, image: RgbaImage) -> RgbaImage {
        if self.is_srgb {
            image
        } else {
            self.convert(&image.into())
        }
    }
}
