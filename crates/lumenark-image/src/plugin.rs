//! Effects that are not a part of this crate, because plugins provide them.
//!
//! They are the same for the whole process. Photos are rendered in many places, for example for
//! thumbnails, exports, and other applications, and none of them must leave out an effect because
//! nobody told it which ones exist.

use std::collections::BTreeMap;
use std::fmt;
use std::num::NonZero;
use std::sync::{Arc, PoisonError, RwLock};

use half::f16;

use crate::error::ImageError;
use crate::linear_image::LinearImage;

/// The part of a photo that an effect changes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EffectPart {
    pub width: u32,
    pub height: u32,
    /// Pixels of this part for each pixel of the photo. Smaller than 1 in most previews.
    pub scale: f32,
    /// Where the top left corner is in the cropped photo, in its pixels. Can be outside.
    pub origin: [f32; 2],
    /// Size of the cropped photo in its pixels.
    pub photo: [f32; 2],
}

/// Changes pixels depending on settings. Must give the same result every time, no matter into
/// which parts the photo is divided.
pub trait Effect: Send + Sync {
    /// Changes whenever results can be different, so that stored ones are not used any more.
    fn version(&self) -> String;

    /// How far away pixels can be that change a result, in pixels of the photo.
    fn reach(&self, values: &BTreeMap<String, f32>) -> f32;

    /// Change red, green, and blue of all pixels, row by row. They are linear light, like in
    /// [`LinearImage`]. The last value of each pixel is its opacity, whose changes are ignored.
    fn run(
        &self,
        pixels: &mut [[f32; 4]],
        part: EffectPart,
        values: &BTreeMap<String, f32>,
    ) -> Result<(), String>;
}

struct Known {
    effect: Arc<dyn Effect>,
    /// Why it is not used any more.
    failure: Option<String>,
}

static EFFECTS: RwLock<BTreeMap<String, Known>> = RwLock::new(BTreeMap::new());

/// Use exactly these effects from now on, given with the plugins they belong to. Those that
/// failed before get another chance.
pub fn set_effects(effects: impl IntoIterator<Item = (String, Arc<dyn Effect>)>) {
    let effects = effects.into_iter().map(|(plugin, effect)| {
        let failure = None;
        (plugin, Known { effect, failure })
    });
    *EFFECTS.write().unwrap_or_else(PoisonError::into_inner) = effects.collect();
}

/// Why photos are shown without the effect of a plugin. `None` if it works.
pub fn effect_problem(plugin: &str) -> Option<String> {
    find(plugin).err()
}

/// The version of the effect of a plugin. `None` if photos are shown without it.
pub fn effect_version(plugin: &str) -> Option<String> {
    Some(find(plugin).ok()?.version())
}

/// Every failure can take a while, so an effect is not used again after the first one.
fn report_failure(plugin: &str, message: &str) {
    let mut effects = EFFECTS.write().unwrap_or_else(PoisonError::into_inner);
    if let Some(known) = effects.get_mut(plugin) {
        known.failure = Some(message.to_string());
    }
}

fn find(plugin: &str) -> Result<Arc<dyn Effect>, String> {
    let effects = EFFECTS.read().unwrap_or_else(PoisonError::into_inner);
    match effects.get(plugin) {
        None => Err("the plugin is not installed or switched off".into()),
        Some(Known {
            failure: Some(failure),
            ..
        }) => Err(failure.clone()),
        Some(known) => Ok(Arc::clone(&known.effect)),
    }
}

/// An effect with its settings, ready to run.
#[derive(Clone)]
pub struct PreparedEffect {
    effect: Arc<dyn Effect>,
    settings: lumenark_core::PluginEffect,
}

impl fmt::Debug for PreparedEffect {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        self.settings.fmt(f)
    }
}

impl PartialEq for PreparedEffect {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.effect, &other.effect) && self.settings == other.settings
    }
}

impl PreparedEffect {
    pub fn new(settings: &lumenark_core::PluginEffect) -> Result<Self, ImageError> {
        let effect = find(&settings.plugin).map_err(|message| ImageError::Effect {
            name: settings.name.clone(),
            message,
        })?;
        Ok(Self {
            effect,
            settings: settings.clone(),
        })
    }

