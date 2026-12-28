//! Photos of others whose original is not here: a large preview in the Library, and what they can
//! be used for.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, FontId, Rect};
use image::RgbaImage;
use lumenark_catalog::AwaitedPhoto;
use lumenark_core::ImageId;
use lumenark_services::{load_preview, preview_path};

use super::{SharedProjects, SharedResult};
use crate::app::{LumenarkApp, shared_files_path};
use crate::library::view::{LibraryView, paint_texture};
use crate::localization::MessageId;
use crate::tasks::{TaskError, TaskResult};
use crate::theme;

/// The preview that is shown large.
pub(super) struct LargePreview {
    photo: ImageId,
    /// Whether it is the newest one.
    is_current: bool,
    texture: Option<egui::TextureHandle>,
}

/// What the user should know about the file of such a photo, in short and in
/// long, as message descriptors that are formatted where they are shown.
pub(super) fn describe(photo: &AwaitedPhoto) -> (MessageId, MessageId) {
    if photo.is_video && !photo.gets_original {
        return (
            MessageId::LibraryAwaitedVideoShort,
            MessageId::LibraryAwaitedVideoLong,
        );
    }
    match (photo.has_preview, photo.is_outdated, photo.gets_original) {
        (false, ..) => (
            MessageId::LibraryAwaitedNoFileShort,
            MessageId::LibraryAwaitedNoFileLong,
        ),
        (true, true, _) => (
            MessageId::LibraryAwaitedOutdatedShort,
            MessageId::LibraryAwaitedOutdatedLong,
        ),
        (true, false, true) => (
            MessageId::LibraryAwaitedPreviewShort,
            MessageId::LibraryAwaitedPreviewOriginalLong,
        ),
        (true, false, false) => (
            MessageId::LibraryAwaitedPreviewShort,
            MessageId::LibraryAwaitedPreviewOnlyLong,
        ),
    }
}

impl SharedProjects {
    /// Whether the original of a photo is only on other computers.
    pub fn is_awaited(&self, photo: ImageId) -> bool {
        self.awaited.contains_key(&photo)
    }

    /// The note about the file of a photo, in short and in long. `None` if the original is here.
    pub fn file_note(&self, photo: ImageId) -> Option<(MessageId, MessageId)> {
        self.awaited.get(&photo).map(describe)
    }

    /// The picture to show instead of the original.
    pub fn preview_of(&self, photo: ImageId) -> Option<PathBuf> {
        let photo = self.awaited.get(&photo).filter(|photo| photo.has_preview)?;
        let path = preview_path(&shared_files_path(), photo.project, photo.record);
        Some(path)
    }
}

impl LibraryView {
    /// Only the photos with an original on this computer, for what does not work without.
    pub fn with_originals(&self, ids: Vec<ImageId>) -> Vec<ImageId> {
        let mut ids = self.without_videos(ids);
        ids.retain(|id| !self.shared.is_awaited(*id));
        ids
    }
}

impl LumenarkApp {
    /// Show a photo without its original in the Library, because it cannot be edited.
    pub(crate) fn show_preview_of_awaited(&mut self, ctx: &egui::Context, id: ImageId) {
        self.cancel_opening();
        self.leave_focus_mode(ctx);
        if self.compare_active {
            return self.show_needs_original();
        }
        self.library.select_photo(id);
        self.set_module(crate::app::Module::Library);
        self.loupe_active = true;
    }

