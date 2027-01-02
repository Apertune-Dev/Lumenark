//! Filters that need the pixels around each pixel: noise reduction and sharpening (ADR-022),
//! the removal of fringes (ADR-033), and smoothing of skin (ADR-051).
//!
//! All work on encoded values, where noise is about equally strong in all tones. Lengths
//! are given in photo pixels, and converted to the pixels of a view here.

use lumenark_core::{NoiseReduction, OutputSharpening, Sharpening, SkinSmoothing};

use crate::cpu;
use crate::linear_image::LinearImage;

/// Number of sizes that noise is removed at. Each one is twice as large as the one before.
const LEVELS: usize = 5;
/// Noise in brightness is not removed at larger sizes, because it is hardly visible there,
/// but shadings are.
const LUMINANCE_LEVELS: usize = 4;
/// How much noise of strength 1 is left at each size. White noise would have less at large
/// sizes, but photos are interpolated, which spreads their noise.
const NOISE_AT_LEVEL: [f32; LEVELS] = [0.8, 0.35, 0.18, 0.1, 0.06];

/// Noise at the end of the slider, as standard deviation of encoded values.
const MOST_LUMINANCE_NOISE: f32 = 0.12;
const MOST_COLOR_NOISE: f32 = 0.2;
/// Unevenness of skin that disappears at the end of the slider, as standard deviation of encoded
/// values.
const MOST_UNEVENNESS: f32 = 0.014;
const MOST_UNEVEN_COLOR: f32 = 0.01;
/// Contrast that still counts as smooth at the end of the slider.
const HIGHEST_THRESHOLD: f32 = 0.1;

/// Largest number of pixels on one side that sharpening reads.
pub const MAX_BLUR: usize = 9;
/// Size of the area on each side that decides whether a pixel is sharpened.
pub const ACTIVITY_REACH: u32 = 2;

/// Sharpen an image for its output medium, after resizing and before encoding.
///
/// The preset's radius is in output pixels, so the filter runs at step 1.
/// Does nothing when the amount is 0.
pub fn sharpen_for_export(image: &mut LinearImage, settings: &OutputSharpening) {
    let sharpening = Sharpening {
        amount: settings.amount,
        radius: settings.preset.radius(),
        threshold: settings.preset.threshold(),
        ai: None,
    };
    let Some(sharpen) = Sharpen::new(&sharpening) else {
        return;
    };
    cpu::filter::apply(image, &Filter::Sharpen(sharpen), 1.0);
}

/// Apply noise reduction to an image at full resolution.
///
/// Used by the built-in denoise AI provider. Does nothing when the settings
/// are neutral. Works on encoded values at step 1 (full resolution).
pub fn apply_denoise(image: &mut LinearImage, settings: &NoiseReduction) {
    let Some(denoise) = Denoise::new(settings) else {
        return;
    };
    cpu::filter::apply(image, &Filter::Denoise(denoise), 1.0);
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Filter {
    Defringe(Defringe),
    Denoise(Denoise),
    Skin(Skin),
    Sharpen(Sharpen),
}

impl Filter {
    /// How far away pixels can be that change a result.
    pub fn reach(&self, step: f32) -> u32 {
        match self {
            Self::Defringe(defringe) => defringe.reach(step),
            Self::Denoise(denoise) => reach_of(&denoise.levels(step)),
            Self::Skin(skin) => reach_of(&skin.levels(step)),
            Self::Sharpen(sharpen) => sharpen
                .weights(step)
                .map_or(0, |weights| (weights.len() as u32 - 1).max(ACTIVITY_REACH)),
        }
    }
}

fn reach_of(levels: &[Level]) -> u32 {
    // Averages reach over two steps on each side, and comparisons over one.
    let averages: u32 = levels.iter().map(|level| 2 * level.spacing).sum();
    averages + levels.last().map_or(0, |level| level.spacing)
}

/// Prepared removal of purple and green fringes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Defringe {
    /// How much of the color to remove, from 0 to 1.
    pub purple: f32,
    pub green: f32,
}

impl Defringe {
    /// Farthest distance to an edge in photo pixels.
    const REACH: f32 = 9.0;
    /// How much an edge counts less for each photo pixel of distance. Next to an edge from
    /// black to white, everything up to 5 pixels away still counts completely.
    const FALLOFF: f32 = 1.0 / Self::REACH;

    pub fn new(settings: &lumenark_core::Defringe) -> Self {
        let [purple, green] =
            [settings.purple, settings.green].map(|value| (value / 100.0).clamp(0.0, 1.0));
        Self { purple, green }
    }

    /// How far to look for an edge in a view with `step` photo pixels per pixel. Fringes are
    /// not visible if they are smaller than a pixel, so 0 means that nothing changes.
    pub fn reach(&self, step: f32) -> u32 {
        (Self::REACH / step.max(1.0)) as u32
    }

    /// How much an edge counts less for each pixel of the view.
    pub fn falloff(step: f32) -> f32 {
        Self::FALLOFF * step.max(1.0)
    }
}

/// Prepared noise reduction.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Denoise {
    /// Standard deviation of the noise.
    luminance: f32,
    color: f32,
    /// How much stronger than noise a structure must be to stay.
    caution: f32,
}

