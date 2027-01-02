//! Keeps the texture shown on the canvas up to date.

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, ColorImage, Rect, TextureHandle, TextureId, TextureOptions, Vec2, ViewportId,
};
use eframe::egui_wgpu::RenderState;
use lumenark_image::{Display, Preview, View};
use lumenark_services::{
    EnlargedView, ImageSession, NetworkProgress, PhotoKey, Renderer, ServiceError, Shown,
};
use wgpu::util::DeviceExt;

use crate::background::Background;
use crate::tasks::TaskError;

/// A preview that takes longer than this has a coarse one first.
const SLOW: Duration = Duration::from_millis(100);
/// How long a coarse preview may take.
const DRAFT_TIME: Duration = Duration::from_millis(50);
/// Coarse previews have at least one pixel for this many in each direction.
const MOST_COARSE: f32 = 4.0;
/// The full preview starts when nothing has changed for this time. It would delay the next
/// coarse ones otherwise.
const PAUSE: Duration = Duration::from_millis(150);

/// A texture and the part of the photo that it shows, which can be an earlier one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Frame {
    pub texture: TextureId,
    view: View,
    /// Width and height of the whole result in photo pixels.
    size: [u32; 2],
}

impl Frame {
    /// Where to draw the texture, if `view` of a photo with `size` belongs into `visible`.
    pub fn place(&self, visible: Rect, view: View, size: [u32; 2]) -> Rect {
        if self.view == view && self.size == size {
            return visible;
        }
        let scale = visible.size() / Vec2::from(view.size);
        // After changing the crop, the middle stays until there is a new preview.
        let moved = [0, 1].map(|axis| {
            let border = (size[axis] as f32 - self.size[axis] as f32) / 2.0;
            self.view.origin[axis] + border - view.origin[axis]
        });
        let first = visible.min + Vec2::from(moved) * scale;
        Rect::from_min_size(first, Vec2::from(self.view.size) * scale)
    }
}

/// A preview from another thread.
struct Rendered {
    image: RenderedImage,
    /// Seconds for each pixel.
    cost: f64,
}

enum RenderedImage {
    Texture(wgpu::Texture),
    /// Like it, with four numbers of 16 bits for each pixel.
    Bright {
        size: [u32; 2],
        content: Vec<u8>,
    },
    Image(ColorImage),
}

struct Running {
    work: Background<Rendered>,
    photo: PhotoKey,
    view: View,
    shown: Shown,
    /// Width and height of the whole result in photo pixels.
    size: [u32; 2],
    is_draft: bool,
    /// Whether the edits changed after it started.
    is_outdated: bool,
}

/// A network that adds details to the finished preview.
struct Enlarging {
    work: Background<EnlargedView>,
    progress: Arc<NetworkProgress>,
    /// Width and height of the whole result in photo pixels.
    size: [u32; 2],
}

/// Nobody needs the result any more.
impl Drop for Enlarging {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

/// What the current texture shows of the current edits.
#[derive(Clone, Copy, PartialEq)]
enum Progress {
    Outdated,
    Draft,
    Finished,
    /// With the details of the network that enlarges, or they could not be calculated.
    Enlarged,
}

/// The rendered preview, as a texture `egui` can draw.
pub struct PreviewTexture {
    render_state: Option<RenderState>,
    /// The screen, unless it is that of the main window.
    display: Option<Arc<Display>>,
    /// What the canvas needs, and since when.
    wanted: Option<(View, Shown)>,
    wanted_since: Instant,
    progress: Progress,
    /// The photo that was rendered last, also if that failed.
    photo: Option<PhotoKey>,
    /// The latest preview, also if it is outdated.
    current: Option<(PhotoKey, Frame)>,
    /// Only used if rendering is slow.
    running: Option<Running>,
    enlarging: Option<Enlarging>,
    /// Whether it shows the details of enlargements.
    has_details: bool,
    /// Whether something used it since [`stop_if_unseen`](Self::stop_if_unseen).
    is_seen: bool,
    /// Why the network did not run on the graphics card.
    network_problem: Option<String>,
    /// Seconds that the last slow preview took for each pixel.
    cost: Option<f64>,
    /// Slot for textures rendered on the GPU, reused for every render.
    gpu_slot: Option<TextureId>,
    /// Texture for previews rendered on the CPU.
    cpu_texture: Option<TextureHandle>,
}

impl PreviewTexture {
    pub fn new(render_state: Option<RenderState>) -> Self {
        Self {
            render_state,
            display: None,
            wanted: None,
            wanted_since: Instant::now(),
            progress: Progress::Outdated,
            photo: None,
            current: None,
            running: None,
            enlarging: None,
            has_details: true,
            is_seen: false,
            network_problem: None,
            cost: None,
            gpu_slot: None,
            cpu_texture: None,
        }
    }