    /// Render the selected photo if its original is not here. Returns whether it did.
    pub(crate) fn ui_awaited_photo(&mut self, ui: &egui::Ui, area: Rect) -> bool {
        let current = self.library.selection.current;
        let Some(id) = current.filter(|id| self.library.shared.is_awaited(*id)) else {
            return false;
        };
        self.load_large_preview(ui.ctx(), id);
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
        let shared = &self.library.shared;
        let large = shared.large.as_ref().filter(|large| large.photo == id);
        let texture = large.and_then(|large| large.texture.as_ref());
        if let Some(texture) = texture.or_else(|| self.library.thumbnails.get(id)) {
            paint_texture(&painter, texture, area.shrink(8.0), Color32::WHITE);
        }
        if let Some((_, long)) = shared.file_note(id) {
            let text = self.localization.text(long);
            let color = theme::canvas_text_color(ui.ctx());
            let font = FontId::proportional(13.0);
            let galley = painter.layout(text, font, color, area.width() - 32.0);
            let top = area.center_top() + egui::vec2(0.0, 12.0);
            let place = Align2::CENTER_TOP.anchor_size(top, galley.size());
            let background = theme::canvas_color(ui.ctx()).gamma_multiply(0.85);
            painter.rect_filled(place.expand(6.0), 4.0, background);
            painter.galley(place.min, galley, color);
        }
        true
    }

    fn load_large_preview(&mut self, ctx: &egui::Context, id: ImageId) {
        let Some(path) = self.library.shared.preview_of(id) else {
            return;
        };
        let large = &mut self.library.shared.large;
        if large
            .as_ref()
            .is_some_and(|l| l.photo == id && l.is_current)
        {
            return;
        }
        let texture = large.take().filter(|large| large.photo == id);
        *large = Some(LargePreview {
            photo: id,
            is_current: true,
            texture: texture.and_then(|large| large.texture),
        });
        let renderer = Arc::clone(&self.renderer);
        let work = move || {
            let picture = load_preview(&path, None)?;
            Ok(renderer.display().convert_srgb(picture))
        };
        self.tasks.run(ctx, work, move |result| {
            TaskResult::SharedProjects(SharedResult::Preview { photo: id, result })
        });
    }

    pub(super) fn show_large_preview(
        &mut self,
        ctx: &egui::Context,
        photo: ImageId,
        result: Result<RgbaImage, TaskError>,
    ) {
        let large = self.library.shared.large.as_mut();
        let Some(large) = large.filter(|large| large.photo == photo) else {
            return;
        };
        match result {
            Ok(picture) => {
                let size = [picture.width() as usize, picture.height() as usize];
                let pixels = egui::ColorImage::from_rgba_unmultiplied(size, &picture);
                let options = egui::TextureOptions::LINEAR;
                large.texture = Some(ctx.load_texture("shared preview", pixels, options));
            }
            // The thumbnail stays.
            Err(e) => tracing::warn!(error = %e, "Cannot show a preview"),
        }
    }

    /// Files of others are here now, so show them instead of what was there before.
    pub(super) fn show_received_files(&mut self, ctx: &egui::Context, photos: &[ImageId]) {
        if let Some(large) = &mut self.library.shared.large {
            large.is_current &= !photos.contains(&large.photo);
        }
        for id in photos {
            self.library.thumbnails.invalidate(*id);
        }
        self.library.shared.check();
        self.load_shared_projects();
        let current = self.library.selection.current;
        let is_shown = self.loupe_active || self.compare_active;
        if let Some(id) = current.filter(|id| photos.contains(id))
            && is_shown
            && !self.library.shared.is_awaited(id)
        {
            self.open_from_library(ctx, id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_notes_about_files() {
        let localization = crate::localization::Localizer::bootstrap();
        let photo = |has_preview, is_outdated, gets_original| {
            let mut photo = AwaitedPhoto::new(uuid::Uuid::nil(), uuid::Uuid::nil(), gets_original);
            (photo.has_preview, photo.is_outdated) = (has_preview, is_outdated);
            photo
        };
        let short = |photo: &AwaitedPhoto| localization.text(describe(photo).0);
        let long = |photo: &AwaitedPhoto| localization.text(describe(photo).1);
        assert_eq!(short(&photo(false, false, true)), "File not here yet");
        assert!(long(&photo(true, false, true)).contains("on its way"));
        assert!(long(&photo(true, false, false)).contains("not edit"));
        let outdated = photo(true, true, false);
        assert_eq!(short(&outdated), "Waiting for a new preview");
        let mut video = photo(false, false, false);
        video.is_video = true;
        assert_eq!(short(&video), "Not on this computer");
    }
}
