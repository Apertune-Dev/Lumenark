//! Reads the photos next to the open one in the background, and shows a thumbnail of photos that
//! are not ready yet.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui::{self, Color32, Rect, pos2};
use lumenark_core::ImageId;
use lumenark_services::{
    Candidate, LoadedPhoto, ReadyPhotos, ServiceError, load_photo, read_photo,
};

use crate::app::{LumenarkApp, Module, OpenRequest};
use crate::tasks::{TaskError, TaskResult};
use crate::theme;

/// Photos that are ready open faster than this. Showing a thumbnail before would only flicker.
const PATIENCE: Duration = Duration::from_millis(120);

/// Photos that are ready, and what is known about the next ones.
#[derive(Default)]
pub struct NextPhotos {
    ready: ReadyPhotos,
    /// The open photo and its position in the library.
    current: Option<(ImageId, usize)>,
    /// Whether the user goes backwards through the library.
    is_backwards: bool,
    /// The photo to open as soon as it was read.
    awaited: Option<PathBuf>,
    /// When the app started to load the photo that the user chose.
    waiting_since: Option<Instant>,
}

impl NextPhotos {
    /// Free the memory.
    pub fn clear(&mut self) {
        self.ready.clear();
    }

    /// Whether this photo is being read in advance.
    pub fn is_reading(&self, path: &Path) -> bool {
        self.ready.is_reading(path)
    }

    /// Whether a read-ahead worker is still running.
    pub fn is_running(&self) -> bool {
        self.ready.is_running()
    }

    /// Forget pending read-ahead requests after their photos were removed.
    pub fn cancel(&mut self) {
        self.ready.clear();
        self.awaited = None;
        self.waiting_since = None;
    }

    /// Show a thumbnail if loading a photo takes longer.
    pub fn start_waiting(&mut self, ctx: &egui::Context) {
        self.waiting_since = Some(Instant::now());
        ctx.request_repaint_after(PATIENCE);
    }

    /// Follow the user through the library. Returns the positions of the photos that are probably
    /// opened next.
    fn follow(&mut self, id: ImageId, position: usize) -> [Option<usize>; 2] {
        if let Some((last, last_position)) = self.current
            && last != id
        {
            self.is_backwards = position < last_position;
        }
        self.current = Some((id, position));
        let around = [position.checked_add(1), position.checked_sub(1)];
        let [next, previous] = around;
        if self.is_backwards {
            [previous, next]
        } else {
            around
        }
    }
}

impl LumenarkApp {
    /// Load a photo in the background, or use it if it is ready.
    pub(crate) fn start_loading(&mut self, ctx: &egui::Context, path: PathBuf) {
        if self.next_photos.ready.is_reading(&path) {
            // Reading it twice would take longer.
            self.next_photos.awaited = Some(path);
            return;
        }
        let work = self.loading_work(path);
        self.tasks.run(ctx, work, TaskResult::Loaded);
    }

    /// Loads a photo on another thread.
    pub(crate) fn loading_work(
        &self,
        path: PathBuf,
    ) -> impl FnOnce() -> Result<Box<LoadedPhoto>, ServiceError> + Send + use<> {
        let renderer = Arc::clone(&self.renderer);
        let ready = self.next_photos.ready.get(&path);
        move || {
            let photo = match ready.filter(LoadedPhoto::is_current) {
                Some(photo) => photo.prepare(&renderer),
                None => load_photo(&renderer, &path)?,
            };
            Ok(Box::new(photo))
        }
    }

    /// Going back to a photo is as fast as going forward.
    pub(crate) fn keep_for_later(&mut self, photo: &LoadedPhoto) {
        if self.settings.reads_ahead {
            self.next_photos.ready.keep(photo);
        }
    }

    /// Read the next photo while the user looks at the open one.
    pub(crate) fn read_ahead(&mut self, ctx: &egui::Context) {
        if !self.settings.reads_ahead {
            self.next_photos.clear();
            return;
        }
        let is_stepping = self.module == Module::Develop || self.loupe_active;
        // The open photo is more important.
        if !is_stepping || self.is_loading || self.preview.is_busy() {
            return;
        }
        let Some(open) = self.session.as_ref().map(|session| session.image_ref()) else {
            return;
        };
        let photos = &self.library.photos;
        let Some(position) = photos.iter().position(|id| *id == open.id) else {
            return;
        };
        let around = self.next_photos.follow(open.id, position);
        let candidates: Vec<_> = around
            .into_iter()
            .flatten()
            .filter_map(|position| self.library.library.image(*photos.get(position)?))
            .map(|image| Candidate {
                path: image.path.clone(),
                size: [image.width, image.height],
            })
            .collect();
        let open = open.path.clone();
        self.read_ahead_of(ctx, &open, &candidates);
    }

