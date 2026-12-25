//! Chooses between the GPU and the CPU renderer.

use std::sync::{Arc, Mutex, PoisonError};

use image::RgbaImage;
use lumenark_core::{
    Adjustments, EditGraph, Geometry, Layer, LayerType, LensCorrection, Mask, MaskImage,
    MixerColor, Repair, RepairKind, Upright,
};
use tracing::{info, warn};

use crate::adjust::{self, Adjust};
use crate::color::{encode, luminance};
use crate::cpu;
use crate::display::Display;
use crate::dust;
use crate::error::ImageError;
use crate::gpu::{GpuHistogram, GpuRenderer, GpuSource};
use crate::grade;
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

/// Why the CPU is used instead of the GPU.
#[derive(Default)]
struct Fallback {
    /// Reason of the latest failure. Cleared when the GPU works again.
    reason: Option<String>,
    /// Message the user has not seen yet.
    notice: Option<String>,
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

/// A decoded photo, ready to render.
pub struct Photo {
    source: Arc<Source>,
    /// The parts that the latest repairs replaced.
    patches: Mutex<PatchCache>,
    /// A copy with patches, only made if the CPU renders repairs.
    repaired: Mutex<Option<RepairedCopy>>,
    /// The latest small copy with patches.
    small: Mutex<Option<SmallCopy>>,
    look: Option<Arc<Look>>,
    /// Missing without a GPU, or if the photo did not fit into its memory.
    gpu: Option<GpuSource>,
}

impl Photo {
    /// A photo that is not on the graphics card. See [`Renderer::upload`].
    pub fn new(image: impl Into<LinearImage>, look: Option<Look>) -> Self {
        Self::with_source(Arc::new(Source::new(image)), look.map(Arc::new))
    }

    /// The same photo, but not on the graphics card. Both share their pixels.
    pub fn in_memory(&self) -> Self {
        Self::with_source(Arc::clone(&self.source), self.look.clone())
    }

    fn with_source(source: Arc<Source>, look: Option<Arc<Look>>) -> Self {
        Self {
            source,
            patches: Mutex::default(),
            repaired: Mutex::default(),
            small: Mutex::default(),
            look,
            gpu: None,
        }
    }
}

/// A rendered preview, wherever it was made.
pub enum Preview {
    /// Colors for the screen, decoded like sRGB after multiplying them by alpha.
    Texture(wgpu::Texture),
    /// Colors for the screen, with separate alpha.
    Image(RgbaImage),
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

        let (width, height) = image.dimensions();
        let mut pixels = image.encode_srgb_f32();
        let out_of_gamut = proof.apply(&mut pixels, gamut_warning);

        if gamut_warning && let Some(indices) = out_of_gamut {
            // Highlight out-of-gamut pixels by blending toward magenta.
            for index in indices {
                let offset = index * 4;
                if offset + 3 < pixels.len() {
                    pixels[offset] = (pixels[offset] + 1.0) * 0.5;
                    pixels[offset + 1] *= 0.3;
                    pixels[offset + 2] = (pixels[offset + 2] + 1.0) * 0.5;
                }
            }
        }

        LinearImage::from_srgb_f32(width, height, &pixels).unwrap_or(image)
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
                .ok();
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
        let display = self.display();
        let patches = photo.patches(&graph.repairs);
        self.without_failing_effects(photo, graph, |plan| {
            let mut plan = plan.clone();
            if let Some(mask) = shown_mask {
                plan.show_mask(mask);
            }
            self.render_preview(photo, &patches, &plan, view, &display)
        })
    }

