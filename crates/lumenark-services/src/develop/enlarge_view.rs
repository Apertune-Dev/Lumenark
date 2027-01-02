//! Shows the edit that enlarges a photo (ADR-072), for the visible part of the photo.
//!
//! Enlarging all of it takes minutes without a graphics card, and nobody sees the new details before zooming in. So
//! frontends show the photo without them first, and run an [`EnlargeViewJob`] on another thread when the view stays the
//! same. Exports and prints enlarge the whole photo.

use std::sync::Arc;

use lumenark_core::Enlargement;
use lumenark_image::{Display, Preview, Renderer, View};

use crate::develop::network::NetworkProgress;
use crate::develop::session::{ImageSession, Shown};
use crate::error::ServiceError;
use crate::export::enlarge::{MARGIN, check_network, enlarge_to, is_too_large};
use crate::render_job::RenderJob;

/// What the network sees around the visible part, in photo pixels. The second time, it needs half of its margin, and
/// resizing between both times needs a few pixels.
const AROUND: u32 = MARGIN + MARGIN / 2 + 12;

/// Enlarges the visible part of a photo.
pub struct EnlargeViewJob {
    render: RenderJob,
    enlargement: Enlargement,
    view: View,
    /// The part that the network needs, in whole photo pixels.
    start: [u32; 2],
    size: [u32; 2],
    times: u32,
}

/// The visible part with its new details.
pub struct EnlargedView {
    pub preview: Preview,
    /// Why the graphics card was not used, although there is one.
    pub problem: Option<String>,
}

/// Whether the screen shows more pixels than `view` has in the photo. Otherwise, nobody could see new details.
fn is_zoomed_in(view: &View) -> bool {
    view.output[0] as f32 > view.size[0] * 1.001
}

impl EnlargeViewJob {
    /// Prepare it for another screen than that of the renderer.
    pub fn on(self, display: Option<Arc<Display>>) -> Self {
        Self {
            render: self.render.on(display),
            ..self
        }
    }

    fn new(render: RenderJob, enlargement: Enlargement, view: View, photo: [u32; 2]) -> Self {
        // Doubling the size once is enough if the screen shows no more, and much faster.
        let is_doubled = view.output[0] as f32 <= view.size[0] * 2.001;
        let times = if is_doubled { 2 } else { enlargement.times };
        // Even numbers, so that three times the size fits to whole pixels after the first time as well.
        let start = view
            .origin
            .map(|at| (at.max(0.0) as u32).saturating_sub(AROUND) / 2 * 2);
        let size = [0, 1].map(|axis| {
            let end = (view.origin[axis] + view.size[axis]).ceil().max(0.0) as u32 + AROUND;
            end.next_multiple_of(2).min(photo[axis]) - start[axis].min(photo[axis])
        });
        Self {
            render,
            enlargement,
            view,
            start,
            size,
            times,
        }
    }

    /// Render and enlarge the part. Takes from less than a second to more than a minute.
    pub fn run(
        self,
        renderer: &Renderer,
        progress: &NetworkProgress,
    ) -> Result<EnlargedView, ServiceError> {
        check_network(self.enlargement)?;
        let start = self.start.map(|at| at as f32);
        let part = View {
            origin: start,
            ..View::full(self.size)
        };
        let image = self.render.for_next_step(renderer, part)?;
        let [width, height] = self.size.map(|side| side * self.times);
        let on_progress = |done| {
            progress.set(done);
            !progress.is_cancelled()
        };
        let (image, problem) = enlarge_to(&image, (width, height), &on_progress)?;
        let times = self.times as f32;
        let view = View {
            origin: [0, 1].map(|axis| (self.view.origin[axis] - start[axis]) * times),
            size: self.view.size.map(|side| side * times),
            ..self.view
        };
        Ok(EnlargedView {
            preview: self.render.show(renderer, image, view)?,
            problem,
        })
    }
}

impl ImageSession {
    /// Enlarge the result of all edits with a network, or not any more.
    pub fn set_enlargement(&mut self, enlargement: Option<Enlargement>) {
        let (least, most) = Enlargement::TIMES.into_inner();
        self.graph.enlargement = enlargement.map(|enlargement| Enlargement {
            times: enlargement.times.clamp(least, most),
            ..enlargement
        });
    }

    /// Width and height of the result in pixels, after cropping, turning, and enlarging.
    pub fn enlarged_size(&self) -> [u32; 2] {
        self.enlarged(self.size())
    }

    /// How large something with `size` photo pixels is after the edits enlarged it.
    pub fn enlarged(&self, size: [u32; 2]) -> [u32; 2] {
        let enlargement = self.graph.enlargement;
        enlargement.map_or(size, |enlargement| enlargement.enlarged(size))
    }

    /// Whether the edits enlarge the photo so much that it cannot be exported in this size.
    pub fn is_enlarged_too_much(&self) -> bool {
        self.graph.enlargement.is_some() && is_too_large(self.enlarged_size())
    }

    /// Whether the edits enlarge the photo, and the screen can show more than without that.
    pub fn shows_enlargement(&self, shown: &Shown, view: &View) -> bool {
        self.graph.enlargement.is_some() && !shown.is_unedited && is_zoomed_in(view)
    }