/// How to weaken structures of one size.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Level {
    /// Distance between the pixels to read.
    pub spacing: u32,
    /// Squared differences that disappear, for brightness and color. Stronger ones become weaker
    /// by this.
    pub noise: [f32; 2],
}

impl Denoise {
    /// `None` if nothing changes.
    pub fn new(settings: &NoiseReduction) -> Option<Self> {
        // Fine steps are needed most for weak noise.
        let strength = |value: f32| (value / 100.0).clamp(0.0, 1.0).powi(2);
        (!settings.is_neutral()).then(|| Self {
            luminance: MOST_LUMINANCE_NOISE * strength(settings.luminance),
            color: MOST_COLOR_NOISE * strength(settings.color),
            caution: 3.0 - 2.0 * (settings.detail / 100.0).clamp(0.0, 1.0),
        })
    }

    /// What to do for a view with `step` photo pixels per pixel, which is at least 1.
    ///
    /// Reduced views have less noise already, and none that is smaller than their pixels.
    pub fn levels(&self, step: f32) -> Vec<Level> {
        let hidden = (step.max(1.0).log2() + 0.01) as usize;
        let noise = |deviation: f32| self.caution * deviation * deviation;
        (hidden..LEVELS)
            .enumerate()
            .map(|(index, level)| {
                let left = NOISE_AT_LEVEL[index] / step.max(1.0);
                let has_luminance = level < LUMINANCE_LEVELS;
                Level {
                    spacing: 1 << index,
                    noise: [
                        if has_luminance {
                            noise(self.luminance * left)
                        } else {
                            0.0
                        },
                        noise(self.color * left),
                    ],
                }
            })
            .collect()
    }
}

/// Prepared smoothing of skin.
///
/// Works like noise reduction, but on structures between pores and the shape of a face. Strong
/// ones stay, such as the border of an eye.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skin {
    /// Standard deviation of the unevenness.
    luminance: f32,
    color: f32,
    /// The part of the finest structures that stays, from 0 to 1.
    texture: f32,
    /// Of the largest structures, in photo pixels.
    size: f32,
}

impl Skin {
    /// `None` if nothing changes.
    pub fn new(settings: &SkinSmoothing) -> Option<Self> {
        let part = |value: f32| (value / 100.0).clamp(0.0, 1.0);
        let sizes = SkinSmoothing::SIZE_RANGE;
        (!settings.is_neutral()).then(|| Self {
            luminance: MOST_UNEVENNESS * part(settings.amount),
            color: MOST_UNEVEN_COLOR * part(settings.color),
            texture: part(settings.texture),
            size: settings.size.clamp(*sizes.start(), *sizes.end()),
        })
    }

    /// What to do for a view with `step` photo pixels per pixel, which is at least 1. Changes
    /// gradually with the step, so that zooming does not change how the skin looks.
    pub fn levels(&self, step: f32) -> Vec<Level> {
        /// Red areas are larger than pimples.
        const COLOR_SIZE: f32 = 2.0;
        /// Structures up to this part of the size are texture.
        const FINE: f32 = 0.25;
        /// Enough for the largest size.
        const MOST: u32 = 9;

        // 1 for structures that are not larger than the limit, and 0 from twice as much.
        let up_to = |size: f32, limit: f32| (1.0 - (size / limit).log2()).clamp(0.0, 1.0);
        let level = |index: u32| {
            let spacing = 1 << index;
            let size = 2.0 * spacing as f32 * step.max(1.0);
            let less = 1.0 - self.texture * up_to(size, FINE * self.size);
            let deviation = [
                self.luminance * less * up_to(size, self.size),
                self.color * up_to(size, COLOR_SIZE * self.size),
            ];
            Level {
                spacing,
                noise: deviation.map(|value| value * value),
            }
        };
        let mut levels: Vec<_> = (0..MOST).map(level).collect();
        let used = levels.iter().rposition(|level| level.noise != [0.0; 2]);
        levels.truncate(used.map_or(0, |last| last + 1));
        levels
    }
}

/// Prepared sharpening.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Sharpen {
    /// Factor for the difference to the blurred photo.
    pub strength: f32,
    /// Standard deviation of the blur in photo pixels.
    radius: f32,
    /// Contrast below which nothing is sharpened.
    pub threshold: f32,
}

impl Sharpen {
    /// `None` if nothing changes.
    pub fn new(settings: &Sharpening) -> Option<Self> {
        let radius = Sharpening::RADIUS_RANGE;
        (!settings.is_neutral()).then(|| Self {
            strength: 2.0 * (settings.amount / 100.0).min(1.0),
            radius: settings.radius.clamp(*radius.start(), *radius.end()),
            threshold: HIGHEST_THRESHOLD * (settings.threshold / 100.0).clamp(0.0, 1.0).powi(2),
        })
    }