    fn render_preview(
        &self,
        photo: &Photo,
        patches: &[Arc<Patch>],
        plan: &Plan,
        view: View,
        display: &Arc<Display>,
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
            Ok(Preview::Image(display.convert(&image)))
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

    /// Render everything the crop contains at full resolution.
    pub fn render_full(&self, photo: &Photo, graph: &EditGraph) -> Result<LinearImage, ImageError> {
        self.render_full_plan(photo, graph, &photo.plan(graph)?)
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

    /// Start calculating the histogram of the whole photo with its edits.
    ///
    /// Without a GPU, the result is ready when this returns.
    pub fn start_histogram(
        &self,
        photo: &Photo,
        graph: &EditGraph,
    ) -> Result<HistogramTask, ImageError> {
        let patches = photo.patches(&graph.repairs);
        self.without_failing_effects(photo, graph, |plan| {
            self.on_repaired(photo, plan, &patches, |gpu, source| {
                gpu.start_histogram(source, plan).map(TaskState::Running)
            })
            .unwrap_or_else(|| cpu_histogram(photo, graph, plan).map(TaskState::Finished))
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
                cpu_histogram(photo, graph, plan).map(|histogram| Ok(*histogram))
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
            let plan = Plan::for_preview(graph, photo.look.as_ref())?;
            match render(&plan) {
                Err(e @ ImageError::Effect { .. }) if plan.has_effects() => {
                    warn!(error = %e, "Rendering without an effect");
                    self.fallback().notice = Some(e.to_string());
                }
                result => return result,
            }
        }
    }

    /// A message about falling back to the CPU, once per problem.
    pub fn take_notice(&self) -> Option<String> {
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
        if plan.has_effects() {
            return None;
        }
        self.on_gpu(photo, |gpu, source| {
            // Another thread can render the same photo with other repairs.
            let _shown = gpu.show_patches(source, photo.source.image(), patches)?;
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
            fallback.notice = Some(format!("Using the slower CPU renderer ({summary})"));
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
) -> Result<Box<Histogram>, ImageError> {
    // Use reduced sampling for CPU fallback — halves computation time
    // compared to the GPU sample rate while staying visually accurate.
    let view = crate::histogram::cpu_sample_view(plan.geometry.output_size(photo.size()));
    let source = photo.repaired(&photo.patches(&graph.repairs));
    let image = cpu::render_plan(&source, plan, view)?;
    Ok(Box::new(Histogram::of(&image.to_rgba8())))
}

impl Photo {
    fn plan(&self, graph: &EditGraph) -> Result<Plan, ImageError> {
        Plan::new(graph, self.look.as_ref())
    }

    fn patches(&self, repairs: &[Repair]) -> Vec<Arc<Patch>> {
        let mut cache = self.patches.lock().unwrap_or_else(PoisonError::into_inner);
        cache.patches(self.source.image(), repairs)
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
        if patches.is_empty() {
            return Arc::clone(&self.source);
        }
        let rendered = view.before_filters(plan).map_or(view, |(inner, ..)| inner);
        let level = self.source.level_number(rendered);
        if level == 0 {
            return self.repaired(&patches);
        }
        let mut small = self.small.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(small) = &*small
            && small.level == level
            && small.patches.len() == patches.len()
            && changed_areas(&small.patches, &patches).is_empty()
        {
            return Arc::clone(&small.source);
        }
        let source = Arc::new(self.source.with_repaired_level(level, &patches));
        *small = Some(SmallCopy {
            patches,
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
    pub fn find_dust(&self, repairs: &[Repair], sensitivity: f32) -> Vec<Repair> {
        /// Dust fades out, so the area has to be a bit larger than what is found.
        const MARGIN: f32 = 1.15;

        let [width, height] = self.size();
        let scale = (dust::SIDE as f32 / width.max(height) as f32).min(1.0);
        let mut view = View::full([width, height]);
        view.output = view.size.map(|side| (side * scale).round().max(1.0) as u32);
        let spots = dust::find(
            &self.unedited(&Default::default(), repairs, view),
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
        self.find_sources(&new.collect::<Vec<_>>(), repairs)
    }

    /// Change angle and perspective of the crop so that lines in the photo become vertical or
    /// horizontal. `None` if there are not enough clear lines. This is slow.
    pub fn find_upright(&self, graph: &EditGraph, upright: Upright) -> Option<Geometry> {
        let size = self.size();
        let longest = size[0].max(size[1]) as f32;
        let scale = (upright::SIDE as f32 / longest).min(1.0);
        let mut view = View::full(size);
        view.output = view.size.map(|side| (side * scale).round().max(1.0) as u32);
        let image = self.unedited(&graph.lens, &graph.repairs, view);
        upright::find(&image, &graph.geometry, upright, size)
    }

    /// Render the photo with nothing but the lens correction and repairs.
    fn unedited(&self, lens: &LensCorrection, repairs: &[Repair], view: View) -> LinearImage {
        let plan = Plan {
            lens: lens.clone(),
            geometry: Default::default(),
            steps: Vec::new(),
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
    ) -> Option<MaskImage> {
        let image = self.source.image();
        if !lens.is_warping() && repairs.is_empty() {
            return subject::find(image, area);
        }
        let side = image.width().max(image.height());
        let scale = (subject::MASK_SIDE as f32 / side as f32).min(1.0);
        let mut view = View::full(self.size());
        view.output = view.size.map(|side| (side * scale).round().max(1.0) as u32);
        subject::find(&self.unedited(lens, repairs, view), area)
    }

    /// Where a position in the photo with a corrected lens is in the original one. Both
    /// are fractions of its size.
    pub fn original_position(&self, position: [f32; 2], lens: &LensCorrection) -> [f32; 2] {
        let size = self.size();
        let Some(warp) = Warp::new(lens, size) else {
            return position;
        };
        let pixel = [0, 1].map(|axis| position[axis] * size[axis] as f32);
        let ([_, green, _], _) = warp.source(pixel);
        [0, 1].map(|axis| green[axis] / size[axis] as f32)
    }

    /// The reverse of [`original_position`](Self::original_position).
    pub fn corrected_position(&self, position: [f32; 2], lens: &LensCorrection) -> [f32; 2] {
        /// Lenses change positions little, so each step removes most of the error.
        const STEPS: usize = 12;

        if !lens.is_warping() {
            return position;
        }
        let mut corrected = position;
        for _ in 0..STEPS {
            let found = self.original_position(corrected, lens);
            corrected = [0, 1].map(|axis| corrected[axis] + position[axis] - found[axis]);
        }
        corrected
    }

    /// The curve of a RAW photo. `None` for others, whose colors are for a display already.
    pub fn look(&self) -> Option<&Look> {
        self.look.as_deref()
    }

    /// Width and height of the whole photo in pixels.
    pub fn size(&self) -> [u32; 2] {
        self.source.image().dimensions().into()
    }

    /// Temperature and tint that make the photo without adjustments grey at a position given
    /// as fractions of its size. `None` if it is too dark there.
    pub fn neutral_white_balance(&self, position: [f32; 2], graph: &EditGraph) -> Option<[f32; 2]> {
        adjust::neutralize(self.average_color(position, graph))
    }

    /// The range of colors that the mixer in `adjustments` changes at a position given as
    /// fractions of the size. `before` is applied first. `None` if the photo is grey there.
    pub fn mixer_color_at(
        &self,
        position: [f32; 2],
        graph: &EditGraph,
        before: Option<&Adjustments>,
        adjustments: &Adjustments,
    ) -> Option<MixerColor> {
        let mut color = self.average_color(position, graph);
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
        grade::mixer_color(color)
    }

    /// The sRGB-encoded color of the photo without adjustments at a position given as fractions
    /// of its size, for color range masks.
    pub fn range_color_at(&self, position: [f32; 2], graph: &EditGraph) -> [f32; 3] {
        let color = self.average_color(position, graph);
        color.map(|light| crate::color::encode(light.clamp(0.0, 1.0)))
    }

    /// The color of the photo with repairs, but without other edits, around a position in the
    /// photo with a corrected lens. In linear light.
    fn average_color(&self, position: [f32; 2], graph: &EditGraph) -> [f32; 3] {
        /// Averages the noise of single pixels.
        const RADIUS: u32 = 2;

        let [x, y] = self.original_position(position, &graph.lens);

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
        sum.map(|sum| sum / image.pixels().len() as f32)
    }

    /// Brightness of the photo with repairs and a corrected lens, but without other edits, at a
    /// position given as fractions of its size. Matches the values of luminance range masks.
    pub fn luminance_at(&self, position: [f32; 2], graph: &EditGraph) -> f32 {
        let size = self.size();
        let pixel = [0, 1].map(|axis| position[axis] * size[axis] as f32);
        let warp = Warp::new(&graph.lens, size);
        let ([_, [x, y], _], gain) = warp.map_or(([pixel; 3], 1.0), |warp| warp.source(pixel));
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
        encode(luminance(light))
    }
}
