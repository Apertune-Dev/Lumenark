//! Chooses between the GPU and the CPU renderer.

use std::sync::{Arc, Mutex, PoisonError};

use half::f16;
use image::RgbaImage;
use lumenark_core::{
    Adjustments, EditGraph, Geometry, ImageId, Layer, LayerType, LensCorrection, Mask, MaskImage,
    MixerColor, Repair, RepairKind, Upright,
};
use tracing::{info, warn};

use crate::adjust::Adjust;
use crate::ai_sharpen::Sharper;
use crate::color::{encode, luminance};
use crate::cpu;
use crate::display::Display;
use crate::dust;
use crate::error::ImageError;
use crate::gain_map::GainMap;
use crate::glow::{Glow, RepairedMap};
use crate::gpu::{GpuHistogram, GpuRenderer, GpuSource};
use crate::grade;
use crate::hdr;
use crate::histogram::Histogram;
use crate::lens::Warp;
use crate::linear_image::LinearImage;
use crate::look::Look;
use crate::plan::Plan;
use crate::profile::ProofTransform;
use crate::repair::{self, Area, Patch, PatchCache, Patched, changed_areas};
use crate::source::Source;
use crate::subject;
use crate::upright;
use crate::view::View;

/// Renders photos on the GPU if possible, and otherwise on the CPU.
pub struct Renderer {
    gpu: Option<GpuRenderer>,
    /// The screen that shows previews.
    display: Mutex<Arc<Display>>,
    /// Optional soft proof transform, applied on the CPU before display conversion.
    proof: Mutex<Option<Arc<ProofTransform>>>,
    /// Whether to highlight out-of-gamut colors in the proof.
    proof_gamut_warning: Mutex<bool>,
    fallback: Mutex<Fallback>,
}

/// Something that the user should know about how a photo is rendered.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderNotice {
    /// The CPU is used, which is slower. Contains the reason.
    UsesCpu(String),
    /// The photo is shown without an effect of a plugin.
    WithoutEffect { name: String, message: String },
}

/// Why the CPU is used instead of the GPU.
#[derive(Default)]
struct Fallback {
    /// Reason of the latest failure. Cleared when the GPU works again.
    reason: Option<String>,
    /// Message the user has not seen yet.
    notice: Option<RenderNotice>,
}

/// A photo that contains some patches.
struct RepairedCopy {
    patches: Vec<Arc<Patch>>,
    source: Arc<Source>,
}

/// A photo that contains some patches in a single mipmap level.
struct SmallCopy {
    patches: Vec<Arc<Patch>>,
    level: u32,
    source: Arc<Source>,
}

/// Patches are contextual, so strict reuse requires the complete ordered stack.
struct StrictPatchCache {
    repairs: Vec<Repair>,
    patches: Vec<Arc<Patch>>,
}

/// The gain map with the latest repairs.
struct ShownMap {
    repairs: Vec<Repair>,
    map: Arc<RepairedMap>,
}

/// A decoded photo, ready to render.
pub struct Photo {
    source: Arc<Source>,
    /// The parts that the latest repairs replaced.
    patches: Mutex<PatchCache>,
    /// The latest strict stack, including repair order and duplicate multiplicity.
    strict_patches: Mutex<Option<StrictPatchCache>>,
    /// A copy with patches, only made if the CPU renders repairs.
    repaired: Mutex<Option<RepairedCopy>>,
    /// The latest small copy with patches.
    small: Mutex<Option<SmallCopy>>,
    look: Option<Arc<Look>>,
    /// Brighter highlights for a high dynamic range.
    gain_map: Option<Arc<GainMap>>,
    shown_map: Mutex<Option<ShownMap>>,
    /// The same photo after a network sharpened it, for the edits that use it.
    sharper: Option<Arc<Photo>>,
    /// Missing without a GPU, or if the photo did not fit into its memory.
    pub(crate) gpu: Option<Arc<GpuSource>>,
}

impl Photo {
    /// A photo that is not on the graphics card. See [`Renderer::upload`].
    pub fn new(image: impl Into<LinearImage>, look: Option<Look>) -> Self {
        Self::with_source(Arc::new(Source::new(image)), look.map(Arc::new))
    }

    /// The same photo, but not on the graphics card. Both share their pixels.
    pub fn in_memory(&self) -> Self {
        Self {
            gain_map: self.gain_map.clone(),
            ..Self::with_source(Arc::clone(&self.source), self.look.clone())
        }
    }

    /// Everything of this photo except for its pixels, which are replaced.
    pub(crate) fn with_image(&self, image: LinearImage) -> Self {
        Self {
            gain_map: self.gain_map.clone(),
            ..Self::with_source(Arc::new(Source::new(image)), self.look.clone())
        }
    }

    /// Add brighter highlights, which only a high dynamic range shows.
    pub fn with_gain_map(mut self, gain_map: Option<GainMap>) -> Self {
        self.gain_map = gain_map.map(Arc::new);
        self
    }

    /// The same photo for edits that use its [sharp version](Self::sharpened). Without one, it is rendered as if they
    /// did not ask for it. Both share their pixels, also on the graphics card.
    pub fn with_sharper(&self, sharper: Option<Arc<Photo>>) -> Self {
        Self {
            gpu: self.gpu.clone(),
            sharper,
            ..self.in_memory()
        }
    }

    /// Give a plan what it needs of the sharp version.
    fn add_sharper(&self, plan: &mut Plan, repairs: &[Repair]) {
        if plan.needs_sharper() {
            let sharper = self.sharper.as_ref().map(|photo| Sharper {
                photo: Arc::clone(photo),
                patches: photo.patches(repairs),
            });
            plan.set_sharper(sharper);
        }
    }

    /// How many stops brighter than white the photo can get because of its gain map.
    pub fn brighter_stops(&self) -> Option<f32> {
        self.gain_map.as_ref().map(|map| map.stops())
    }

    fn with_source(source: Arc<Source>, look: Option<Arc<Look>>) -> Self {
        Self {
            source,
            patches: Mutex::default(),
            strict_patches: Mutex::default(),
            repaired: Mutex::default(),
            small: Mutex::default(),
            look,
            gain_map: None,
            shown_map: Mutex::default(),
            sharper: None,
            gpu: None,
        }
    }
}

