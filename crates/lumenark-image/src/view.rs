//! Which part of a photo to render, and how large.

use lumenark_core::Frame;

use crate::effects::Place;
use crate::error::ImageError;
use crate::lens::Warp;
use crate::plan::Plan;

/// The part of an edited photo to render, and the size to render it at.
///
/// Positions count from the top left corner of the crop, if there is one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    /// Top left corner in photo pixels.
    pub origin: [f32; 2],
    /// Width and height in photo pixels.
    pub size: [f32; 2],
    /// Width and height of the result in pixels.
    pub output: [u32; 2],
    /// Read single pixels of the full-size photo when reducing, instead of
    /// averages. Looks rough, but keeps the extremes.
    pub full_detail: bool,
}

impl View {
    /// The whole photo at full resolution.
    pub fn full([width, height]: [u32; 2]) -> Self {
        Self {
            origin: [0.0, 0.0],
            size: [width as f32, height as f32],
            output: [width, height],
            full_detail: false,
        }
    }

    /// Photo pixels per output pixel, for each axis.
    pub(crate) fn pixel_step(&self) -> [f32; 2] {
        [0, 1].map(|axis| self.size[axis] / self.output[axis].max(1) as f32)
    }

    /// Where the pixels of the view are in the photo.
    pub(crate) fn sampling(&self, plan: &Plan, photo: [u32; 2]) -> Result<Sampling, ImageError> {
        let frame: Frame = plan.geometry.frame(photo);
        let step = self.pixel_step();
        let sampling_frame = Frame {
            origin: [0, 1].map(|axis| {
                let [x, y] = self.origin;
                frame.origin[axis] + x * frame.across[axis] + y * frame.down[axis]
            }),
            across: frame.across.map(|value| value * step[0]),
            down: frame.down.map(|value| value * step[1]),
            weight: {
                let [start, across, down] = frame.weight;
                [
                    start + self.origin[0] * across + self.origin[1] * down,
                    across * step[0],
                    down * step[1],
                ]
            },
        };
        let warp = Warp::for_frame(&plan.lens, photo, sampling_frame, self.output)?;
        let geometry = &plan.geometry;
        let is_moved = geometry.angle != 0.0
            || !geometry.perspective.is_neutral()
            || warp.as_ref().is_some_and(|warp| warp.moves());
        Ok(Sampling {
            place: Place {
                origin: self.origin,
                step,
                crop: geometry.output_size(photo).map(|side| side as f32),
                photo: photo[0].max(photo[1]) as f32,
            },
            warp,
            // When reducing, mipmaps contain more than single pixels.
            is_sharp: is_moved && step.iter().all(|step| *step < 1.001),
            frame: sampling_frame,
        })
    }

    /// The view to render before applying filters, and where this view is in it: the first
    /// corner and the distance between pixels. `None` if no filter is needed.
    ///
    /// It is larger, since filters need the pixels around the result. It never enlarges the
    /// photo, so filters see single photo pixels. The result is enlarged afterwards.
    pub(crate) fn before_filters(&self, plan: &Plan) -> Option<(Self, [f32; 2], [f32; 2])> {
        // Small differences between the axes come from rounding the size.
        const NEARLY_ONE: f32 = 0.99;

        // Without averages, neighbors in the view are not neighbors in the photo.
        if self.full_detail {
            // Effects can do more than filters, for example change all colors.
            return plan.has_effects().then_some((*self, [0.0; 2], [1.0; 2]));
        }
        if !plan.has_filters() {
            return None;
        }
        let step = self.pixel_step();
        let is_enlarged = step.iter().any(|step| *step < NEARLY_ONE);
        let inner_step = if is_enlarged { [1.0; 2] } else { step };
        let reach = plan.reach(inner_step[0].min(inner_step[1])) as f32;
        let mut inner = *self;
        for axis in [0, 1] {
            // Whole photo pixels stay whole ones.
            let first = if is_enlarged {
                self.origin[axis].floor()
            } else {
                self.origin[axis]
            };
            let length = (self.origin[axis] + self.size[axis] - first) / inner_step[axis];
            // An additional pixel, because enlarging reads between pixels.
            let border = reach + if is_enlarged { 1.0 } else { 0.0 };
            let count = (length - 0.01).ceil() + 2.0 * border;
            inner.origin[axis] = first - border * inner_step[axis];
            inner.output[axis] = count as u32;
            inner.size[axis] = count * inner_step[axis];
        }
        let start = [0, 1].map(|axis| (self.origin[axis] - inner.origin[axis]) / inner_step[axis]);
        Some((
            inner,
            start,
            [0, 1].map(|axis| step[axis] / inner_step[axis]),
        ))
    }

    /// The smallest mipmap level that still has a pixel for every output pixel.
    pub(crate) fn mip_level(&self, level_count: u32) -> u32 {
        if self.full_detail {
            return 0;
        }
        let [x, y] = self.pixel_step();
        let level = x.min(y).max(1.0).log2().floor() as u32;
        level.min(level_count.saturating_sub(1))
    }
}

/// Positions in the photo for the pixels of a view.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Sampling {
    /// Maps corners of pixels to the photo.
    pub frame: Frame,
    /// Where the pixels are in the crop.
    pub place: Place,
    /// Correction of the lens after that. Masks use the positions before it.
    pub warp: Option<Warp>,
    /// Whether to read 4 x 4 pixels for each one instead of 2 x 2. Positions between
    /// pixels would make the photo softer otherwise.
    pub is_sharp: bool,
}

impl Sampling {
    /// The center of a pixel. Must match `combine.wgsl` and `sample.wgsl`.
    pub fn position(&self, x: u32, y: u32) -> [f32; 2] {
        self.frame.to_photo([x, y].map(|at| at as f32 + 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mip_level() {
        let level = |scale: f32| {
            let view = View {
                origin: [0.0, 0.0],
                size: [scale * 10.0, scale * 10.0],
                output: [10, 10],
                full_detail: false,
            };
            view.mip_level(7)
        };
        assert_eq!(level(0.5), 0);
        assert_eq!(level(1.9), 0);
        assert_eq!(level(4.0), 2);
        assert_eq!(level(1000.0), 6);
    }
}
