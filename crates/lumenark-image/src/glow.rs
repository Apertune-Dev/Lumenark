//! Applies the gain map of a photo after all edits (ADR-039).

use std::fmt;
use std::sync::{Arc, Mutex, PoisonError};

use half::f16;

use crate::color::{Rgb, luminance};
use crate::error::ImageError;
use crate::gpu::GpuSource;
use crate::linear_image::LinearImage;
use crate::plan::Plan;
use crate::source::Source;
use crate::view::{Sampling, View};

/// The gain map of a photo with its repairs, so that removed lights do not stay bright.
pub struct RepairedMap {
    pub source: Source,
    /// Missing without a GPU.
    pub gpu: Option<GpuSource>,
}

/// Makes the parts of a finished photo brighter that its gain map contains.
#[derive(Clone)]
pub struct Glow {
    pub map: Arc<RepairedMap>,
    /// How much of the map to use. More than 0.
    pub weight: f32,
    /// Do not change hues, because the edits gave the photo other colors.
    pub is_gray: bool,
}

impl PartialEq for Glow {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.map, &other.map)
            && self.weight == other.weight
            && self.is_gray == other.is_gray
    }
}

impl fmt::Debug for Glow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Glow")
            .field("weight", &self.weight)
            .field("is_gray", &self.is_gray)
            .finish_non_exhaustive()
    }
}

impl Glow {
    /// Where the map has to be read for a view of a photo. Positions are those in the photo.
    pub fn sampling(plan: &Plan, view: View, photo: [u32; 2]) -> Result<Sampling, ImageError> {
        let mut sampling = view.sampling(plan, photo)?;
        // It moves with the photo, but its factors have no dark corners or fringes.
        sampling.warp = sampling.warp.map(|warp| warp.only_moves());
        // Sharp sampling would add dark and bright lines.
        sampling.is_sharp = false;
        Ok(sampling)
    }

    /// The view with the resolution of the map, to choose a mipmap level.
    pub fn view(&self, view: View, photo: [u32; 2]) -> View {
        let map: [u32; 2] = self.map.source.image().dimensions().into();
        let ratio = |axis: usize| map[axis] as f32 / photo[axis] as f32;
        View {
            size: [0, 1].map(|axis| view.size[axis] * ratio(axis)),
            ..view
        }
    }

    /// Make a rendered view of a photo brighter.
    pub fn apply(
        &self,
        image: &mut LinearImage,
        plan: &Plan,
        view: View,
        photo: [u32; 2],
    ) -> Result<(), ImageError> {
        let sampling = Self::sampling(plan, view, photo)?;
        let level = self.map.source.level_for(self.view(view, photo));
        let scale = [level.width(), level.height()];
        let scale = [0, 1].map(|axis| scale[axis] as f32 / photo[axis] as f32);
        let failure = Mutex::new(None);
        image.for_each_row(|y, row, _: &mut ()| {
            if failure
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .is_some()
            {
                return;
            }
            for (x, pixel) in (0..).zip(row) {
                let at = sampling.position(x, y);
                let [r, g, b, _] = match crate::cpu::corrected(level, scale, &sampling, at) {
                    Ok(color) => color,
                    Err(e) => {
                        *failure.lock().unwrap_or_else(PoisonError::into_inner) = Some(e);
                        return;
                    }
                };
                let [red, green, blue, alpha] = pixel.map(f16::to_f32);
                let color = self.brighten([red, green, blue], [r, g, b]);
                *pixel = crate::cpu::to_pixel(color, alpha);
            }
        });
        if let Some(e) = failure.into_inner().unwrap_or_else(PoisonError::into_inner) {
            Err(e)
        } else {
            Ok(())
        }
    }

    /// Must match `brighten.wgsl`.
    fn brighten(&self, light: Rgb, factors: Rgb) -> Rgb {
        let factors = if self.is_gray {
            [luminance(factors); 3]
        } else {
            factors
        };
        std::array::from_fn(|i| light[i] * factors[i].max(0.0).powf(self.weight))
    }
}