/// A rendered preview, wherever it was made.
pub enum Preview {
    /// Colors for the screen, encoded and then multiplied by alpha.
    Texture(wgpu::Texture),
    /// Colors for the screen, with separate alpha.
    Image(RgbaImage),
    /// Like `Texture`, for a window with a high dynamic range.
    Bright {
        size: [u32; 2],
        pixels: Vec<[f16; 4]>,
    },
}

/// A histogram that is being calculated.
pub struct HistogramTask(TaskState);

enum TaskState {
    Running(GpuHistogram),
    Finished(Box<Histogram>),
}

impl Renderer {
    /// Render on the CPU only.
    pub fn cpu() -> Self {
        Self {
            gpu: None,
            display: Mutex::default(),
            proof: Mutex::new(None),
            proof_gamut_warning: Mutex::new(false),
            fallback: Mutex::default(),
        }
    }

    /// Render on the GPU, with the CPU as fallback.
    pub fn gpu(gpu: GpuRenderer) -> Self {
        Self {
            gpu: Some(gpu),
            display: Mutex::default(),
            proof: Mutex::new(None),
            proof_gamut_warning: Mutex::new(false),
            fallback: Mutex::default(),
        }
    }

    /// Render on the GPU that draws the window, unless it is only emulated.
    ///
    /// `on_device_lost` is called from any thread when the GPU stops working.
    pub fn for_window(
        adapter: &wgpu::AdapterInfo,
        device: wgpu::Device,
        queue: wgpu::Queue,
        on_device_lost: impl Fn() + Send + 'static,
    ) -> Self {
        let result = if adapter.device_type == wgpu::DeviceType::Cpu {
            Err(ImageError::Gpu("no graphics card found".to_string()))
        } else {
            GpuRenderer::with_lost_callback(device, queue, on_device_lost)
        };
        match result {
            Ok(gpu) => {
                info!(adapter = adapter.name, "Rendering on the GPU");
                Self::gpu(gpu)
            }
            Err(e) => {
                let renderer = Self::cpu();
                renderer.report_fallback(&e);
                renderer
            }
        }
    }

    /// Render previews for a different screen from now on.
    pub fn set_display(&self, display: Display) {
        *self.display.lock().unwrap_or_else(PoisonError::into_inner) = Arc::new(display);
    }

    pub fn display(&self) -> Arc<Display> {
        let display = self.display.lock().unwrap_or_else(PoisonError::into_inner);
        Arc::clone(&display)
    }

    /// Set or clear the soft proof transform. When set, previews are rendered
    /// on the CPU and passed through the proof before display conversion.
    pub fn set_proof(&self, proof: Option<ProofTransform>, gamut_warning: bool) {
        *self.proof.lock().unwrap_or_else(PoisonError::into_inner) = proof.map(Arc::new);
        *self
            .proof_gamut_warning
            .lock()
            .unwrap_or_else(PoisonError::into_inner) = gamut_warning;
    }

    /// Whether a soft proof is active.
    pub fn has_proof(&self) -> bool {
        self.proof
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    }

    /// Apply the soft proof to a rendered image, if one is set.
    fn apply_proof(&self, image: LinearImage) -> LinearImage {
        let proof = self.proof.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(proof) = proof.as_ref() else {
            return image;
        };
        let gamut_warning = *self
            .proof_gamut_warning
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        proof.apply(&image, gamut_warning)
    }

    /// Prepare a photo for rendering. Needed once per photo.
    ///
    /// `look` is applied after all edits.
    pub fn prepare(&self, image: impl Into<LinearImage>, look: Option<Look>) -> Photo {
        self.upload(Photo::new(image, look))
    }

    /// Put a photo on the graphics card, if there is one and the photo is not there yet.
    pub fn upload(&self, mut photo: Photo) -> Photo {
        if photo.gpu.is_none()
            && let Some(gpu) = &self.gpu
        {
            photo.gpu = gpu
                .upload(photo.source.image())
                .inspect_err(|e| self.report_fallback(e))
                .ok()
                .map(Arc::new);
        }
        photo
    }

    /// Whether the CPU probably has to do the work, which can take long.
    pub fn needs_cpu(&self, photo: &Photo, graph: &EditGraph) -> bool {
        self.gpu.is_none()
            || photo.gpu.is_none()
            || self.has_proof()
            || self.fallback().reason.is_some()
            || contains_effect(&graph.layers)
            || (!graph.sharpening_networks().is_empty()
                && photo
                    .sharper
                    .as_ref()
                    .is_some_and(|sharper| sharper.gpu.is_none()))
    }

    /// Render the visible part of a photo for display.
    ///
    /// The area that `shown_mask` selects is colored red.
    pub fn preview(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        view: View,
        shown_mask: Option<&Mask>,
    ) -> Result<Preview, ImageError> {
        self.preview_on(&self.display(), photo, graph, view, shown_mask)
    }

    /// Like [`preview`](Self::preview), for another screen.
    pub fn preview_on(
        &self,
        display: &Display,
        photo: &Photo,
        graph: &EditGraph,
        view: View,
        shown_mask: Option<&Mask>,
    ) -> Result<Preview, ImageError> {
        let patches = photo.patches(&graph.repairs);
        self.without_failing_effects(photo, graph, |plan| {
            let mut plan = plan.clone();
            self.brighten_for(display, photo, &graph.repairs, &mut plan);
            if let Some(mask) = shown_mask {
                plan.show_mask(mask);
            }
            self.render_preview(photo, &patches, &plan, view, display)
        })
    }

    /// Like [`preview_on`](Self::preview_on), but in linear light and without the soft proof, for another step that comes
    /// before the screen. [`preview_finished`](Self::preview_finished) does the rest.
    pub fn render_for_preview(
        &self,
        display: &Display,
        photo: &Photo,
        graph: &EditGraph,
        view: View,
        shown_mask: Option<&Mask>,
    ) -> Result<LinearImage, ImageError> {
        let patches = photo.patches(&graph.repairs);
        self.without_failing_effects(photo, graph, |plan| {
            let mut plan = plan.clone();
            self.brighten_for(display, photo, &graph.repairs, &mut plan);
            if let Some(mask) = shown_mask {
                plan.show_mask(mask);
            }
            self.on_repaired(photo, &plan, &patches, |gpu, source| {
                gpu.render_to_image(source, &plan, view)
            })
            .unwrap_or_else(|| cpu::render_plan(&photo.repaired(&patches), &plan, view))
        })
    }