    /// Read the photos that are probably opened after the `open` one, the most likely one first.
    pub(crate) fn read_ahead_of(
        &mut self,
        ctx: &egui::Context,
        open: &Path,
        candidates: &[Candidate],
    ) {
        if !self.settings.reads_ahead {
            return;
        }
        if let Some(path) = self.next_photos.ready.next(open, candidates) {
            let of = path.clone();
            self.tasks.run(
                ctx,
                move || read_photo(&path).map(Box::new),
                move |result| TaskResult::ReadAhead { path: of, result },
            );
        }
    }

    pub(crate) fn finish_reading_ahead(
        &mut self,
        ctx: &egui::Context,
        path: PathBuf,
        result: Result<Box<LoadedPhoto>, TaskError>,
    ) {
        // Errors are shown if the user opens the photo.
        let photo = result.inspect_err(|e| tracing::debug!(error = %e, "Cannot read ahead"));
        self.next_photos
            .ready
            .finish(path.clone(), photo.ok().as_deref());
        if self.next_photos.awaited.take_if(|p| *p == path).is_none() {
            return;
        }
        if let Some(OpenRequest { path, variant }) = self.waiting.take() {
            self.is_loading = false;
            self.load(ctx, path, variant);
        } else {
            self.start_loading(ctx, path);
        }
    }

    /// The thumbnail to show instead of the open photo, because another one is being opened.
    /// Everything that changes the open photo must be locked then.
    pub(crate) fn shown_opening(&self) -> Option<&egui::TextureHandle> {
        let is_slow = self.is_loading
            && self
                .next_photos
                .waiting_since
                .is_some_and(|since| since.elapsed() >= PATIENCE);
        let id = self.opening.filter(|_| is_slow)?;
        self.library.thumbnails.get(id)
    }

    /// Whether a photo of the Library is shown in Develop once it is loaded.
    pub(crate) fn shows_in_develop(&self, id: Option<ImageId>) -> bool {
        self.module == Module::Library
            && !self.loupe_active
            && !self.compare_active
            && !self.second_window.is_only_here(id)
    }

    /// Whether Develop is shown already, with the thumbnail of a photo from the Library.
    pub(crate) fn is_opening_in_develop(&self) -> bool {
        self.shows_in_develop(self.opening) && self.shown_opening().is_some()
    }

    /// Show the photo that is being opened. Returns whether there is one.
    pub(crate) fn ui_opening_photo(&self, ui: &egui::Ui, area: Rect) -> bool {
        let Some(texture) = self.shown_opening() else {
            return false;
        };
        let size = texture.resolution().map(|side| side as u32);
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
        paint_whole(&painter, texture.id(), self.canvas.fitting_rect(area, size));
        true
    }

    /// Show the thumbnail of the open photo while there is no preview yet.
    pub(crate) fn paint_until_preview(&self, ui: &egui::Ui, area: Rect, drawn: Rect) {
        let Some(session) = &self.session else { return };
        if let Some(texture) = self.library.thumbnails.get(session.image_ref().id) {
            paint_whole(&ui.painter_at(area), texture.id(), drawn);
        }
    }
}

fn paint_whole(painter: &egui::Painter, texture: egui::TextureId, place: Rect) {
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    painter.image(texture, place, whole, Color32::WHITE);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_the_direction_decides_what_comes_first() {
        let [a, b] = [ImageId::new(), ImageId::new()];
        let mut next = NextPhotos::default();
        assert_eq!(next.follow(a, 5), [Some(6), Some(4)]);
        assert_eq!(next.follow(b, 4), [Some(3), Some(5)]);
        // Also in the frames after that.
        assert_eq!(next.follow(b, 4), [Some(3), Some(5)]);
        assert_eq!(next.follow(a, 5), [Some(6), Some(4)]);
        assert_eq!(next.follow(b, 0), [None, Some(1)]);
    }
}
