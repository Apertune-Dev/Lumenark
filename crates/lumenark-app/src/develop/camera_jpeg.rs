//! Shows the JPEG of a RAW and JPEG pair instead of the edited RAW photo.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, Align2, FontId, Pos2, Rect};
use eframe::egui_wgpu::RenderState;
use lumenark_core::{ImageFormat, ImageRef};
use lumenark_services::{ImageSession, Shown, open_camera_jpeg};

use crate::app::{LumenarkApp, Module, task_error_message};
use crate::background::Background;
use crate::develop::preview::PreviewTexture;
use crate::develop::tool_bar::{Icon, view_button};
use crate::localization::MessageId;
use crate::shortcuts::ShortcutAction;
use crate::tasks::TaskError;
use crate::theme;

/// The JPEG that is shown.
pub(crate) struct CameraJpeg {
    /// Stays on for the next photos, to look through many of them.
    is_on: bool,
    /// The latest one, or why it could not be read. The error keeps its
    /// structured source, so it maps to a registered message when shown.
    opened: Option<(PathBuf, Result<Box<ImageSession>, TaskError>)>,
    opening: Option<(PathBuf, Background<Box<ImageSession>>)>,
    pub preview: PreviewTexture,
}

impl CameraJpeg {
    pub fn new(render_state: Option<RenderState>) -> Self {
        Self {
            is_on: false,
            opened: None,
            opening: None,
            preview: PreviewTexture::new(render_state),
        }
    }

    /// Show the edited photo again. The JPEG needs a lot of memory, so it is not kept.
    pub fn close(&mut self) {
        self.is_on = false;
        self.opened = None;
        self.opening = None;
    }

    /// Whether the file `path` still has to be read. Only one is read at a time.
    fn needs(&mut self, path: &Path) -> bool {
        if let Some((read, work)) = &self.opening {
            let Some(result) = work.result() else {
                return false;
            };
            // The structured error is kept, not flattened to a string.
            self.opened = Some((read.clone(), result));
            self.opening = None;
        }
        self.opened.as_ref().is_none_or(|(of, _)| of != path)
    }
}

impl LumenarkApp {
    /// The open photo, if it has a JPEG.
    fn photo_with_jpeg(&self) -> Option<&ImageRef> {
        let id = self.session.as_ref()?.image_ref().id;
        let image = self.library.library.image(id)?;
        image.companion.is_some().then_some(image)
    }

    /// Whether the canvas shows the JPEG. Before exports, it shows what will be exported.
    pub(crate) fn shows_camera_jpeg(&self) -> bool {
        let is_on = if self.module == Module::Export {
            self.settings.export_camera_jpeg && self.settings.export_format != ImageFormat::Dng
        } else {
            self.camera_jpeg.is_on
        };
        is_on && self.photo_with_jpeg().is_some()
    }

    fn toggle_camera_jpeg(&mut self) {
        if self.camera_jpeg.is_on {
            self.camera_jpeg.close();
        } else if self.photo_with_jpeg().is_some() {
            self.camera_jpeg.is_on = true;
            self.show_before = false;
        }
    }

    /// The shortcut works wherever a single photo is shown.
    pub(crate) fn handle_camera_jpeg_shortcut(&mut self, ctx: &egui::Context) {
        let is_photo_shown = match self.module {
            Module::Library => self.loupe_active,
            Module::Develop => true,
            Module::Export | Module::Print => false,
        };
        let shortcuts = &self.settings.shortcuts;
        if is_photo_shown && shortcuts.consume(ShortcutAction::ShowCameraJpeg, ctx) {
            self.toggle_camera_jpeg();
        }
    }

    /// Render the button, but only for photos that have a JPEG.
    pub(crate) fn ui_camera_jpeg_button(&mut self, ui: &mut egui::Ui, has_name: bool) {
        if self.photo_with_jpeg().is_none() {
            return;
        }
        let localization = self.localization.clone();
        let hint = self.settings.shortcuts.localized_hint(
            &localization,
            MessageId::DevelopCameraJpegHint,
            ShortcutAction::ShowCameraJpeg,
        );
        let name = localization.text(MessageId::DevelopCameraJpegName);
        let icon = (Icon::Camera, name.as_str());
        if view_button(ui, icon, self.camera_jpeg.is_on, has_name)
            .on_hover_text(hint)
            .clicked()
        {
            self.toggle_camera_jpeg();
        }
    }

    /// Render the JPEG in `area`. Returns where the user clicked on it.
    pub(crate) fn ui_camera_jpeg(&mut self, ui: &mut egui::Ui, area: Rect) -> Option<Pos2> {
        let image = self.photo_with_jpeg()?.clone();
        let path = image.companion.clone()?;
        if self.camera_jpeg.needs(&path) {
            self.camera_jpeg.opened = None;
            let renderer = Arc::clone(&self.renderer);
            let work = move || open_camera_jpeg(&renderer, &image).map(Box::new);
            self.camera_jpeg.opening = Some((path, Background::start(ui.ctx(), work)));
        }

        let localization = self.localization.clone();
        let opened = self.camera_jpeg.opened.as_ref().map(|(_, result)| result);
        let session = match opened {
            Some(Ok(session)) => session,
            Some(Err(e)) => {
                // The structured error maps at the display boundary; unknown
                // diagnostics stay raw technical details.
                let (id, args) =
                    task_error_message(MessageId::DevelopErrorCameraJpegCannotShow, e.as_ref());
                let text = localization.format(id, &args.as_args());
                paint_text(ui, area, &text);
                return None;
            }
            None => {
                paint_text(
                    ui,
                    area,
                    &localization.text(MessageId::DevelopCameraJpegOpening),
                );
                return None;
            }
        };
        let shown = Shown {
            geometry: session.graph().geometry,
            mask: None,
            is_unedited: false,
        };
        let size = session.photo_size();
        let ctx = ui.ctx().clone();
        let mut result = Ok(());
        let builder = egui::UiBuilder::new().max_rect(area);
        let clicked = ui.scope_builder(builder, |ui| {
            self.canvas.ui(ui, size, |view| {
                let frame;
                let preview = &mut self.camera_jpeg.preview;
                (frame, result) = preview.update(&ctx, &self.renderer, session, view, shown);
                frame
            })
        });
        if let Err(e) = result {
            self.show_task_error(MessageId::DevelopErrorCameraJpegShow, e.as_ref());
        }
        self.canvas.ui_zoom_localized(ui, &localization, area, size);
        clicked.inner
    }
}