    /// Show a part of a picture that has all edits already.
    pub fn preview_finished(
        &self,
        display: &Display,
        image: LinearImage,
        view: View,
    ) -> Result<Preview, ImageError> {
        let photo = self.prepare(image, None);
        let graph = EditGraph::new(ImageId::new());
        self.preview_on(display, &photo, &graph, view, None)
    }

    fn render_preview(
        &self,
        photo: &Photo,
        patches: &[Arc<Patch>],
        plan: &Plan,
        view: View,
        display: &Display,
    ) -> Result<Preview, ImageError> {
        // Soft proofing runs on the CPU; skip the GPU when it is active.
        if self.has_proof() {
            let image = cpu::render_plan(&photo.repaired(patches), plan, view)?;
            let image = self.apply_proof(image);
            return Ok(Preview::Image(display.convert(&image)));
        }
        self.on_repaired(photo, plan, patches, |gpu, source| {
            gpu.render_for_display(source, plan, view, display)
                .map(Preview::Texture)
        })
        .unwrap_or_else(|| {
            let image = cpu::render_plan(&photo.repaired(patches), plan, view)?;
            Ok(match display.headroom() {
                Some(headroom) => Preview::Bright {
                    size: image.dimensions().into(),
                    pixels: hdr::for_screen(&image, headroom),
                },
                None => Preview::Image(display.convert(&image)),
            })
        })
    }

    /// Render a preview on the CPU, regardless of GPU availability.
    ///
    /// Used for small thumbnails where the GPU round-trip overhead exceeds
    /// the benefit. Returns display-ready pixels.
    pub fn preview_cpu(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        view: View,
    ) -> Result<RgbaImage, ImageError> {
        let image = self.without_failing_effects(photo, graph, |plan| {
            let source = photo.repaired_for(&graph.repairs, plan, view);
            cpu::render_plan(&source, plan, view)
        })?;
        let image = self.apply_proof(image);
        let display = self.display();
        Ok(display.convert(&image))
    }

    /// Render a bounded view in linear light for encoding, before display conversion.
    ///
    /// The complete stored graph is planned strictly: unsupported edits and repairs
    /// without renderable patches are errors, not silently omitted. GPU readback is
    /// used when available, with CPU fallback for CPU-only plans and GPU failures.
    /// Alpha remains separate and unmultiplied.
    pub fn render_view(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        view: View,
    ) -> Result<LinearImage, ImageError> {
        if view.output.contains(&0) {
            return Err(ImageError::InvalidDimensions {
                width: view.output[0],
                height: view.output[1],
            });
        }
        let plan = photo.plan(graph)?;
        let patches = photo.strict_patches(&graph.repairs)?;
        if self.has_proof() {
            let source = photo.repaired_for_patches(&patches, &plan, view);
            let image = cpu::render_plan(&source, &plan, view)?;
            return Ok(self.apply_proof(image));
        }
        self.on_repaired(photo, &plan, &patches, |gpu, source| {
            gpu.render_to_image(source, &plan, view)
        })
        .unwrap_or_else(|| {
            let source = photo.repaired_for_patches(&patches, &plan, view);
            cpu::render_plan(&source, &plan, view)
        })
    }

    /// Render everything the crop contains at full resolution.
    pub fn render_full(&self, photo: &Photo, graph: &EditGraph) -> Result<LinearImage, ImageError> {
        self.render_full_plan(photo, graph, &photo.plan(graph)?)
    }

    /// Like [`render_full`](Self::render_full), but highlights can be brighter than white, for
    /// files with a high dynamic range.
    pub fn render_full_bright(
        &self,
        photo: &Photo,
        graph: &EditGraph,
    ) -> Result<LinearImage, ImageError> {
        let mut plan = photo.plan(graph)?;
        self.brighten(photo, &graph.repairs, &mut plan, hdr::FILE_HEADROOM);
        self.render_full_plan(photo, graph, &plan)
    }

    /// Change a plan so that it uses the high dynamic range of a screen, if it has one. Returns
    /// how many times brighter than white light can be then.
    fn brighten_for(
        &self,
        display: &Display,
        photo: &Photo,
        repairs: &[Repair],
        plan: &mut Plan,
    ) -> Option<f32> {
        // A print is never brighter than its paper.
        let headroom = display.headroom().filter(|_| !self.has_proof())?;
        self.brighten(photo, repairs, plan, headroom);
        Some(headroom)
    }

    /// Change a plan so that highlights become up to `headroom` times as bright as white.
    fn brighten(&self, photo: &Photo, repairs: &[Repair], plan: &mut Plan, headroom: f32) {
        plan.brighten();
        let Some(gain_map) = &photo.gain_map else {
            return;
        };
        let weight = gain_map.weight(headroom);
        if weight > 0.0 {
            plan.glow = Some(Glow {
                map: self.repaired_map(photo, gain_map, repairs),
                weight,
                is_gray: plan.replaces_colors(),
            });
        }
    }

    /// The gain map after the same repairs as in the photo.
    fn repaired_map(
        &self,
        photo: &Photo,
        gain_map: &GainMap,
        repairs: &[Repair],
    ) -> Arc<RepairedMap> {
        let mut shown = photo
            .shown_map
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(shown) = shown.as_ref().filter(|shown| shown.repairs == repairs) {
            return Arc::clone(&shown.map);
        }
        let factors = &gain_map.factors;
        let patches = PatchCache::default().patches(factors, repairs);
        let image = Patched::new(factors, &patches, &Area::whole(factors.dimensions()))
            .copy(&Area::whole(factors.dimensions()));
        // Without the photo on the graphics card, the CPU does the rest as well.
        let gpu = self.gpu.as_ref().filter(|_| photo.gpu.is_some());
        let map = Arc::new(RepairedMap {
            gpu: gpu.and_then(|gpu| {
                gpu.upload(&image)
                    .inspect_err(|e| self.report_fallback(e))
                    .ok()
            }),
            source: Source::new(image),
        });
        *shown = Some(ShownMap {
            repairs: repairs.to_vec(),
            map: Arc::clone(&map),
        });
        map
    }