    /// Like [`Effect::reach`], in pixels of a view with `step` photo pixels per pixel.
    pub fn reach(&self, step: f32) -> u32 {
        /// Every image is enlarged by this on all sides.
        const HIGHEST: f32 = 1000.0;

        let reach = self.effect.reach(&self.settings.values);
        (reach.clamp(0.0, HIGHEST) / step).ceil() as u32
    }

    /// Change an image. `part` says where it is in the photo.
    pub fn apply(&self, image: &mut LinearImage, part: EffectPart) -> Result<(), ImageError> {
        let result = self.run_strips(image, part);
        result.map_err(|message| {
            report_failure(&self.settings.plugin, &message);
            ImageError::Effect {
                name: self.settings.name.clone(),
                message,
            }
        })
    }

    /// Divide the image between all CPU cores.
    fn run_strips(&self, image: &mut LinearImage, part: EffectPart) -> Result<(), String> {
        /// Smaller strips are not worth the effort.
        const MIN_ROWS: usize = 64;

        let (width, height) = (part.width as usize, part.height as usize);
        if width == 0 || height == 0 {
            return Ok(());
        }
        // The rows around a strip that its pixels depend on.
        let border = self.reach(1.0 / part.scale) as usize;
        let threads = std::thread::available_parallelism().map_or(1, NonZero::get);
        let rows = height.div_ceil(threads).max(MIN_ROWS).max(2 * border);

        let original = image.pixels().to_vec();
        let strips = image.pixels_mut().chunks_mut(width * rows).enumerate();
        std::thread::scope(|scope| {
            let workers: Vec<_> = strips
                .map(|(index, strip)| {
                    let original = &original;
                    scope.spawn(move || {
                        let first = index * rows;
                        let top = first.saturating_sub(border);
                        let bottom = (first + rows + border).min(height);
                        let below = &original[top * width..bottom * width];
                        let mut pixels: Vec<_> =
                            below.iter().map(|pixel| pixel.map(f16::to_f32)).collect();
                        let [x, y] = part.origin;
                        let part = EffectPart {
                            height: (bottom - top) as u32,
                            origin: [x, y + top as f32 / part.scale],
                            ..part
                        };
                        self.effect.run(&mut pixels, part, &self.settings.values)?;
                        let results = &pixels[(first - top) * width..];
                        for (pixel, result) in strip.iter_mut().zip(results) {
                            for (value, new) in pixel.iter_mut().zip(&result[..3]) {
                                *value = to_light(*new);
                            }
                        }
                        Ok(())
                    })
                })
                .collect();
            workers.into_iter().try_for_each(|worker| {
                // A panic was already reported. Edits must not be lost because of a plugin.
                worker.join().unwrap_or_else(|_| Err("it crashed".into()))
            })
        })
    }
}