    /// Weights of the blur for the middle and the pixels on one side. `None` if the details
    /// are too small to be visible with `step` photo pixels per pixel.
    pub fn weights(&self, step: f32) -> Option<Vec<f32>> {
        const SMALLEST: f32 = 0.25;

        let deviation = self.radius / step.max(1.0);
        if deviation < SMALLEST {
            return None;
        }
        let reach = ((3.0 * deviation).ceil() as usize).min(MAX_BLUR);
        let weight = |distance: usize| (-0.5 * (distance as f32 / deviation).powi(2)).exp();
        let total = 1.0 + 2.0 * (1..=reach).map(weight).sum::<f32>();
        Some((0..=reach).map(|at| weight(at) / total).collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_neutral_settings_need_no_filter() {
        assert_eq!(Denoise::new(&NoiseReduction::default()), None);
        assert_eq!(Sharpen::new(&Sharpening::default()), None);
    }

    #[test]
    fn test_reduced_views_need_less() {
        let denoise = Denoise::new(&NoiseReduction {
            luminance: 50.0,
            color: 50.0,
            ..Default::default()
        });
        let denoise = denoise.unwrap();
        assert_eq!(denoise.levels(1.0).len(), 5);
        assert_eq!(denoise.levels(1.9).len(), 5);
        assert_eq!(denoise.levels(4.0).len(), 3);
        assert_eq!(denoise.levels(40.0), []);
        assert!(denoise.levels(4.0)[0].noise[0] < denoise.levels(1.0)[0].noise[0]);
        assert_eq!(Filter::Denoise(denoise).reach(1.0), 78);
        assert_eq!(Filter::Denoise(denoise).reach(40.0), 0);

        let sharpen = Sharpen::new(&Sharpening {
            amount: 50.0,
            radius: 3.0,
            ..Default::default()
        });
        let sharpen = sharpen.unwrap();
        assert_eq!(Filter::Sharpen(sharpen).reach(1.0), 9);
        assert_eq!(Filter::Sharpen(sharpen).reach(3.0), 3);
        assert_eq!(sharpen.weights(20.0), None);
        let weights = sharpen.weights(1.0).unwrap();
        let sum = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();
        assert!((sum - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_skin_levels_change_gradually() {
        assert_eq!(Skin::new(&SkinSmoothing::default()), None);
        let skin = Skin::new(&SkinSmoothing {
            amount: 50.0,
            color: 50.0,
            texture: 100.0,
            size: 32.0,
        });
        let skin = skin.unwrap();
        let levels = skin.levels(1.0);
        // Pores stay, and what is larger than the size as well, apart from its color.
        assert_eq!(levels[0].noise[0], 0.0);
        assert!(levels[3].noise[0] > 0.0);
        assert_eq!(levels.last().unwrap().noise[0], 0.0);
        // The same structures in a reduced view.
        assert_eq!(skin.levels(4.0)[1].noise, levels[3].noise);
        assert_eq!(skin.levels(500.0), []);
        assert_eq!(Filter::Skin(skin).reach(500.0), 0);
        let near = [2.0, 2.001].map(|step| skin.levels(step)[2].noise[0]);
        assert!((near[0] - near[1]).abs() < 1e-5);
    }

    use lumenark_core::SharpenPreset;

    /// Two stripes in linear light, with an edge between them.
    fn edge_image() -> LinearImage {
        let image = image::Rgba32FImage::from_fn(16, 8, |x, _| {
            let value = if x < 8 { 0.1 } else { 0.6 };
            image::Rgba([value, value, value, 1.0])
        });
        LinearImage::from_rgba32f(image)
    }

    fn sharpen(image: &mut LinearImage, amount: f32) {
        sharpen_for_export(
            image,
            &OutputSharpening {
                preset: SharpenPreset::Screen,
                amount,
            },
        );
    }

    #[test]
    fn test_output_sharpening_amount_zero_changes_nothing() {
        let mut image = edge_image();
        let before = image.clone();
        sharpen(&mut image, 0.0);
        for y in 0..image.height() {
            for x in 0..image.width() {
                assert_eq!(image.get(x, y), before.get(x, y));
            }
        }
    }

    #[test]
    fn test_output_sharpening_leaves_flat_areas_alone() {
        let flat = LinearImage::from_rgba32f(image::Rgba32FImage::from_pixel(
            8,
            8,
            image::Rgba([0.3, 0.3, 0.3, 1.0]),
        ));
        let mut image = flat.clone();
        sharpen(&mut image, 100.0);
        for y in 0..image.height() {
            for x in 0..image.width() {
                let after = image.get(x, y);
                let before = flat.get(x, y);
                for i in 0..4 {
                    assert!((after[i] - before[i]).abs() < 1e-3, "pixel {x},{y}");
                }
            }
        }
    }

    #[test]
    fn test_output_sharpening_steepens_edges() {
        let mut image = edge_image();
        let before = image.clone();
        sharpen(&mut image, 50.0);
        // The dark side of the edge gets darker, the bright side brighter.
        assert!(image.get(7, 4)[0] < before.get(7, 4)[0]);
        assert!(image.get(8, 4)[0] > before.get(8, 4)[0]);
        // Far from the edge nothing changes.
        for x in 0..4 {
            assert!((image.get(x, 4)[0] - before.get(x, 4)[0]).abs() < 1e-3);
        }
    }
}