    fn render_full_plan(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        plan: &Plan,
    ) -> Result<LinearImage, ImageError> {
        let patches = photo.patches(&graph.repairs);

        // Copying to and from the GPU takes longer than one multiplication.
        if plan.uniform_gain().is_some() && patches.is_empty() {
            return cpu::render_full(&photo.source, plan);
        }
        self.on_repaired(photo, plan, &patches, |gpu, source| {
            gpu.render_full(source, plan)
        })
        .unwrap_or_else(|| cpu::render_full(&photo.repaired(&patches), plan))
    }

    /// Like [`render_full`](Self::render_full), but without the effects that are not available.
    pub fn render_available(
        &self,
        photo: &Photo,
        graph: &EditGraph,
    ) -> Result<LinearImage, ImageError> {
        self.without_failing_effects(photo, graph, |plan| {
            self.render_full_plan(photo, graph, plan)
        })
    }

    /// Start calculating the histogram of the whole photo with its edits. It contains light above
    /// white if the screen can show it.
    ///
    /// Without a GPU, the result is ready when this returns.
    pub fn start_histogram(
        &self,
        photo: &Photo,
        graph: &EditGraph,
    ) -> Result<HistogramTask, ImageError> {
        let patches = photo.patches(&graph.repairs);
        self.without_failing_effects(photo, graph, |plan| {
            let mut plan = plan.clone();
            let headroom = self.brighten_for(&self.display(), photo, &graph.repairs, &mut plan);
            self.on_repaired(photo, &plan, &patches, |gpu, source| {
                gpu.start_histogram(source, &plan, headroom)
                    .map(TaskState::Running)
            })
            .unwrap_or_else(|| {
                cpu_histogram(photo, graph, &plan, headroom).map(TaskState::Finished)
            })
            .map(HistogramTask)
        })
    }

    /// The finished histogram, or the task again if it is not ready.
    ///
    /// If the GPU failed, the CPU calculates it from the given photo and edits.
    pub fn finish_histogram(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        task: HistogramTask,
    ) -> Result<Result<Histogram, HistogramTask>, ImageError> {
        let task = match task.0 {
            TaskState::Finished(histogram) => return Ok(Ok(*histogram)),
            TaskState::Running(task) => task,
        };
        self.on_gpu(photo, |gpu, _| {
            let result = gpu.finish_histogram(task)?;
            Ok(result.map_err(|task| HistogramTask(TaskState::Running(task))))
        })
        .unwrap_or_else(|| {
            self.without_failing_effects(photo, graph, |plan| {
                let mut plan = plan.clone();
                let headroom = self.brighten_for(&self.display(), photo, &graph.repairs, &mut plan);
                cpu_histogram(photo, graph, &plan, headroom).map(|histogram| Ok(*histogram))
            })
        })
    }

    /// Render with all effects that work. One that fails is not used again, and the user gets a
    /// message about it.
    fn without_failing_effects<T>(
        &self,
        photo: &Photo,
        graph: &EditGraph,
        render: impl Fn(&Plan) -> Result<T, ImageError>,
    ) -> Result<T, ImageError> {
        loop {
            let mut plan = Plan::for_preview(graph, photo.look.as_ref())?;
            photo.add_sharper(&mut plan, &graph.repairs);
            Warp::validate(&plan.lens, photo.size())?;
            match render(&plan) {
                Err(e @ ImageError::Effect { .. }) if plan.has_effects() => {
                    warn!(error = %e, "Rendering without an effect");
                    if let ImageError::Effect { name, message } = e {
                        self.fallback().notice =
                            Some(RenderNotice::WithoutEffect { name, message });
                    }
                }
                result => return result,
            }
        }
    }

    /// A problem that did not prevent rendering, once per problem.
    pub fn take_notice(&self) -> Option<RenderNotice> {
        self.fallback().notice.take()
    }

    /// Whether the GPU stopped working. Its window cannot be drawn any more.
    pub fn is_device_lost(&self) -> bool {
        self.gpu.as_ref().is_some_and(GpuRenderer::is_device_lost)
    }

    /// Use shaders that changed on disk. Returns whether there were any.
    #[cfg(debug_assertions)]
    pub fn reload_changed_shaders(&self) -> bool {
        self.gpu
            .as_ref()
            .is_some_and(GpuRenderer::reload_changed_shaders)
    }

    /// Run `render` on the GPU. `None` if the CPU must do the work instead.
    fn on_gpu<T>(
        &self,
        photo: &Photo,
        render: impl FnOnce(&GpuRenderer, &GpuSource) -> Result<T, ImageError>,
    ) -> Option<Result<T, ImageError>> {
        match render(self.gpu.as_ref()?, photo.gpu.as_ref()?) {
            Err(e @ ImageError::Gpu(_)) => {
                self.report_fallback(&e);
                None
            }
            result => {
                self.fallback().reason = None;
                Some(result)
            }
        }
    }

    /// Like [`on_gpu`](Self::on_gpu), with the patches in the photo. Also `None` for a plan that
    /// only the CPU can run.
    fn on_repaired<T>(
        &self,
        photo: &Photo,
        plan: &Plan,
        patches: &[Arc<Patch>],
        render: impl FnOnce(&GpuRenderer, &GpuSource) -> Result<T, ImageError>,
    ) -> Option<Result<T, ImageError>> {
        let has_map = |glow: &Glow| glow.map.gpu.is_some();
        if plan.has_effects() || !plan.glow.as_ref().is_none_or(has_map) {
            return None;
        }
        let sharper = match &plan.sharper {
            Some(sharper) => Some((sharper, sharper.photo.gpu.as_ref()?)),
            None => None,
        };
        self.on_gpu(photo, |gpu, source| {
            // Another thread can render the same photo with other repairs.
            let _shown = gpu.show_patches(source, photo.source.image(), patches)?;
            let _shown_sharper = match sharper {
                Some((Sharper { photo, patches }, source)) => {
                    Some(gpu.show_patches(source, photo.source.image(), patches)?)
                }
                None => None,
            };
            render(gpu, source)
        })
    }

    /// Log a GPU problem and keep it for the user, unless it is the same as before.
    fn report_fallback(&self, error: &ImageError) {
        let reason = error.to_string();
        let mut fallback = self.fallback();
        if fallback.reason.as_ref() != Some(&reason) {
            warn!(error = reason, "Rendering on the CPU");
            // The full reason can be many lines long and is in the log.
            let summary = reason.lines().next().unwrap_or_default();
            fallback.notice = Some(RenderNotice::UsesCpu(summary.to_string()));
            fallback.reason = Some(reason);
        }
    }