    /// Show enlarged photos without their new details, where many photos are shown at once.
    pub fn without_details(self) -> Self {
        Self {
            has_details: false,
            ..self
        }
    }

    /// Stop the network that enlarges if nothing used the preview since the last call, such as after leaving Develop.
    pub fn stop_if_unseen(&mut self) {
        if !std::mem::take(&mut self.is_seen) {
            self.enlarging = None;
        }
    }

    /// Render for another screen than that of the main window from now on.
    pub fn set_display(&mut self, display: Option<Arc<Display>>) {
        self.display = display;
        self.invalidate();
    }

    /// Render again on the next use, because the edits changed.
    pub fn invalidate(&mut self) {
        self.progress = Progress::Outdated;
        self.wanted_since = Instant::now();
        self.enlarging = None;
        if let Some(running) = &mut self.running {
            running.is_outdated = true;
        }
    }

    /// Whether the preview is not as it should be yet.
    pub fn is_busy(&self) -> bool {
        self.running.is_some() || matches!(self.progress, Progress::Outdated | Progress::Draft)
    }

    /// How far the network that enlarges is, from 0 to 1. `None` if it does not run.
    pub fn enlarging(&self) -> Option<f32> {
        let enlarging = self.enlarging.as_ref()?;
        Some(enlarging.progress.get())
    }

    /// Whether the view is so close that the details of an enlargement are visible.
    pub fn shows_details(&self, session: &ImageSession) -> bool {
        let wanted = self.wanted.as_ref();
        wanted.is_some_and(|(view, shown)| session.shows_enlargement(shown, view))
    }

    /// Why the network that enlarges did not run on the graphics card, once.
    pub fn take_network_problem(&mut self) -> Option<String> {
        self.network_problem.take()
    }

    /// Render `view`, unless the texture shows it already.
    ///
    /// Returns what to draw, which is an earlier preview while a slow one is calculated in the
    /// background. There is none if the last render failed. A failed render is not repeated
    /// until the view or the edits change.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        renderer: &Arc<Renderer>,
        session: &ImageSession,
        view: View,
        shown: Shown,
    ) -> (Option<Frame>, Result<(), TaskError>) {
        self.is_seen = true;
        if self.wanted != Some((view, shown)) {
            self.invalidate();
            self.wanted = Some((view, shown));
        }
        let photo = session.photo_key();
        if self.photo.as_ref() != Some(&photo) {
            self.photo = Some(photo.clone());
            self.current = None;
            self.enlarging = None;
            self.progress = Progress::Outdated;
        }
        let mut result = self.render(ctx, renderer, session, &photo, view, shown);
        if result.is_err() {
            // Nothing is there to enlarge.
            self.progress = Progress::Enlarged;
            self.current = None;
        } else if self.progress == Progress::Finished {
            result = self.enlarge(ctx, renderer, session, &photo, view, shown);
            if result.is_err() {
                // The preview without the details stays.
                self.progress = Progress::Enlarged;
            }
        }
        (self.current.as_ref().map(|(_, frame)| *frame), result)
    }

    fn render(
        &mut self,
        ctx: &egui::Context,
        renderer: &Arc<Renderer>,
        session: &ImageSession,
        photo: &PhotoKey,
        view: View,
        shown: Shown,
    ) -> Result<(), TaskError> {
        self.receive(ctx, photo, (view, shown))?;
        if !self.is_busy() || self.running.is_some() {
            return Ok(());
        }

        let size = shown.geometry.output_size(session.photo_size());
        let job = session.preview_job(&shown).on(self.display.clone());
        if !job.is_slow(renderer) {
            let image = RenderedImage::from(job.preview(renderer, view)?);
            self.show(ctx, image, photo, view, size, false);
            self.progress = Progress::Finished;
            return Ok(());
        }

        let draft = self.draft_of(view);
        if draft.is_some() && self.progress == Progress::Draft {
            let pause = self.wanted_since.elapsed();
            if pause < PAUSE {
                ctx.request_repaint_after_for(PAUSE - pause, ViewportId::ROOT);
                return Ok(());
            }
        }
        let draft = draft.filter(|_| self.progress == Progress::Outdated);
        let is_draft = draft.is_some();
        let rendered = draft.unwrap_or(view);
        let renderer = Arc::clone(renderer);
        let work = Background::start(ctx, move || {
            let start = Instant::now();
            let image = RenderedImage::from(job.preview(&renderer, rendered)?);
            let pixels = f64::from(rendered.output[0]) * f64::from(rendered.output[1]);
            let cost = start.elapsed().as_secs_f64() / pixels.max(1.0);
            Ok::<_, TaskError>(Rendered { image, cost })
        });
        self.running = Some(Running {
            work,
            photo: photo.clone(),
            view,
            shown,
            size,
            is_draft,
            is_outdated: false,
        });
        Ok(())
    }