    /// What is needed to show a part of the photo with the details that the edits ask for. `None` if they ask for none, if
    /// nobody could see them, or if another network has to run first.
    pub fn enlarge_view_job(&self, shown: &Shown, view: View) -> Option<EnlargeViewJob> {
        let enlargement = self.graph.enlargement?;
        let photo = shown.geometry.output_size(self.photo_size());
        (self.shows_enlargement(shown, &view)
            && self.is_denoise_shown()
            && self.is_sharpness_shown())
        .then(|| EnlargeViewJob::new(self.preview_job(shown), enlargement, view, photo))
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};

    use super::*;
    use crate::open_photo::open_image;

    fn stripes() -> RgbImage {
        RgbImage::from_fn(200, 150, |x, y| {
            let is_light = (x as f32 + y as f32 * 0.4).rem_euclid(14.0) < 7.0;
            Rgb([if is_light { 190 } else { 40 }; 3])
        })
    }

    fn open(renderer: &Renderer) -> ImageSession {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        stripes().save(&path).unwrap();
        open_image(None, renderer, &path).unwrap()
    }

    fn shown(session: &ImageSession) -> Shown {
        Shown {
            geometry: session.graph().geometry,
            mask: None,
            is_unedited: false,
        }
    }

    fn set(session: &mut ImageSession, times: u32) {
        session.set_enlargement(Some(Enlargement {
            times,
            ..Enlargement::default()
        }));
    }

    /// 60 x 40 pixels away from the edges, with `zoom` screen pixels for each.
    fn middle(zoom: u32) -> View {
        View {
            origin: [70.0, 60.0],
            size: [60.0, 40.0],
            output: [60 * zoom, 40 * zoom],
            full_detail: false,
        }
    }

    #[test]
    fn test_jobs_only_for_what_can_be_seen() {
        let renderer = Renderer::cpu();
        let mut session = open(&renderer);
        let now = shown(&session);
        assert!(session.enlarge_view_job(&now, middle(2)).is_none());
        set(&mut session, 2);
        assert!(session.enlarge_view_job(&now, middle(2)).is_some());
        assert!(session.enlarge_view_job(&now, middle(1)).is_none());
        let before = Shown {
            is_unedited: true,
            ..now
        };
        assert!(session.enlarge_view_job(&before, middle(2)).is_none());
        // The noise would be enlarged too.
        session.set_ai_denoise(Some(Default::default()));
        assert!(session.enlarge_view_job(&now, middle(2)).is_none());
        session.set_ai_denoise(None);
        assert_eq!(session.enlarged_size(), [400, 300]);
        session.set_enlargement(None);
        assert_eq!(session.enlarged_size(), [200, 150]);
    }

    /// What the user sees at 100% must be what the export contains.
    #[test]
    fn test_view_shows_the_pixels_of_the_export() {
        let renderer = Renderer::cpu();
        for times in [2, 3, 4] {
            let mut session = open(&renderer);
            session.graph_mut().base.light.exposure = 0.3;
            session.graph_mut().base.sharpening.amount = 50.0;
            set(&mut session, times);
            let whole = session.render_full(&renderer).unwrap();
            let size = (200 * times, 150 * times);
            let whole = enlarge_to(&whole, size, &|_| true).unwrap().0.to_rgba8();

            let job = session.enlarge_view_job(&shown(&session), middle(times));
            let progress = NetworkProgress::default();
            let view = job.unwrap().run(&renderer, &progress).unwrap();
            assert!(progress.get() > 0.99);
            let Preview::Image(part) = view.preview else {
                panic!("the CPU returns pixels");
            };
            assert_eq!(part.dimensions(), (60 * times, 40 * times));
            for (x, y, pixel) in part.enumerate_pixels() {
                let expected = whole.get_pixel(70 * times + x, 60 * times + y);
                let difference = pixel.0[1].abs_diff(expected.0[1]);
                assert!(difference <= 3, "{times} {x} {y} {pixel:?} {expected:?}");
            }
        }
    }

    #[test]
    fn test_whole_photo_and_stopping() {
        let renderer = Renderer::cpu();
        let mut session = open(&renderer);
        set(&mut session, 4);
        let view = View {
            output: [300, 225],
            ..View::full([200, 150])
        };
        let job = session.enlarge_view_job(&shown(&session), view).unwrap();
        assert_eq!((job.start, job.size, job.times), ([0, 0], [200, 150], 2));
        let progress = NetworkProgress::default();
        progress.cancel();
        let result = job.run(&renderer, &progress);
        assert!(matches!(result, Err(ServiceError::Cancelled)));
    }

    #[test]
    fn test_warns_about_photos_that_are_too_large() {
        let mut session = open(&Renderer::cpu());
        assert!(!session.is_enlarged_too_much());
        set(&mut session, 4);
        assert!(!session.is_enlarged_too_much());
        assert!(is_too_large([24_000, 20_000]));
        assert!(is_too_large([70_000, 10]));
        assert!(!is_too_large([24_000, 16_000]));
    }
}