    fn fallback(&self) -> std::sync::MutexGuard<'_, Fallback> {
        self.fallback.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn contains_effect(layers: &[Layer]) -> bool {
    layers.iter().any(|layer| {
        matches!(layer.layer_type, LayerType::Effect(_)) || contains_effect(layer.children())
    })
}

fn cpu_histogram(
    photo: &Photo,
    graph: &EditGraph,
    plan: &Plan,
    headroom: Option<f32>,
) -> Result<Box<Histogram>, ImageError> {
    // Use reduced sampling for CPU fallback — halves computation time
    // compared to the GPU sample rate while staying visually accurate.
    let view = crate::histogram::cpu_sample_view(plan.geometry.output_size(photo.size()));
    let source = photo.repaired(&photo.patches(&graph.repairs));
    let image = cpu::render_plan(&source, plan, view)?;
    Ok(Box::new(match headroom {
        Some(headroom) => Histogram::of_bright(&image, headroom),
        None => Histogram::of(&image.to_rgba8()),
    }))
}

impl Photo {
    fn plan(&self, graph: &EditGraph) -> Result<Plan, ImageError> {
        let mut plan = Plan::new(graph, self.look.as_ref())?;
        self.add_sharper(&mut plan, &graph.repairs);
        Warp::validate(&plan.lens, self.size())?;
        Ok(plan)
    }

    fn patches(&self, repairs: &[Repair]) -> Vec<Arc<Patch>> {
        let mut cache = self.patches.lock().unwrap_or_else(PoisonError::into_inner);
        cache.patches(self.source.image(), repairs)
    }

    fn strict_patches(&self, repairs: &[Repair]) -> Result<Vec<Arc<Patch>>, ImageError> {
        let mut cached = self
            .strict_patches
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        if let Some(cache) = cached.as_ref()
            && cache.repairs.as_slice() == repairs
        {
            return Ok(cache.patches.clone());
        }
        // A fresh computation is required when any position or multiplicity changes:
        // every patch depends on the complete preceding stack, not just equal values.
        let patches = PatchCache::strict_patches(self.source.image(), repairs)?;
        *cached = Some(StrictPatchCache {
            repairs: repairs.to_vec(),
            patches: patches.clone(),
        });
        Ok(patches)
    }

    /// The photo with patches, for the CPU.
    fn repaired(&self, patches: &[Arc<Patch>]) -> Arc<Source> {
        if patches.is_empty() {
            return Arc::clone(&self.source);
        }
        let mut repaired = self.repaired.lock().unwrap_or_else(PoisonError::into_inner);
        let RepairedCopy {
            patches: shown,
            mut source,
        } = repaired.take().unwrap_or_else(|| RepairedCopy {
            patches: Vec::new(),
            source: Arc::new(self.source.duplicate()),
        });
        let areas = changed_areas(&shown, patches);
        let original = self.source.image();
        if let Some(source) = Arc::get_mut(&mut source) {
            source.repair(original, patches, &areas);
        } else if !areas.is_empty() {
            // Another thread still renders it.
            let mut copy = self.source.duplicate();
            copy.repair(original, patches, &changed_areas(&[], patches));
            source = Arc::new(copy);
        }
        *repaired = Some(RepairedCopy {
            patches: patches.to_vec(),
            source: Arc::clone(&source),
        });
        source
    }

    /// The photo with repairs, for a single view. Needs little memory if the view is small.
    fn repaired_for(&self, repairs: &[Repair], plan: &Plan, view: View) -> Arc<Source> {
        let patches = self.patches(repairs);
        self.repaired_for_patches(&patches, plan, view)
    }

    /// Apply an already validated patch stack without looking repairs up again.
    pub(crate) fn repaired_for_patches(
        &self,
        patches: &[Arc<Patch>],
        plan: &Plan,
        view: View,
    ) -> Arc<Source> {
        if patches.is_empty() {
            return Arc::clone(&self.source);
        }
        let rendered = view.before_filters(plan).map_or(view, |(inner, ..)| inner);
        let level = self.source.level_number(rendered);
        if level == 0 {
            return self.repaired(patches);
        }
        let mut small = self.small.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(small) = &*small
            && small.level == level
            && small.patches.len() == patches.len()
            && changed_areas(&small.patches, patches).is_empty()
        {
            return Arc::clone(&small.source);
        }
        let source = Arc::new(self.source.with_repaired_level(level, patches));
        *small = Some(SmallCopy {
            patches: patches.to_vec(),
            level,
            source: Arc::clone(&source),
        });
        source
    }

    /// Find a source for each of these repairs, which come after `repairs`. Those that have no
    /// room are left out. This is slow if there are many.
    pub fn find_sources(&self, new: &[Repair], repairs: &[Repair]) -> Vec<Repair> {
        let photo = self.source.image();
        // Not the shared cache, because the app keeps rendering without the new ones.
        let mut cache = PatchCache::default();
        let mut all = repairs.to_vec();
        for repair in new {
            if !repair.kind.has_source() {
                all.push(repair.clone());
                continue;
            }
            let patches = cache.patches(photo, &all);
            if let Some(offset) = repair::find_offset(photo, &patches, repair, None) {
                all.push(Repair {
                    offset,
                    ..repair.clone()
                });
            }
        }
        all.split_off(repairs.len())
    }

    /// Find dust that `repairs` do not cover yet, and repair it. A higher `sensitivity`, from 0
    /// to 1, finds more. This is slow.
    pub fn find_dust(
        &self,
        repairs: &[Repair],
        sensitivity: f32,
    ) -> Result<Vec<Repair>, ImageError> {
        /// Dust fades out, so the area has to be a bit larger than what is found.
        const MARGIN: f32 = 1.15;

        let [width, height] = self.size();
        let scale = (dust::SIDE as f32 / width.max(height) as f32).min(1.0);
        let mut view = View::full([width, height]);
        view.output = view.size.map(|side| (side * scale).round().max(1.0) as u32);
        let spots = dust::find(
            &self.unedited(&Default::default(), repairs, view)?,
            sensitivity,
        );
        let range = Repair::RADIUS_RANGE;
        let new = spots.into_iter().map(|spot| Repair {
            kind: RepairKind::Heal,
            points: vec![spot.center],
            radius: (spot.radius * MARGIN).clamp(*range.start(), *range.end()),
            softness: Repair::DEFAULT_SOFTNESS,
            offset: [0.0, 0.0],
        });
        Ok(self.find_sources(&new.collect::<Vec<_>>(), repairs))
    }