fn paint_text(ui: &egui::Ui, area: Rect, text: &str) {
    let painter = ui.painter_at(area);
    painter.rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
    let color = theme::canvas_text_color(ui.ctx());
    let text = painter.layout(
        text.to_string(),
        FontId::proportional(14.0),
        color,
        area.width() * 0.8,
    );
    let place = Align2::CENTER_CENTER.anchor_size(area.center(), text.size());
    painter.galley(place.min, text, color);
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::localization::{Localizer, MessageArgs, TECHNICAL_DETAILS};

    #[test]
    fn test_only_one_file_is_read_at_a_time() {
        let ctx = egui::Context::default();
        let mut jpeg = CameraJpeg::new(None);
        let (first, second) = (Path::new("a.jpg"), Path::new("b.jpg"));
        assert!(jpeg.needs(first));
        let (sender, receiver) = std::sync::mpsc::channel::<()>();
        let work = move || {
            receiver.recv().unwrap();
            Err::<Box<ImageSession>, _>("damaged")
        };
        jpeg.opening = Some((first.to_path_buf(), Background::start(&ctx, work)));
        assert!(!jpeg.needs(first) && !jpeg.needs(second), "still reading");

        sender.send(()).unwrap();
        let start = Instant::now();
        while !jpeg.needs(second) {
            assert!(start.elapsed() < Duration::from_secs(60));
            std::thread::sleep(Duration::from_millis(5));
        }
        // It is not tried again and again.
        assert!(!jpeg.needs(first));
        // The stored error keeps its structured source, not a flattened string.
        let Some((_, Err(error))) = &jpeg.opened else {
            panic!("the failed read is stored");
        };
        assert_eq!(error.to_string(), "damaged");
        jpeg.close();
        assert!(jpeg.needs(first) && !jpeg.is_on);
    }

    #[test]
    fn exact_english_for_the_camera_jpeg_texts() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopCameraJpegName, "Camera JPEG"),
            (
                MessageId::DevelopCameraJpegHint,
                "Show the JPEG that the camera made, without your edits",
            ),
            (MessageId::DevelopCameraJpegOpening, "Opening the JPEG…"),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::DevelopErrorCameraJpegCannotShow, &args),
            "The JPEG cannot be shown: disk failure"
        );
        assert_eq!(
            localization.format(MessageId::DevelopErrorCameraJpegShow, &args),
            "Failed to show the JPEG: disk failure"
        );
    }

    #[test]
    fn structured_errors_map_and_keep_their_fallback() {
        use lumenark_services::ServiceError;

        let localization = Localizer::bootstrap();
        // NoCameraJpeg is now mapped to its shared message, byte-identical to
        // the previous raw Display output.
        let error: TaskError = Box::new(ServiceError::NoCameraJpeg);
        let (id, args) =
            task_error_message(MessageId::DevelopErrorCameraJpegCannotShow, error.as_ref());
        assert_eq!(id, MessageId::ErrorNoCameraJpeg);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "This photo has no JPEG of the camera"
        );
        // A deferred variant keeps the operation's registered wrapper with the
        // raw diagnostic as technical details, byte-identical to the previous
        // "The JPEG cannot be shown: {error}" text.
        let error: TaskError = Box::new(ServiceError::Template(
            lumenark_core::CoreError::InvalidComment("bad comment".into()),
        ));
        let (id, args) =
            task_error_message(MessageId::DevelopErrorCameraJpegCannotShow, error.as_ref());
        assert_eq!(id, MessageId::DevelopErrorCameraJpegCannotShow);
        assert_eq!(
            localization.format(id, &args.as_args()),
            format!("The JPEG cannot be shown: {}", error)
        );
        // A mapped structured error keeps its shared mapping.
        let error: TaskError = Box::new(ServiceError::PhotoMissing);
        let (id, _) =
            task_error_message(MessageId::DevelopErrorCameraJpegCannotShow, error.as_ref());
        assert_eq!(id, MessageId::ErrorPhotoMissing);
        // An unstructured OS diagnostic stays raw technical details.
        let error: TaskError = Box::new(std::io::Error::other("os diagnostic"));
        let (id, args) =
            task_error_message(MessageId::DevelopErrorCameraJpegCannotShow, error.as_ref());
        assert_eq!(id, MessageId::DevelopErrorCameraJpegCannotShow);
        assert_eq!(
            localization.format(id, &args.as_args()),
            "The JPEG cannot be shown: os diagnostic"
        );
    }
}
