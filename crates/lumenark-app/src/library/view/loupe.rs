//! One photo in the whole view, and two next to each other.

use std::sync::Arc;

use eframe::egui;
use lumenark_core::ImageId;

use crate::app::LumenarkApp;
use crate::develop::enlarge_tool::paint_enlarging;
use crate::library::view::LibraryMode;
use crate::localization::{MessageArgs, MessageId};
use crate::screens::map::ScreenMap;
use crate::theme;

/// Of the bar below the loupe and the compared photos.
const BAR_HEIGHT: f32 = 36.0;

impl LumenarkApp {
    /// Render the compare view: two photos side by side with synchronized zoom.
    pub(super) fn ui_library_compare(&mut self, ui: &mut egui::Ui) {
        // Load the selected photo as the reference (left side) if needed.
        if self.session.is_none()
            && let Some(id) = self.library.selection.current
        {
            self.open_from_library(ui.ctx(), id);
        }

        // Load the candidate (right side) if needed.
        if self.compare_session.is_none()
            && let Some(id) = self.compare_photo_id
        {
            self.compare_open(ui.ctx(), id);
        }

        let area = ui.available_rect_before_wrap();
        let photo_area = egui::Rect::from_min_max(
            area.min,
            egui::pos2(area.right(), area.bottom() - BAR_HEIGHT),
        );
        let half_width = photo_area.width() / 2.0;
        let left_area = egui::Rect::from_min_max(
            photo_area.min,
            egui::pos2(photo_area.left() + half_width, photo_area.bottom()),
        );
        let right_area = egui::Rect::from_min_max(
            egui::pos2(photo_area.left() + half_width, photo_area.top()),
            photo_area.max,
        );

        // Render left side (reference).
        self.ui_compare_side(ui, left_area, true);

        // Render right side (candidate).
        self.ui_compare_side(ui, right_area, false);

        // Synchronize zoom between the two canvases.
        self.sync_compare_views();

        // Divider line between the two photos.
        ui.painter().line_segment(
            [
                egui::pos2(photo_area.left() + half_width, photo_area.top()),
                egui::pos2(photo_area.left() + half_width, photo_area.bottom()),
            ],
            egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
        );

        // Bottom navigation bar.
        self.ui_compare_bar(ui, area);
    }

    /// Render one side of the compare view.
    ///
    /// `is_left` selects the reference (main session) or candidate (compare session).
    fn ui_compare_side(&mut self, ui: &mut egui::Ui, area: egui::Rect, is_left: bool) {
        use lumenark_services::Shown;

        let (geometry, _) = self.shown_geometry();
        let shown = Shown {
            geometry,
            mask: None,
            is_unedited: false,
        };
        let ctx = ui.ctx().clone();
        let renderer = Arc::clone(&self.renderer);
        let mut result = Ok(());
        // Each side reacts to the pointer on its own.
        let builder = egui::UiBuilder::new().id_salt(is_left).max_rect(area);

        if is_left {
            let Some(session) = self.session.as_ref() else {
                let text = self.localization.text(MessageId::LibraryNoReferencePhoto);
                self.ui_compare_placeholder(ui, area, &text);
                return;
            };
            let photo_size = session.photo_size();
            let image_size = geometry.output_size(photo_size);
            let preview = &mut self.preview;
            let canvas = &mut self.canvas;
            canvas.set_enlargement(session.graph().enlargement, &ctx, area, image_size);
            ui.scope_builder(builder, |ui| {
                let _clicked = canvas.ui(ui, image_size, |view| {
                    let frame;
                    (frame, result) = preview.update(&ctx, &renderer, session, view, shown);
                    frame
                });
            });
        } else {
            let Some(session) = self.compare_session.as_ref() else {
                let text = self.localization.text(MessageId::LibraryLoading);
                self.ui_compare_placeholder(ui, area, &text);
                return;
            };
            let photo_size = session.photo_size();
            let image_size = geometry.output_size(photo_size);
            let preview = &mut self.compare_preview;
            let canvas = &mut self.compare_canvas;
            canvas.set_enlargement(session.graph().enlargement, &ctx, area, image_size);
            ui.scope_builder(builder, |ui| {
                let _clicked = canvas.ui(ui, image_size, |view| {
                    let frame;
                    (frame, result) = preview.update(&ctx, &renderer, session, view, shown);
                    frame
                });
            });
        }
        if let Err(e) = result {
            self.show_message_error(MessageId::ErrorComparePreview, &*e);
        }

        let preview = if is_left {
            &self.preview
        } else {
            &self.compare_preview
        };
        paint_enlarging(ui, area, preview, &self.localization);

        // Label at the top.
        let label = if is_left {
            self.localization.text(MessageId::LibraryReference)
        } else {
            self.localization.text(MessageId::LibraryCandidate)
        };
        ui.painter().text(
            egui::pos2(area.left() + 8.0, area.top() + 8.0),
            egui::Align2::LEFT_TOP,
            label,
            egui::FontId::proportional(12.0),
            theme::canvas_text_color(ui.ctx()),
        );
    }