    /// Change angle and perspective of the crop so that lines in the photo become vertical or
    /// horizontal. `None` if there are not enough clear lines. This is slow.
    pub fn find_upright(
        &self,
        graph: &EditGraph,
        upright: Upright,
    ) -> Result<Option<Geometry>, ImageError> {
        let size = self.size();
        let longest = size[0].max(size[1]) as f32;
        let scale = (upright::SIDE as f32 / longest).min(1.0);
        let mut view = View::full(size);
        view.output = view.size.map(|side| (side * scale).round().max(1.0) as u32);
        let image = self.unedited(&graph.lens, &graph.repairs, view)?;
        Ok(upright::find(&image, &graph.geometry, upright, size))
    }

    /// Render the photo with nothing but the lens correction and repairs.
    fn unedited(
        &self,
        lens: &LensCorrection,
        repairs: &[Repair],
        view: View,
    ) -> Result<LinearImage, ImageError> {
        let plan = Plan {
            lens: lens.clone(),
            geometry: Default::default(),
            steps: Vec::new(),
            glow: None,
            sharper: None,
        };
        cpu::render_pixels(&self.repaired_for(repairs, &plan, view), &plan, view)
    }

    /// Find a part of the photo to replace the area of a repair with, and return its offset.
    /// `None` if there is no room.
    ///
    /// It uses the result of the first `earlier` of all `repairs`. `avoid` is an offset that
    /// does not fit.
    pub fn find_repair_offset(
        &self,
        repair: &Repair,
        repairs: &[Repair],
        earlier: usize,
        avoid: Option<[f32; 2]>,
    ) -> Option<[f32; 2]> {
        if !repair.kind.has_source() {
            return Some([0.0, 0.0]);
        }
        let photo = self.source.image();
        let patches = {
            let mut cache = self.patches.lock().unwrap_or_else(PoisonError::into_inner);
            cache.first_patches(photo, repairs, earlier)
        };
        repair::find_offset(photo, &patches, repair, avoid)
    }

    /// Find what stands out in an area, given as its top left and bottom right corner in
    /// fractions of the photo with a corrected lens and repairs. This is slow.
    pub fn find_subject(
        &self,
        area: [[f32; 2]; 2],
        lens: &LensCorrection,
        repairs: &[Repair],
    ) -> Result<Option<MaskImage>, ImageError> {
        let image = self.source.image();
        if !lens.is_warping() && repairs.is_empty() {
            return Ok(subject::find(image, area));
        }
        let image = self.corrected(lens, repairs, subject::MASK_SIDE)?;
        Ok(subject::find(&image, area))
    }

    /// The photo with a corrected lens and repairs, but without other edits. Its longer side
    /// has at most `longest` pixels.
    pub fn corrected(
        &self,
        lens: &LensCorrection,
        repairs: &[Repair],
        longest: u32,
    ) -> Result<LinearImage, ImageError> {
        let size = self.size();
        let scale = (longest as f32 / size[0].max(size[1]) as f32).min(1.0);
        let mut view = View::full(size);
        view.output = view.size.map(|side| (side * scale).round().max(1.0) as u32);
        if !lens.is_warping() && repairs.is_empty() {
            let [width, height] = view.output;
            return Ok(self.source.image().reduced_to(width, height));
        }
        self.unedited(lens, repairs, view)
    }

    /// Where a position in the photo with a corrected lens is in the original one. Both
    /// are fractions of its size.
    pub fn original_position(
        &self,
        position: [f32; 2],
        lens: &LensCorrection,
    ) -> Result<[f32; 2], ImageError> {
        let size = self.size();
        let pixel = [0, 1].map(|axis| position[axis] * size[axis] as f32);
        let Some(warp) = Warp::new(lens, size)? else {
            return Ok(position);
        };
        let ([_, green, _], _) = warp.source(pixel)?;
        Ok([0, 1].map(|axis| green[axis] / size[axis] as f32))
    }

    /// All pixels, without edits.
    pub(crate) fn image(&self) -> &LinearImage {
        self.source.image()
    }

    /// The reverse of [`original_position`](Self::original_position).
    pub fn corrected_position(
        &self,
        position: [f32; 2],
        lens: &LensCorrection,
    ) -> Result<[f32; 2], ImageError> {
        /// Lenses change positions little, so each step removes most of the error.
        const STEPS: usize = 12;

        if !lens.is_warping() {
            return Ok(position);
        }
        let mut corrected = position;
        for _ in 0..STEPS {
            let found = self.original_position(corrected, lens)?;
            corrected = [0, 1].map(|axis| corrected[axis] + position[axis] - found[axis]);
        }
        Ok(corrected)
    }

    /// The curve of a RAW photo. `None` for others, whose colors are for a display already.
    pub fn look(&self) -> Option<&Look> {
        self.look.as_deref()
    }

    pub(crate) fn shared_look(&self) -> Option<&Arc<Look>> {
        self.look.as_ref()
    }

    /// Width and height of the whole photo in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.source.image().dimensions().into()
    }

    /// The range of colors that the mixer in `adjustments` changes at a position given as
    /// fractions of the size. `before` is applied first. `None` if the photo is grey there.
    pub fn mixer_color_at(
        &self,
        position: [f32; 2],
        graph: &EditGraph,
        before: Option<&Adjustments>,
        adjustments: &Adjustments,
    ) -> Result<Option<MixerColor>, ImageError> {
        let mut color = self.average_color(position, graph)?;
        if let Some(before) = before {
            color = Adjust::new(before).apply(color);
        }
        let adjustments = Adjustments {
            mixer: Default::default(),
            color: Default::default(),
            grading: Default::default(),
            ..adjustments.clone()
        };
        color = Adjust::new(&adjustments).apply(color);
        Ok(grade::mixer_color(color))
    }

    /// The sRGB-encoded color of the photo without adjustments at a position given as fractions
    /// of its size, for color range masks.
    pub fn range_color_at(
        &self,
        position: [f32; 2],
        graph: &EditGraph,
    ) -> Result<[f32; 3], ImageError> {
        let color = self.average_color(position, graph)?;
        Ok(color.map(|light| crate::color::encode(light.clamp(0.0, 1.0))))
    }