    /// Add the details that the edits ask for, once nothing has changed for a moment.
    fn enlarge(
        &mut self,
        ctx: &egui::Context,
        renderer: &Arc<Renderer>,
        session: &ImageSession,
        photo: &PhotoKey,
        view: View,
        shown: Shown,
    ) -> Result<(), TaskError> {
        if let Some(enlarging) = &self.enlarging {
            let Some(result) = enlarging.work.result() else {
                return Ok(());
            };
            let size = enlarging.size;
            self.enlarging = None;
            let enlarged = match result {
                Ok(enlarged) => enlarged,
                // Somebody else stopped it, so it starts again.
                Err(e) if matches!(e.downcast_ref(), Some(ServiceError::Cancelled)) => {
                    return Ok(());
                }
                Err(e) => return Err(e),
            };
            self.network_problem = enlarged.problem;
            self.show(ctx, enlarged.preview.into(), photo, view, size, false);
            self.progress = Progress::Enlarged;
            return Ok(());
        }
        let job = session.enlarge_view_job(&shown, view);
        let Some(job) = job.filter(|_| self.has_details) else {
            return Ok(());
        };
        let pause = self.wanted_since.elapsed();
        if pause < PAUSE {
            ctx.request_repaint_after_for(PAUSE - pause, ViewportId::ROOT);
            return Ok(());
        }
        let job = job.on(self.display.clone());
        let progress = Arc::new(NetworkProgress::default());
        let renderer = Arc::clone(renderer);
        let shared = Arc::clone(&progress);
        self.enlarging = Some(Enlarging {
            work: Background::start(ctx, move || {
                Ok::<_, TaskError>(job.run(&renderer, &shared)?)
            }),
            progress,
            size: shown.geometry.output_size(session.photo_size()),
        });
        Ok(())
    }

    /// Show the result of the other thread if it is ready. An outdated one is still closer to
    /// the current edits than the one before.
    fn receive(
        &mut self,
        ctx: &egui::Context,
        photo: &PhotoKey,
        wanted: (View, Shown),
    ) -> Result<(), TaskError> {
        let Some(result) = self.running.as_ref().and_then(|r| r.work.result()) else {
            return Ok(());
        };
        let Some(running) = self.running.take() else {
            return Ok(());
        };
        if running.photo != *photo {
            return Ok(());
        }
        let is_current = !running.is_outdated && (running.view, running.shown) == wanted;
        let rendered = match result {
            Ok(rendered) => rendered,
            // The next one can work again.
            Err(_) if !is_current => return Ok(()),
            Err(e) => return Err(e),
        };
        self.cost = Some(rendered.cost);
        let Running {
            view,
            size,
            is_draft,
            ..
        } = running;
        self.show(ctx, rendered.image, photo, view, size, is_draft);
        if is_current {
            self.progress = if is_draft {
                Progress::Draft
            } else {
                Progress::Finished
            };
        }
        Ok(())
    }

    /// The same view with fewer pixels, if rendering all of them takes long.
    fn draft_of(&self, view: View) -> Option<View> {
        let pixels = f64::from(view.output[0]) * f64::from(view.output[1]);
        let expected = self.cost? * pixels;
        if expected <= SLOW.as_secs_f64() {
            return None;
        }
        let factor = (expected / DRAFT_TIME.as_secs_f64()).sqrt() as f32;
        let factor = factor.min(MOST_COARSE);
        let output = view
            .output
            .map(|side| ((side as f32 / factor).round() as u32).max(1));
        Some(View { output, ..view })
    }