/// Results of plugins can be anything.
fn to_light(value: f32) -> f16 {
    if value.is_nan() {
        f16::ZERO
    } else {
        f16::from_f32(value.clamp(f16::MIN.to_f32(), f16::MAX.to_f32()))
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{Layer, PluginEffect};

    use super::*;
    use crate::renderer::{Preview, Renderer};
    use crate::test_support::{graph, photo};
    use crate::view::View;

    /// Adds the average of a square to every pixel, and something that depends on the place.
    struct Average;

    impl Effect for Average {
        fn version(&self) -> String {
            "1".into()
        }

        fn reach(&self, values: &BTreeMap<String, f32>) -> f32 {
            values["radius"]
        }

        fn run(
            &self,
            pixels: &mut [[f32; 4]],
            part: EffectPart,
            values: &BTreeMap<String, f32>,
        ) -> Result<(), String> {
            let before = pixels.to_vec();
            let radius = (values["radius"] * part.scale).round() as i64;
            let (width, height) = (i64::from(part.width), i64::from(part.height));
            for y in 0..height {
                for x in 0..width {
                    let mut sum = [0.0; 3];
                    for near in [[-radius, 0], [radius, 0], [0, -radius], [0, radius]] {
                        let x = (x + near[0]).clamp(0, width - 1);
                        let y = (y + near[1]).clamp(0, height - 1);
                        let pixel = before[(y * width + x) as usize];
                        sum = [0, 1, 2].map(|i| sum[i] + pixel[i] / 8.0);
                    }
                    let down = (part.origin[1] + (y as f32 + 0.5) / part.scale) / part.photo[1];
                    let pixel = &mut pixels[(y * width + x) as usize];
                    *pixel = [sum[0], sum[1], down.clamp(0.0, 1.0), 0.0];
                }
            }
            Ok(())
        }
    }

    struct Broken;

    impl Effect for Broken {
        fn version(&self) -> String {
            "2".into()
        }

        fn reach(&self, _: &BTreeMap<String, f32>) -> f32 {
            f32::INFINITY
        }

        fn run(
            &self,
            pixels: &mut [[f32; 4]],
            _: EffectPart,
            _: &BTreeMap<String, f32>,
        ) -> Result<(), String> {
            pixels.fill([f32::NAN; 4]);
            Err("it stopped".into())
        }
    }

    fn effect(plugin: &str) -> Layer {
        Layer::effect(PluginEffect {
            plugin: plugin.into(),
            name: "Test".into(),
            values: [("radius".to_string(), 5.0)].into(),
        })
    }

    /// All in one test, because effects belong to the whole process.
    #[test]
    fn test_effects() {
        let effects: [(String, Arc<dyn Effect>); 2] = [
            ("average".into(), Arc::new(Average)),
            ("broken".into(), Arc::new(Broken)),
        ];
        set_effects(effects);
        let renderer = Renderer::cpu();
        let image = photo(150, 400);
        let prepared = renderer.prepare(image.clone(), None);
        let edits = graph(vec![effect("average")]);

        // The same as with the whole image at once.
        let result = renderer.render_full(&prepared, &edits).unwrap();
        let mut expected = LinearImage::from(image);
        let mut pixels: Vec<_> = expected
            .pixels()
            .iter()
            .map(|p| p.map(f16::to_f32))
            .collect();
        let part = EffectPart {
            width: 150,
            height: 400,
            scale: 1.0,
            origin: [0.0, 0.0],
            photo: [150.0, 400.0],
        };
        let values = [("radius".to_string(), 5.0)].into();
        Average.run(&mut pixels, part, &values).unwrap();
        for (pixel, new) in expected.pixels_mut().iter_mut().zip(&pixels) {
            *pixel = [
                to_light(new[0]),
                to_light(new[1]),
                to_light(new[2]),
                pixel[3],
            ];
        }
        assert_eq!(result.to_rgba8(), expected.to_rgba8());

        // A part shows the same as the whole photo.
        let view = View {
            origin: [20.0, 130.0],
            ..View::full([60, 90])
        };
        let shown = renderer.preview_cpu(&prepared, &edits, view).unwrap();
        let whole = result.to_rgba8();
        for (x, y, pixel) in shown.enumerate_pixels() {
            assert_eq!(pixel, whole.get_pixel(x + 20, y + 130), "{x} {y}");
        }
        // Also without filters, as for histograms.
        let rough = View {
            full_detail: true,
            ..view
        };
        let rough = renderer.preview_cpu(&prepared, &edits, rough).unwrap();
        assert_eq!(rough.get_pixel(30, 45), shown.get_pixel(30, 45));

        // Layers have an opacity and can be hidden.
        let mut layer = effect("average");
        layer.opacity = 0.0;
        let hidden = renderer.render_full(&prepared, &graph(vec![layer]));
        let unedited = renderer.render_full(&prepared, &graph(vec![])).unwrap();
        assert_eq!(hidden.unwrap().to_rgba8(), unedited.to_rgba8());

        // Previews leave out what does not work, but results do not.
        for (plugin, message) in [("broken", "it stopped"), ("missing", "not installed")] {
            let edits = graph(vec![effect(plugin)]);
            let view = View::full([150, 400]);
            let shown = renderer.preview(&prepared, &edits, view, None).unwrap();
            let Preview::Image(shown) = shown else {
                panic!("not rendered on the CPU");
            };
            assert_eq!(shown, unedited.to_rgba8(), "{plugin}");
            let error = renderer.render_full(&prepared, &edits).unwrap_err();
            assert!(error.to_string().contains(message), "{error}");
            assert!(effect_problem(plugin).unwrap().contains(message));
            assert_eq!(effect_version(plugin), None);
            let available = renderer.render_available(&prepared, &edits).unwrap();
            assert_eq!(available.to_rgba8(), unedited.to_rgba8());
        }
        let Some(crate::RenderNotice::WithoutEffect { message, .. }) = renderer.take_notice()
        else {
            panic!("no notice");
        };
        assert!(message.contains("it stopped"));
        assert_eq!(effect_problem("average"), None);
        assert_eq!(effect_version("average").unwrap(), "1");
    }
}