    /// The color of the photo with repairs, but without other edits, around a position in the
    /// photo with a corrected lens. In linear light.
    pub(crate) fn average_color(
        &self,
        position: [f32; 2],
        graph: &EditGraph,
    ) -> Result<[f32; 3], ImageError> {
        /// Averages the noise of single pixels.
        const RADIUS: u32 = 2;

        let [x, y] = self.original_position(position, &graph.lens)?;

        let image = self.source.image();
        let range = |position: f32, side: u32| {
            let center = ((position * side as f32) as u32).min(side - 1);
            center.saturating_sub(RADIUS)..(center + RADIUS + 1).min(side)
        };
        let (columns, rows) = (range(x, image.width()), range(y, image.height()));
        let area = Area {
            start: [columns.start, rows.start],
            end: [columns.end, rows.end],
        };
        let patches = self.patches(&graph.repairs);
        let image = Patched::new(image, &patches, &area).copy(&area);
        let mut sum = [0.0; 3];
        for pixel in image.pixels() {
            for (sum, value) in sum.iter_mut().zip(pixel) {
                *sum += value.to_f32();
            }
        }
        Ok(sum.map(|sum| sum / image.pixels().len() as f32))
    }

    /// Brightness of the photo with repairs and a corrected lens, but without other edits, at a
    /// position given as fractions of its size. Matches the values of luminance range masks.
    pub fn luminance_at(&self, position: [f32; 2], graph: &EditGraph) -> Result<f32, ImageError> {
        let size = self.size();
        let pixel = [0, 1].map(|axis| position[axis] * size[axis] as f32);
        let ([_, [x, y], _], gain) = match Warp::new(&graph.lens, size)? {
            Some(warp) => warp.source(pixel)?,
            None => ([pixel; 3], 1.0),
        };
        let image = self.source.image();
        let start = [
            (x as u32).min(image.width() - 1),
            (y as u32).min(image.height() - 1),
        ];
        let area = Area {
            start,
            end: start.map(|side| side + 1),
        };
        let patches = self.patches(&graph.repairs);
        let pixel = Patched::new(image, &patches, &area).copy(&area);
        let [red, green, blue, _] = pixel.get(0, 0);
        let light = [red, green, blue].map(|value| (value * gain).clamp(0.0, 1.0));
        Ok(encode(luminance(light)))
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgba, RgbaImage};
    use lumenark_core::{ImageId, LensProfile};

    use super::*;

    fn clone_repair(offset: [f32; 2]) -> Repair {
        Repair {
            kind: RepairKind::Clone,
            points: vec![[0.25, 0.5]],
            radius: 0.08,
            softness: 0.0,
            offset,
        }
    }

    fn render_repairs(renderer: &Renderer, photo: &Photo, repairs: &[Repair]) -> RgbaImage {
        let mut graph = EditGraph::new(ImageId::new());
        graph.repairs = repairs.to_vec();
        renderer
            .render_view(photo, &graph, View::full([8, 1]))
            .unwrap()
            .to_rgba8()
    }

    #[test]
    fn render_view_bounds_output_and_preserves_straight_alpha() {
        let renderer = Renderer::cpu();
        let image = RgbaImage::from_pixel(4, 2, Rgba([200, 100, 50, 128]));
        let photo = renderer.prepare(image, None);
        let graph = EditGraph::new(ImageId::new());
        let view = View {
            output: [2, 1],
            ..View::full([4, 2])
        };

        let rendered = renderer.render_view(&photo, &graph, view).unwrap();
        assert_eq!(rendered.dimensions(), (2, 1));
        let pixel = rendered.to_rgba8().get_pixel(0, 0).0;
        assert_eq!(pixel[3], 128);
        for (actual, expected) in pixel.into_iter().zip([200, 100, 50, 128]) {
            assert!(actual.abs_diff(expected) <= 1, "{pixel:?}");
        }
    }

    #[test]
    fn invalid_lens_correction_is_not_silently_rendered_as_neutral() {
        let renderer = Renderer::cpu();
        let photo = renderer.prepare(RgbaImage::from_pixel(4, 2, Rgba([200, 100, 50, 255])), None);
        let mut graph = EditGraph::new(ImageId::new());
        graph.lens.vignetting_amount = 200.0;
        let view = View::full([4, 2]);

        for vignetting in [
            [0.0, 2e38, 2e38],
            [3.4e38, 1e38, -3.4e38], // Overflows only at an interior radius.
        ] {
            graph.lens.profile = Some(LensProfile {
                lens: "Damaged saved profile".into(),
                is_embedded: false,
                focal_length: 25.0,
                aperture: Some(2.8),
                distortion: None,
                fringes: None,
                vignetting: Some(vignetting),
            });
            assert!(matches!(
                renderer.render_view(&photo, &graph, view),
                Err(ImageError::LensCorrection)
            ));
            assert!(matches!(
                renderer.render_full(&photo, &graph),
                Err(ImageError::LensCorrection)
            ));
            assert!(matches!(
                renderer.preview(&photo, &graph, view, None),
                Err(ImageError::LensCorrection)
            ));
            assert!(matches!(
                photo.find_upright(&graph, Upright::for_guides(&[])),
                Err(ImageError::LensCorrection)
            ));
            assert!(matches!(
                photo.find_subject([[0.0, 0.0], [1.0, 1.0]], &graph.lens, &[]),
                Err(ImageError::LensCorrection)
            ));
            assert!(matches!(
                photo.original_position([0.5, 0.5], &graph.lens),
                Err(ImageError::LensCorrection)
            ));
            assert!(matches!(
                photo.corrected_position([0.5, 0.5], &graph.lens),
                Err(ImageError::LensCorrection)
            ));
            assert!(matches!(
                photo.luminance_at([0.5, 0.5], &graph),
                Err(ImageError::LensCorrection)
            ));
        }
    }