    fn show(
        &mut self,
        ctx: &egui::Context,
        image: RenderedImage,
        photo: &PhotoKey,
        view: View,
        size: [u32; 2],
        is_draft: bool,
    ) {
        let texture = match image {
            RenderedImage::Texture(texture) => {
                // The preview has exactly one pixel per screen pixel.
                self.show_gpu_texture(&texture, wgpu::FilterMode::Nearest)
            }
            RenderedImage::Bright { size, content } => {
                self.show_bright_image(size, &content, is_draft)
            }
            RenderedImage::Image(image) => Some(self.show_cpu_image(ctx, image, is_draft)),
        };
        self.current = texture.map(|texture| {
            let frame = Frame {
                texture,
                view,
                size,
            };
            (photo.clone(), frame)
        });
    }

    /// `egui` has no images that are brighter than white.
    fn show_bright_image(
        &mut self,
        [width, height]: [u32; 2],
        content: &[u8],
        is_draft: bool,
    ) -> Option<TextureId> {
        let state = self.render_state.as_ref()?;
        let descriptor = wgpu::TextureDescriptor {
            label: Some("bright preview"),
            size: wgpu::Extent3d {
                width,
                height,
                depth_or_array_layers: 1,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba16Float,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        };
        let texture = state.device.create_texture_with_data(
            &state.queue,
            &descriptor,
            wgpu::util::TextureDataOrder::LayerMajor,
            content,
        );
        let filter = if is_draft {
            wgpu::FilterMode::Linear
        } else {
            wgpu::FilterMode::Nearest
        };
        self.show_gpu_texture(&texture, filter)
    }

    fn show_gpu_texture(
        &mut self,
        texture: &wgpu::Texture,
        filter: wgpu::FilterMode,
    ) -> Option<TextureId> {
        let state = self.render_state.as_ref()?;
        let view = texture.create_view(&Default::default());
        let mut egui_renderer = state.renderer.write();

        let slot = match self.gpu_slot {
            Some(slot) => {
                egui_renderer.update_egui_texture_from_wgpu_texture(
                    &state.device,
                    &view,
                    filter,
                    slot,
                );
                slot
            }
            None => egui_renderer.register_native_texture(&state.device, &view, filter),
        };
        self.gpu_slot = Some(slot);
        self.gpu_slot
    }

    fn show_cpu_image(
        &mut self,
        ctx: &egui::Context,
        image: ColorImage,
        is_draft: bool,
    ) -> TextureId {
        let options = if is_draft {
            TextureOptions::LINEAR
        } else {
            TextureOptions::NEAREST
        };
        let texture = match self.cpu_texture.take() {
            Some(mut texture) => {
                texture.set(image, options);
                texture
            }
            None => ctx.load_texture("preview", image, options),
        };
        self.cpu_texture.insert(texture).id()
    }
}

impl From<Preview> for RenderedImage {
    fn from(preview: Preview) -> Self {
        match preview {
            Preview::Texture(texture) => Self::Texture(texture),
            Preview::Bright { size, pixels } => {
                let values = pixels.iter().flatten();
                let content = values.flat_map(|value| value.to_ne_bytes()).collect();
                Self::Bright { size, content }
            }
            Preview::Image(image) => {
                let size = [image.width() as usize, image.height() as usize];
                Self::Image(ColorImage::from_rgba_unmultiplied(size, image.as_raw()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Color32, pos2};
    use lumenark_core::Enlargement;

    use super::*;

    const VIEW: View = View {
        origin: [100.0, 50.0],
        size: [400.0, 200.0],
        output: [800, 400],
        full_detail: false,
    };

    /// `display.wgsl` does the same for previews rendered on the GPU.
    #[test]
    fn test_encoded_color_is_multiplied_by_alpha() {
        let image = ColorImage::from_rgba_unmultiplied(
            [3, 1],
            &[200, 100, 0, 128, 200, 100, 0, 255, 9, 9, 9, 0],
        );
        assert_eq!(
            image.pixels(),
            [
                Color32::from_rgba_premultiplied(100, 50, 0, 128),
                Color32::from_rgb(200, 100, 0),
                Color32::TRANSPARENT,
            ]
        );
    }

    #[test]
    fn test_earlier_previews_stay_at_their_part_of_the_photo() {
        let frame = Frame {
            texture: TextureId::default(),
            view: VIEW,
            size: [1000, 600],
        };
        let visible = Rect::from_min_max(pos2(10.0, 20.0), pos2(810.0, 420.0));
        assert_eq!(frame.place(visible, VIEW, [1000, 600]), visible);

        // Zoomed out to twice the area in both directions.
        let view = View {
            origin: [0.0, 0.0],
            size: [800.0, 400.0],
            ..VIEW
        };
        let place = frame.place(visible, view, [1000, 600]);
        assert_eq!(place.min, pos2(110.0, 70.0));
        assert_eq!(place.max, pos2(510.0, 270.0));

        // Cropped by 100 pixels at the left and right.
        let place = frame.place(visible, view, [800, 600]);
        assert_eq!(place.min, pos2(10.0, 70.0));
    }

    #[test]
    fn test_earlier_preview_is_shown_while_the_next_is_calculated() {
        let dir = tempfile::tempdir().unwrap();
        let renderer = Arc::new(Renderer::cpu());
        let open = |name: &str| {
            let path = dir.path().join(name);
            image::RgbImage::new(40, 20).save(&path).unwrap();
            lumenark_services::open_image(None, &renderer, &path).unwrap()
        };
        let mut session = open("a.png");
        let ctx = egui::Context::default();
        let view = View::full([40, 20]);
        let shown = Shown {
            geometry: session.graph().geometry,
            mask: None,
            is_unedited: false,
        };
        let mut preview = PreviewTexture::new(None);
        let update = |preview: &mut PreviewTexture, session: &ImageSession| {
            let (frame, result) = preview.update(&ctx, &renderer, session, view, shown);
            result.unwrap();
            frame
        };
        let finish = |preview: &mut PreviewTexture, update: &mut dyn FnMut(&mut _) -> _| {
            for _ in 0..500 {
                let frame: Option<Frame> = update(preview);
                if preview.progress == Progress::Finished {
                    return frame;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            panic!("no preview");
        };

        assert_eq!(update(&mut preview, &session), None, "does not wait");
        let first = finish(&mut preview, &mut |p| update(p, &session));
        assert!(first.is_some());

        session.graph_mut().base.light.exposure = 1.0;
        preview.invalidate();
        // Pretend that it is slow, so that there is a draft first.
        preview.cost = Some(1.0);
        assert_eq!(update(&mut preview, &session), first);
        assert!(preview.running.as_ref().unwrap().is_draft);
        let last = finish(&mut preview, &mut |p| update(p, &session));
        assert_eq!(last, first, "the same texture and place");

        // The picture of another photo would be wrong.
        assert_eq!(update(&mut preview, &open("b.png")), None);
    }

    #[test]
    fn test_details_follow_when_zoomed_in() {
        let dir = tempfile::tempdir().unwrap();
        let renderer = Arc::new(Renderer::cpu());
        let path = dir.path().join("a.png");
        image::RgbImage::new(40, 20).save(&path).unwrap();
        let mut session = lumenark_services::open_image(None, &renderer, &path).unwrap();
        session.set_enlargement(Some(Default::default()));
        let shown = Shown {
            geometry: session.graph().geometry,
            mask: None,
            is_unedited: false,
        };
        let ctx = egui::Context::default();
        let mut preview = PreviewTexture::new(None);
        // Returns whether the network ran until the preview did not change any more.
        let mut finish = |session: &ImageSession, view| {
            let mut has_run = false;
            for _ in 0..6000 {
                let (_, result) = preview.update(&ctx, &renderer, session, view, shown);
                result.unwrap();
                has_run |= preview.enlarging().is_some();
                let waits = preview.shows_details(session)
                    && session.is_denoise_shown()
                    && session.is_sharpness_shown();
                if preview.progress == Progress::Enlarged {
                    return has_run;
                }
                if preview.progress == Progress::Finished && !waits {
                    return has_run;
                }
                std::thread::sleep(Duration::from_millis(10));
            }
            panic!("no preview");
        };
        let fitting = View::full([40, 20]);
        assert!(!finish(&session, fitting), "nobody could see it");
        let close = View {
            output: [80, 40],
            ..fitting
        };
        assert!(finish(&session, close));
        assert!(!finish(&session, close), "only once");
        session.set_enlargement(None);
        assert!(!finish(&session, fitting));
    }

    #[test]
    fn test_a_new_view_stops_the_network() {
        let mut preview = PreviewTexture::new(None);
        let progress = Arc::new(NetworkProgress::default());
        let shared = Arc::clone(&progress);
        let (sender, receiver) = std::sync::mpsc::channel();
        let ctx = egui::Context::default();
        preview.enlarging = Some(Enlarging {
            work: Background::start(&ctx, move || {
                while !shared.is_cancelled() {
                    std::thread::sleep(Duration::from_millis(1));
                }
                let _ = sender.send(());
                Err::<EnlargedView, TaskError>("stopped".into())
            }),
            progress,
            size: [1, 1],
        });
        assert_eq!(preview.enlarging(), Some(0.0));
        preview.invalidate();
        assert_eq!(preview.enlarging(), None);
        receiver.recv_timeout(Duration::from_secs(60)).unwrap();
    }

    /// The second window shows one new photo after another, with the same size and place.
    #[test]
    fn test_another_photo_is_rendered_after_one_that_failed() {
        let dir = tempfile::tempdir().unwrap();
        let renderer = Arc::new(Renderer::cpu());
        let path = dir.path().join("a.png");
        image::RgbImage::new(40, 20).save(&path).unwrap();
        let open = || lumenark_services::open_image(None, &renderer, &path).unwrap();
        let (failed, next) = (open(), open());
        let view = View::full([40, 20]);
        let shown = Shown {
            geometry: failed.graph().geometry,
            mask: None,
            is_unedited: false,
        };
        let ctx = egui::Context::default();
        let mut preview = PreviewTexture::new(None);
        let (_, result) = preview.update(&ctx, &renderer, &failed, view, shown);
        result.unwrap();
        // What a failed render leaves behind.
        preview.running = None;
        preview.current = None;
        preview.progress = Progress::Finished;

        let (_, result) = preview.update(&ctx, &renderer, &failed, view, shown);
        result.unwrap();
        assert!(!preview.is_busy(), "not tried again in every frame");
        let (_, result) = preview.update(&ctx, &renderer, &next, view, shown);
        result.unwrap();
        assert!(preview.is_busy());
    }

    #[test]
    fn test_only_slow_previews_have_a_draft() {
        let mut preview = PreviewTexture::new(None);
        assert_eq!(preview.draft_of(VIEW), None, "unknown");
        let pixels = 800.0 * 400.0;
        preview.cost = Some(0.09 / pixels);
        assert_eq!(preview.draft_of(VIEW), None);
        preview.cost = Some(0.2 / pixels);
        let draft = preview.draft_of(VIEW).unwrap();
        assert_eq!(draft.output, [400, 200]);
        assert_eq!((draft.origin, draft.size), (VIEW.origin, VIEW.size));
        preview.cost = Some(60.0 / pixels);
        assert_eq!(preview.draft_of(VIEW).unwrap().output, [200, 100]);
    }

    #[test]
    fn test_enlargement_stops_when_nobody_sees_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        image::RgbImage::new(40, 20).save(&path).unwrap();
        let renderer = Arc::new(Renderer::cpu());
        let mut session = lumenark_services::open_image(None, &renderer, &path).unwrap();
        session.set_enlargement(Some(Enlargement::default()));
        let ctx = egui::Context::default();
        let view = View {
            output: [80, 40],
            ..View::full([40, 20])
        };
        let shown = Shown {
            geometry: session.graph().geometry,
            mask: None,
            is_unedited: false,
        };
        // Until the network runs, or until it should.
        let show = |preview: &mut PreviewTexture, session: &ImageSession| {
            let start = Instant::now();
            loop {
                let (frame, result) = preview.update(&ctx, &renderer, session, view, shown);
                let is_late = preview.progress == Progress::Finished && start.elapsed() > PAUSE * 2;
                if result.is_err() || preview.enlarging.is_some() || is_late {
                    return (frame, result);
                }
                assert!(start.elapsed() < Duration::from_secs(20), "no preview");
                std::thread::sleep(Duration::from_millis(10));
            }
        };

        let mut preview = PreviewTexture::new(None);
        show(&mut preview, &session).1.unwrap();
        let progress = Arc::clone(&preview.enlarging.as_ref().unwrap().progress);
        preview.stop_if_unseen();
        assert!(!progress.is_cancelled(), "it was just shown");
        preview.stop_if_unseen();
        assert!(progress.is_cancelled() && preview.enlarging.is_none());
        show(&mut preview, &session).1.unwrap();
        assert!(preview.enlarging.is_some(), "it starts again");

        let mut faces = PreviewTexture::new(None).without_details();
        show(&mut faces, &session).1.unwrap();
        assert!(faces.enlarging.is_none());

        // The photo stays visible without the details.
        session.set_enlargement(Some(Enlargement {
            network: 99,
            ..Enlargement::default()
        }));
        preview.invalidate();
        show(&mut preview, &session).1.unwrap();
        for _ in 0..500 {
            let (frame, result) = preview.update(&ctx, &renderer, &session, view, shown);
            if result.is_err() {
                assert!(frame.is_some());
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        panic!("an unknown network must fail");
    }
}
