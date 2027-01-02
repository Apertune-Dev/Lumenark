//! What a neural network finds that sharpens a photo, and how edits use it (ADR-073).
//!
//! The network says by how much the light of each pixel changes. From that comes a second photo, which has the same
//! lens, crop, and repairs as the first. Edits compare the two, so that each layer can use as much of the
//! difference as it wants, at any size.

use std::fmt;
use std::sync::Arc;

use half::f16;

use crate::color::{Rgb, luminance};
use crate::cpu::to_pixel;
use crate::linear_image::LinearImage;
use crate::renderer::Photo;
use crate::repair::Patch;

/// The most that light changes. The network was trained with the same limit.
const MOST_STOPS: f32 = 3.0;
/// Keeps noise in almost black places from becoming large factors. Must match `reveal.wgsl`.
const DARKEST: f32 = 1e-3;

/// By how many stops the light of each pixel has to change so that the photo is sharp.
pub struct SharpnessChange {
    size: [u32; 2],
    stops: Vec<f16>,
}

impl SharpnessChange {
    /// No change yet, for a photo with this size.
    pub fn new(size: [u32; 2]) -> Self {
        Self {
            size,
            stops: vec![f16::ZERO; size[0] as usize * size[1] as usize],
        }
    }

    /// Use the middle of a square from the network, which starts at `start` in the photo. `margin`
    /// is not used on each side. The part outside of the photo is left out. Only the first number
    /// for each pixel counts, because all colors change by the same.
    pub fn set_square(&mut self, start: [i32; 2], side: u32, margin: u32, values: &[f32]) {
        let inner = margin..side.saturating_sub(margin);
        let place = |start: i32, offset: u32, size: u32| {
            let place = u32::try_from(start + offset as i32).ok();
            place.filter(|place| *place < size)
        };
        for row in inner.clone() {
            let Some(y) = place(start[1], row, self.size[1]) else {
                continue;
            };
            for column in inner.clone() {
                let Some(x) = place(start[0], column, self.size[0]) else {
                    continue;
                };
                let stops = values[(row * side + column) as usize];
                self.stops[y as usize * self.size[0] as usize + x as usize] =
                    f16::from_f32(stops.clamp(-MOST_STOPS, MOST_STOPS));
            }
        }
    }
}

/// The sharp version of a photo with its repairs.
#[derive(Clone)]
pub struct Sharper {
    pub(crate) photo: Arc<Photo>,
    pub(crate) patches: Vec<Arc<Patch>>,
}

impl PartialEq for Sharper {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.photo, &other.photo) && self.patches == other.patches
    }
}

impl fmt::Debug for Sharper {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sharper").finish_non_exhaustive()
    }
}

/// Change the light of an edited pixel as much as it differs between the photo and its sharp version.
/// Must match `reveal.wgsl`.
pub(crate) fn reveal(color: Rgb, soft: Rgb, sharp: Rgb, amount: f32) -> Rgb {
    let [soft, sharp] = [soft, sharp].map(|color| luminance(color).max(0.0) + DARKEST);
    let factor = (sharp / soft).powf(amount);
    color.map(|light| light * factor)
}

impl Photo {
    /// The same photo after the change, which is not on the graphics card yet.
    pub fn sharpened(&self, change: &SharpnessChange) -> Self {
        let image = self.image();
        let mut result = LinearImage::new(image.width(), image.height());
        let width = image.width() as usize;
        result.for_each_row(|y, row, _: &mut ()| {
            let stops = &change.stops[y as usize * width..][..width];
            for ((pixel, before), stops) in row.iter_mut().zip(image.row(y)).zip(stops) {
                let [r, g, b, alpha] = before.map(f16::to_f32);
                let factor = stops.to_f32().exp2();
                *pixel = to_pixel([r, g, b].map(|light| light * factor), alpha);
            }
        });
        self.with_image(result)
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};
    use lumenark_core::{
        AiSharpening, EditGraph, Geometry, ImageId, Layer, LayerType, Mask, MaskCombine,
        MaskComponent, MaskShape, Repair, RepairKind,
    };

    use super::*;
    use crate::{Renderer, View};

    const SIZE: [u32; 2] = [64, 48];

    fn grey() -> RgbaImage {
        RgbaImage::from_pixel(SIZE[0], SIZE[1], Rgba([120, 120, 120, 255]))
    }

    /// A photo whose left half gets one stop brighter, and the other half one stop darker.
    fn photo_with_change(renderer: &Renderer) -> Photo {
        let photo = renderer.prepare(grey(), None);
        let mut change = SharpnessChange::new(SIZE);
        let values: Vec<f32> = (0..64 * 64)
            .map(|at| if at % 64 < 32 { 1.0 } else { -1.0 })
            .collect();
        change.set_square([0, 0], 64, 0, &values);
        let sharper = renderer.upload(photo.sharpened(&change));
        photo.with_sharper(Some(Arc::new(sharper)))
    }