    #[test]
    fn outside_view_cannot_produce_non_finite_f16_output() {
        let renderer = Renderer::cpu();
        let photo = renderer.prepare(RgbaImage::from_pixel(1, 1, Rgba([255; 4])), None);
        let mut graph = EditGraph::new(ImageId::new());
        graph.lens.profile = Some(LensProfile {
            lens: "Outside-domain gain".into(),
            is_embedded: false,
            focal_length: 25.0,
            aperture: Some(2.8),
            distortion: None,
            fringes: None,
            vignetting: Some([1.0, 0.0, 0.0]),
        });
        graph.lens.vignetting_amount = 200.0;
        graph.lens.manual.corners = 100.0;
        let view = View {
            origin: [2.5, 0.0],
            size: [1.0, 1.0],
            output: [1, 1],
            full_detail: false,
        };

        assert!(matches!(
            renderer.render_view(&photo, &graph, view),
            Err(ImageError::LensCorrection)
        ));
    }

    #[test]
    fn render_view_rejects_only_unrenderable_repairs() {
        let renderer = Renderer::cpu();
        let image = RgbaImage::from_pixel(200, 100, Rgba([200, 100, 50, 255]));
        let photo = renderer.prepare(image, None);
        let mut graph = EditGraph::new(ImageId::new());
        graph.repairs.push(Repair {
            kind: RepairKind::Heal,
            points: vec![[0.3, 0.5]],
            radius: 0.05,
            softness: 0.2,
            offset: [0.1, 0.0],
        });
        let view = View {
            output: [20, 10],
            ..View::full([200, 100])
        };
        assert!(renderer.render_view(&photo, &graph, view).is_ok());

        graph.repairs.push(Repair {
            kind: RepairKind::Heal,
            points: vec![[-0.5, 3.0]],
            radius: 0.02,
            softness: 0.2,
            offset: [0.0, 0.0],
        });
        assert!(matches!(
            renderer.render_view(&photo, &graph, view),
            Err(ImageError::UnrenderableRepair { index: 1 })
        ));
        assert!(renderer.preview(&photo, &graph, view, None).is_ok());
    }

    #[test]
    fn strict_patch_cache_recomputes_reordered_context() {
        let renderer = Renderer::cpu();
        let image = RgbaImage::from_fn(8, 1, |x, _| Rgba([(x as u8 + 1) * 10, 0, 0, 255]));
        let photo = renderer.prepare(image.clone(), None);
        let fresh = renderer.prepare(image, None);
        let a = clone_repair([0.125, 0.0]);
        let b = clone_repair([-0.125, 0.0]);
        let warm = render_repairs(&renderer, &photo, &[a.clone(), b.clone()]);
        assert!(photo.strict_patches(&[]).unwrap().is_empty());

        let expected = render_repairs(&renderer, &fresh, &[b.clone(), a.clone()]);
        let actual = render_repairs(&renderer, &photo, &[b, a]);
        assert_eq!(actual, expected);
        assert_ne!(actual, warm, "the reorder must exercise different pixels");
    }

    #[test]
    fn strict_patch_cache_recomputes_after_duplicate_removal() {
        let renderer = Renderer::cpu();
        let image = RgbaImage::from_fn(8, 1, |x, _| Rgba([(x as u8 + 1) * 10, 0, 0, 255]));
        let photo = renderer.prepare(image.clone(), None);
        let fresh = renderer.prepare(image, None);
        let a = clone_repair([0.125, 0.0]);
        let b = clone_repair([-0.125, 0.0]);
        let warm = render_repairs(&renderer, &photo, &[a.clone(), a.clone(), b.clone()]);
        assert!(photo.strict_patches(&[]).unwrap().is_empty());

        let expected = render_repairs(&renderer, &fresh, &[a.clone(), b.clone()]);
        let actual = render_repairs(&renderer, &photo, &[a, b]);
        assert_eq!(actual, expected);
        assert_ne!(actual, warm, "the removal must exercise different pixels");
    }

    #[test]
    fn strict_patch_cache_reuses_duplicate_occurrences() {
        let renderer = Renderer::cpu();
        let image = RgbaImage::from_fn(8, 1, |x, _| Rgba([(x as u8 + 1) * 10, 0, 0, 255]));
        let photo = renderer.prepare(image, None);
        let repair = Repair {
            kind: RepairKind::Clone,
            points: vec![[0.25, 0.5]],
            radius: 0.08,
            softness: 0.0,
            offset: [0.125, 0.0],
        };
        let repairs = vec![repair.clone(), repair];

        let first = photo.strict_patches(&repairs).unwrap();
        let second = photo.strict_patches(&repairs).unwrap();
        assert!(!first.is_empty());
        assert_eq!(first.len(), second.len());
        for (first, second) in first.iter().zip(&second) {
            assert!(Arc::ptr_eq(first, second));
        }
    }

    #[test]
    fn render_view_applies_duplicate_repairs_in_order() {
        let renderer = Renderer::cpu();
        let image = RgbaImage::from_fn(8, 1, |x, _| Rgba([(x as u8 + 1) * 10, 0, 0, 255]));
        let photo = renderer.prepare(image, None);
        let repair = Repair {
            kind: RepairKind::Clone,
            points: vec![[0.25, 0.5]],
            radius: 0.08,
            softness: 0.0,
            offset: [0.125, 0.0],
        };
        let mut graph = EditGraph::new(ImageId::new());
        graph.repairs = vec![repair.clone(), repair];
        let view = View::full([8, 1]);

        // Warm the interactive cache before strict rendering. Strict work must
        // preserve occurrence order even when equal cache keys are present.
        assert!(renderer.preview(&photo, &graph, view, None).is_ok());
        let first = renderer
            .render_view(&photo, &graph, view)
            .unwrap()
            .to_rgba8();
        let second = renderer
            .render_view(&photo, &graph, view)
            .unwrap()
            .to_rgba8();
        assert_eq!(first, second);
        for (actual, expected) in first
            .pixels()
            .map(|pixel| pixel[0])
            .zip([10, 40, 40, 40, 50, 60, 70, 80])
        {
            assert!(actual.abs_diff(expected) <= 2, "{first:?}");
        }
    }

    #[test]
    fn render_view_rejects_zero_sized_output() {
        let renderer = Renderer::cpu();
        let image = RgbaImage::from_pixel(4, 2, Rgba([200, 100, 50, 128]));
        let photo = renderer.prepare(image, None);
        let graph = EditGraph::new(ImageId::new());
        let view = View {
            output: [0, 1],
            ..View::full([4, 2])
        };
        assert!(matches!(
            renderer.render_view(&photo, &graph, view),
            Err(ImageError::InvalidDimensions {
                width: 0,
                height: 1
            })
        ));
    }
}