    /// Render a placeholder for an empty compare side.
    fn ui_compare_placeholder(&self, ui: &mut egui::Ui, area: egui::Rect, text: &str) {
        ui.painter()
            .rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(area.height() * 0.4);
                ui.colored_label(theme::canvas_text_color(ui.ctx()), text);
            });
        });
    }

    /// Show the same part of both photos.
    ///
    /// Detects which canvas was zoomed or moved since the last frame, and copies it to the other.
    fn sync_compare_views(&mut self) {
        if self.canvas.view() != self.compare_last_left_view {
            self.compare_canvas.set_view(self.canvas.view());
        } else if self.compare_canvas.view() != self.compare_last_right_view {
            self.canvas.set_view(self.compare_canvas.view());
        }
        self.compare_last_left_view = self.canvas.view();
        self.compare_last_right_view = self.compare_canvas.view();
    }

    /// Render the bottom navigation bar for the compare view.
    fn ui_compare_bar(&mut self, ui: &mut egui::Ui, area: egui::Rect) {
        let bar = egui::Rect::from_min_max(
            egui::pos2(area.left(), area.bottom() - BAR_HEIGHT),
            area.right_bottom(),
        );
        ui.painter()
            .rect_filled(bar, 0.0, ui.visuals().window_fill().gamma_multiply(0.85));

        ui.scope_builder(egui::UiBuilder::new().max_rect(bar.shrink(4.0)), |ui| {
            ui.horizontal(|ui| {
                let back = self.localization.text(MessageId::LibraryBackToGrid);
                if ui
                    .button(self.localization.text(MessageId::LibraryGrid))
                    .on_hover_text(back)
                    .clicked()
                {
                    self.show_library_as(ui.ctx(), LibraryMode::Grid);
                }
                ui.separator();
                for (name, help, distance) in [
                    ("⏴", MessageId::LibraryPreviousCandidate, -1),
                    ("⏵", MessageId::LibraryNextCandidate, 1),
                ] {
                    let help = self.localization.text(help);
                    if ui.button(name).on_hover_text(help).clicked() {
                        self.compare_step(ui.ctx(), distance);
                    }
                }
                ui.separator();

                // Position indicator for the candidate.
                if let Some(current) = self.compare_photo_id
                    && let Some(pos) = self.library.photos.iter().position(|id| *id == current)
                {
                    let args = MessageArgs::new()
                        .with("position", pos + 1)
                        .with("total", self.library.photos.len());
                    ui.weak(
                        self.localization
                            .format(MessageId::LibraryPositionOf, &args),
                    );
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let candidate = self.compare_photo_id;
                    let image = candidate.and_then(|id| self.library.library.image(id));
                    if let Some(image) = image.cloned() {
                        self.ui_photo_marks(ui, &image);
                        ui.separator();
                        let args = MessageArgs::new().with("filename", image.filename.as_str());
                        let text = self
                            .localization
                            .format(MessageId::LibraryRightFilename, &args);
                        ui.add(egui::Label::new(text).truncate());
                    }
                });
            });
        });
    }

    /// Move the candidate photo in compare view.
    pub(super) fn compare_step(&mut self, ctx: &egui::Context, direction: isize) {
        if let Some(id) = self.library.neighbor(self.compare_photo_id, direction) {
            self.compare_open(ctx, id);
        }
    }

    /// Render the loupe view: a single photo shown large for culling.
    pub(super) fn ui_library_loupe(&mut self, ui: &mut egui::Ui) {
        use lumenark_services::Shown;

        let whole = ui.available_rect_before_wrap();
        if self.ui_awaited_photo(ui, whole.with_max_y(whole.bottom() - BAR_HEIGHT)) {
            return self.ui_loupe_bar(ui, whole, None);
        }

        // Load the selected photo if none is loaded.
        if self.session.is_none()
            && let Some(id) = self.library.selection.current
        {
            self.open_from_library(ui.ctx(), id);
        }

        let Some(session) = &self.session else {
            let localization = self.localization.clone();
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.4);
                ui.label(localization.text(MessageId::LibraryNoPhotoSelected));
                ui.add_space(8.0);
                if ui
                    .button(localization.text(MessageId::LibraryBackToGridButton))
                    .clicked()
                {
                    self.loupe_active = false;
                }
            });
            return;
        };

        let (geometry, _) = self.shown_geometry();
        let shown = Shown {
            geometry,
            mask: None,
            is_unedited: false,
        };

        // The zoom buttons would cover the bar below otherwise.
        let area = whole.with_max_y(whole.bottom() - BAR_HEIGHT);
        if self.ui_opening_photo(ui, area) {
            self.ui_loupe_bar(ui, whole, None);
            return;
        }
        if self.shows_camera_jpeg() {
            let clicked = self.ui_camera_jpeg(ui, area);
            self.ui_canvas_note(ui, area);
            self.ui_loupe_bar(ui, whole, clicked);
            return;
        }
        let photo_size = session.photo_size();
        let image_size = geometry.output_size(photo_size);
        let enlarged_size = session.enlarged(image_size);
        let ctx = ui.ctx().clone();
        let enlargement = session.graph().enlargement;
        self.canvas
            .set_enlargement(enlargement, &ctx, area, image_size);
        let mut result = Ok(());

        let mut has_preview = true;
        let clicked = ui
            .scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                self.canvas.ui(ui, image_size, |view| {
                    let frame;
                    (frame, result) =
                        self.preview
                            .update(&ctx, &self.renderer, session, view, shown);
                    has_preview = frame.is_some() || result.is_err();
                    frame
                })
            })
            .inner;
        if let Err(e) = result {
            self.show_message_error(MessageId::ErrorPreviewUpdate, &*e);
        }

        let drawn = self.canvas.image_rect(area, image_size);
        if !has_preview {
            self.paint_until_preview(ui, area, drawn);
        }
        let map = ScreenMap::new(drawn, &geometry, photo_size);
        self.paint_focus_points(ui, area, &map);

        // Navigation bar at the bottom.
        self.ui_loupe_bar(ui, whole, clicked);
        self.canvas
            .ui_zoom_localized(ui, &self.localization, area, enlarged_size);
        paint_enlarging(ui, area, &self.preview, &self.localization);
    }

    /// Render the navigation bar at the bottom of the loupe view.
    fn ui_loupe_bar(&mut self, ui: &mut egui::Ui, area: egui::Rect, clicked: Option<egui::Pos2>) {
        // Clicking the photo advances to the next one.
        if clicked.is_some() {
            self.loupe_step(ui.ctx(), 1);
        }

        let bar = egui::Rect::from_min_max(
            egui::pos2(area.left(), area.bottom() - BAR_HEIGHT),
            area.right_bottom(),
        );
        ui.painter()
            .rect_filled(bar, 0.0, ui.visuals().window_fill().gamma_multiply(0.85));

        ui.scope_builder(egui::UiBuilder::new().max_rect(bar.shrink(4.0)), |ui| {
            ui.horizontal(|ui| {
                let back = self.localization.text(MessageId::LibraryBackToGrid);
                if ui
                    .button(self.localization.text(MessageId::LibraryGrid))
                    .on_hover_text(back)
                    .clicked()
                {
                    self.show_library_as(ui.ctx(), LibraryMode::Grid);
                }
                ui.separator();
                for (name, help, distance) in [
                    ("⏴", MessageId::LibraryPreviousPhoto, -1),
                    ("⏵", MessageId::LibraryNextPhoto, 1),
                ] {
                    let help = self.localization.text(help);
                    if ui.button(name).on_hover_text(help).clicked() {
                        self.loupe_step(ui.ctx(), distance);
                    }
                }
                ui.separator();

                // Position indicator.
                if let Some(current) = self.library.selection.current
                    && let Some(pos) = self.library.photos.iter().position(|id| *id == current)
                {
                    let args = MessageArgs::new()
                        .with("position", pos + 1)
                        .with("total", self.library.photos.len());
                    ui.weak(
                        self.localization
                            .format(MessageId::LibraryPositionOf, &args),
                    );
                }
                ui.separator();
                self.ui_focus_points_button(ui, true);
                self.ui_camera_jpeg_button(ui, true);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let current = self.library.selection.current;
                    let image = current.and_then(|id| self.library.library.image(id));
                    if let Some(image) = image.cloned() {
                        self.ui_photo_marks(ui, &image);
                    }
                });
            });
        });
    }

    /// Move to the next or previous photo in loupe view.
    pub(super) fn loupe_step(&mut self, ctx: &egui::Context, direction: isize) {
        let current = self.library.selection.current;
        if let Some(id) = self.library.neighbor(current, direction) {
            self.library.select_photo(id);
            self.open_from_library(ctx, id);
        }
    }

    /// Show the photos of the Library in another way. Does nothing without a selected photo,
    /// except for the grid.
    pub(crate) fn show_library_as(&mut self, ctx: &egui::Context, mode: LibraryMode) {
        let is_shown = match mode {
            LibraryMode::Grid => !self.loupe_active && !self.compare_active,
            LibraryMode::Loupe => self.loupe_active,
            LibraryMode::Compare => self.compare_active,
        };
        let current = self.library.selection.current;
        if is_shown || (current.is_none() && mode != LibraryMode::Grid) {
            return;
        }
        if mode != LibraryMode::Grid && current.is_some_and(|id| self.library.is_video(id)) {
            self.show_message(MessageId::LibraryNotForVideos, &MessageArgs::new());
            return;
        }
        if mode == LibraryMode::Compare
            && current.is_some_and(|id| self.library.shared.is_awaited(id))
        {
            self.show_needs_original();
            return;
        }
        self.loupe_active = false;
        self.compare_active = false;
        self.compare_session = None;
        self.compare_photo_id = None;
        self.compare_loading = false;
        match (mode, current) {
            (LibraryMode::Loupe, Some(id)) => {
                self.loupe_active = true;
                self.open_from_library(ctx, id);
            }
            (LibraryMode::Compare, Some(id)) => self.start_comparing(ctx, id),
            _ => {}
        }
    }

    /// The selected photo becomes the reference (left) and the next photo becomes the candidate
    /// (right).
    fn start_comparing(&mut self, ctx: &egui::Context, reference_id: ImageId) {
        self.compare_active = true;

        // Load the reference photo into the main session.
        self.open_from_library(ctx, reference_id);

        // Load the next photo as the candidate.
        if let Some(candidate_id) = self.library.neighbor(Some(reference_id), 1)
            && candidate_id != reference_id
        {
            self.compare_open(ctx, candidate_id);
        }

        // Reset zoom sync state.
        self.compare_last_left_view = self.canvas.view();
        self.compare_last_right_view = self.compare_canvas.view();
    }
}