    fn graph(amount: f32) -> EditGraph {
        let mut graph = EditGraph::new(ImageId::new());
        graph.base.sharpening.ai = Some(AiSharpening {
            amount,
            ..AiSharpening::default()
        });
        graph
    }

    /// Light on both sides, compared with the photo before.
    fn stops(renderer: &Renderer, photo: &Photo, graph: &EditGraph) -> [f32; 2] {
        let result = renderer.render_full(photo, graph).unwrap();
        let before = photo.image().get(0, 0)[1];
        let y = result.height() / 2;
        [8, result.width() - 8].map(|x| (result.get(x, y)[1] / before).log2())
    }

    fn assert_close(found: [f32; 2], expected: [f32; 2]) {
        for (found, expected) in found.into_iter().zip(expected) {
            assert!((found - expected).abs() < 0.03, "{found} {expected}");
        }
    }

    #[test]
    fn test_amount_and_other_edits() {
        let renderer = Renderer::cpu();
        let photo = photo_with_change(&renderer);
        let found = |graph: &EditGraph| stops(&renderer, &photo, graph);
        assert_close(found(&graph(0.0)), [0.0, 0.0]);
        assert_close(found(&graph(100.0)), [1.0, -1.0]);
        assert_close(found(&graph(50.0)), [0.5, -0.5]);
        let mut brighter = graph(100.0);
        brighter.base.light.exposure = 1.0;
        assert_close(found(&brighter), [2.0, 0.0]);
        // It turns with the photo.
        let mut turned = graph(100.0);
        turned.geometry = Geometry {
            quarter_turns: 2,
            ..turned.geometry
        };
        assert_close(found(&turned), [-1.0, 1.0]);
        // Nothing happens before the network ran.
        let photo = photo.with_sharper(None);
        assert_close(stops(&renderer, &photo, &graph(100.0)), [0.0, 0.0]);
    }

    #[test]
    fn test_only_where_the_mask_of_a_layer_allows_it() {
        let renderer = Renderer::cpu();
        let photo = photo_with_change(&renderer);
        let mut layer = Layer::adjustments("Sharper", graph(100.0).base);
        layer.mask = Some(Mask::new(vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::LinearGradient {
                start: [0.45, 0.5],
                end: [0.55, 0.5],
            },
        }]));
        let mut graph = graph(0.0);
        graph.add_layer(layer);
        let [left, right] = stops(&renderer, &photo, &graph);
        assert!(
            (left.abs() < 0.03) != (right.abs() < 0.03),
            "only one side changes: {left} {right}"
        );
        assert!(matches!(
            graph.layers[0].layer_type,
            LayerType::Adjustments(_)
        ));
    }

    #[test]
    fn test_repairs_replace_the_change_too() {
        let renderer = Renderer::cpu();
        let photo = photo_with_change(&renderer);
        let mut graph = graph(100.0);
        // The right side gets a part of the left one.
        graph.repairs = vec![Repair {
            kind: RepairKind::Clone,
            points: vec![[56.0 / 64.0, 0.5]],
            radius: 0.06,
            softness: 0.0,
            offset: [-0.6, 0.0],
        }];
        assert_close(stops(&renderer, &photo, &graph), [1.0, 1.0]);
        graph.repairs.clear();
        assert_close(stops(&renderer, &photo, &graph), [1.0, -1.0]);
    }

    #[test]
    fn test_reduced_views_stay_as_bright() {
        // Pixels that alternate by one stop have to be as bright together as their average light.
        let renderer = Renderer::cpu();
        let photo = renderer.prepare(grey(), None);
        let mut change = SharpnessChange::new(SIZE);
        let values: Vec<f32> = (0..64 * 64)
            .map(|at| if at % 2 == 0 { 1.0 } else { -1.0 })
            .collect();
        change.set_square([0, 0], 64, 0, &values);
        let photo = photo.with_sharper(Some(Arc::new(photo.sharpened(&change))));
        let view = View {
            output: [8, 6],
            ..View::full(SIZE)
        };
        let result = renderer.render_view(&photo, &graph(100.0), view).unwrap();
        let before = photo.image().get(0, 0)[1];
        let light = result.get(4, 3)[1] / before;
        assert!((light - 1.25).abs() < 0.02, "{light}");
    }

    #[test]
    fn test_squares_without_their_margin() {
        let mut change = SharpnessChange::new([3, 2]);
        let mut values = vec![9.0; 4 * 4];
        values[4 + 2] = 0.5;
        values[2 * 4 + 1] = -7.0;
        change.set_square([-1, 0], 4, 1, &values);
        let stops: Vec<f32> = change.stops.iter().map(|stops| stops.to_f32()).collect();
        assert_eq!(stops, [0.0, 0.0, 0.0, MOST_STOPS, 0.5, 0.0]);
    }
}
