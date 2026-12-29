//! The grid of photos.

use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Vec2, pos2};
use lumenark_core::{Flag, ImageId};

use crate::app::LumenarkApp;
use crate::library::sidebar::ui_drag_label;
use crate::library::view::{
    DraggedPhotos, FOOTER, GridLayout, LibraryView, PhotoAction, REJECT_COLOR, label_color,
    paint_badge, paint_missing_codec, paint_missing_codec_localized, paint_no_preview_text,
    paint_pair_badge, paint_texture, paint_video, photo_count_localized,
};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::thumbnail_textures::ThumbnailFailure;

impl LumenarkApp {
    /// Render the photos.
    pub(super) fn ui_grid(&mut self, ui: &mut egui::Ui) {
        if self.library.visible.is_empty() {
            self.ui_empty_grid(ui);
            return;
        }
        let mut action = None;
        let localization = self.localization.clone();
        let view = &mut self.library;
        let layout = GridLayout::new(ui.available_width(), view.cell_width, view.visible.len());
        view.columns = layout.columns;

        let mut shown = Vec::new();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show_viewport(ui, |ui, viewport| {
                ui.set_height(layout.height());
                ui.set_width(ui.available_width());
                let origin = ui.max_rect().min;
                if std::mem::take(&mut view.scroll_to_current)
                    && let current = view.selection.current
                    && let Some(index) = view.visible.iter().position(|id| Some(*id) == current)
                {
                    ui.scroll_to_rect(layout.rect(origin, index), None);
                }
                for index in layout.shown(viewport) {
                    shown.push(view.visible[index]);
                    view.ui_photo(
                        ui,
                        index,
                        layout.rect(origin, index),
                        &localization,
                        &mut action,
                    );
                }
            });
        self.request_thumbnails(ui.ctx(), &shown);
        ui_dragged_photos(ui.ctx(), &localization);
        if let Some(action) = action {
            self.apply_photo_action(ui.ctx(), action);
        }
    }

    fn ui_empty_grid(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.35);
            if self.catalog.is_none() {
                ui.label(localization.text(MessageId::LibraryNotAvailable));
                ui.add_space(8.0);
                if ui
                    .button(localization.text(MessageId::LibraryOpenPhoto))
                    .clicked()
                {
                    self.open_with_dialog(ui.ctx());
                }
            } else if self.library.filter.is_active()
                || self.library.shows_only_missing
                || self.library.elsewhere.is_some()
            {
                ui.label(localization.text(MessageId::LibraryNoMatch));
            } else if self.library.counts.all > 0 {
                ui.label(localization.text(MessageId::LibraryNoPhotosHere));
            } else {
                ui.heading(localization.text(MessageId::LibraryEmpty));
                ui.add_space(8.0);
                if ui
                    .button(localization.text(MessageId::LibraryImportPhotos))
                    .clicked()
                {
                    self.open_import_view(ui.ctx(), None);
                }
            }
        });
    }
}

impl LibraryView {
    /// Render one photo of the grid.
    fn ui_photo(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        rect: Rect,
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        let id = self.visible[index];
        let Some(image) = self.library.image(id) else {
            return;
        };
        let response = ui.interact(rect, ui.scope_id().with(id), Sense::click_and_drag());
        let is_selected = self.selection.ids.contains(&id);
        let visuals = ui.visuals();
        let painter = ui.painter_at(rect.expand(1.0));

        let highlight = visuals.selection.bg_fill;
        painter.rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
        let area = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - FOOTER));
        let area = area.shrink(4.0);
        let weak = visuals.weak_text_color();
        self.paint_photo_localized(ui, &painter, id, area, weak, localization);

        // Badges on top of the photo.
        let badge = |position, align, text: &str, color| {
            paint_badge(&painter, position, align, text, color);
        };
        match image.flag {
            Flag::Pick => badge(area.min, Align2::LEFT_TOP, "⚑", Color32::WHITE),
            Flag::Reject => badge(area.min, Align2::LEFT_TOP, "✖", REJECT_COLOR),
            Flag::None => {}
        }
        if image.variant > 0 {
            let args = MessageArgs::new().with("variant", u64::from(image.variant));
            let text = localization.format(MessageId::LibraryCopyBadge, &args);
            badge(area.right_top(), Align2::RIGHT_TOP, &text, Color32::WHITE);
        }
        if image.companion.is_some() {
            paint_pair_badge(&painter, area);
        }
        let mut corner = area.right_bottom();
        let new = self.feedback.new_count(id);
        if new > 0 {
            let args = MessageArgs::new().with("count", new);
            let text = localization.format(MessageId::LibraryNewFeedbackBadge, &args);
            let align = Align2::RIGHT_BOTTOM;
            let rect = paint_badge(&painter, corner, align, &text, highlight);
            corner.y = rect.top() - 2.0;
        }
        if self.is_missing(id) {
            let text = localization.text(MessageId::LibraryMissing);
            badge(corner, Align2::RIGHT_BOTTOM, &text, REJECT_COLOR);
        } else if let Some((short, _)) = self.shared.file_note(id) {
            let text = localization.text(short);
            badge(corner, Align2::RIGHT_BOTTOM, &text, Color32::WHITE);
        }

        // The line below the photo.
        let line = rect.bottom() - FOOTER / 2.0;
        let mut right = rect.right() - 8.0;
        if let Some(label) = image.label {
            let dot = Rect::from_center_size(pos2(right - 5.0, line), Vec2::splat(10.0));
            painter.rect_filled(dot, 2.0, label_color(label));
            right -= 16.0;
        }
        if image.rating > 0 {
            let stars = "★".repeat(image.rating.into());
            let font = FontId::proportional(11.0);
            let end = pos2(right, line);
            let color = visuals.text_color();
            right = painter
                .text(end, Align2::RIGHT_CENTER, stars, font, color)
                .left()
                - 6.0;
        }
        let name = Rect::from_min_max(
            pos2(rect.left() + 8.0, rect.bottom() - FOOTER),
            pos2(right, rect.bottom()),
        );
        let start = name.left_center();
        let font = FontId::proportional(12.0);
        ui.painter_at(name.intersect(ui.clip_rect())).text(
            start,
            Align2::LEFT_CENTER,
            &image.filename,
            font,
            weak,
        );
        if is_selected {
            let stroke = egui::Stroke::new(2.0, highlight);
            painter.rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Inside);
        }

        self.handle_photo_input(ui, &response, id, localization, action);
    }

    /// Paint the thumbnail of a photo, as large as it fits.
    ///
    /// Legacy English "No preview" text; callers in the Library migration use
    /// [`Self::paint_photo_localized`]. The signature stays for call sites
    /// outside this increment (the Develop filmstrip).
    pub fn paint_photo(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        id: ImageId,
        area: Rect,
        weak: Color32,
    ) {
        self.paint_photo_with_text(ui, painter, id, area, weak, "No preview", None);
    }

    /// Like [`Self::paint_photo`], with the "No preview" text in the active
    /// catalog.
    pub(crate) fn paint_photo_localized(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        id: ImageId,
        area: Rect,
        weak: Color32,
        localization: &Localizer,
    ) {
        let text = localization.text(MessageId::LibraryNoPreview);
        self.paint_photo_with_text(ui, painter, id, area, weak, &text, Some(localization));
    }

    fn paint_photo_with_text(
        &self,
        ui: &egui::Ui,
        painter: &egui::Painter,
        id: ImageId,
        area: Rect,
        weak: Color32,
        no_preview: &str,
        localization: Option<&Localizer>,
    ) {
        if let Some(texture) = self.thumbnails.get(id) {
            let tint = match self.library.image(id).map(|image| image.flag) {
                Some(Flag::Reject) => Color32::from_gray(90),
                _ => Color32::WHITE,
            };
            paint_texture(painter, texture, area, tint);
        } else if !self.is_video(id) {
            match self.thumbnails.failure(id) {
                Some(ThumbnailFailure::MissingCodec(missing)) => {
                    let hover = ui.scope_id().with((id, "missing_codec"));
                    if let Some(localization) = localization {
                        paint_missing_codec_localized(
                            ui,
                            painter,
                            area,
                            weak,
                            hover,
                            missing,
                            localization,
                        );
                    } else {
                        paint_missing_codec(ui, painter, area, weak, hover, missing);
                    }
                }
                Some(ThumbnailFailure::Failed) => {
                    paint_no_preview_text(painter, area, weak, no_preview);
                }
                None => {}
            }
        }
        if self.is_video(id) {
            paint_video(painter, area, weak);
        }
    }

    /// What opening does, as a message for the active catalog.
    pub(crate) fn open_hint(&self, id: ImageId) -> MessageId {
        if self.is_video(id) {
            MessageId::LibraryOpenHintVideo
        } else if self.shared.is_awaited(id) {
            MessageId::LibraryOpenHintAwaited
        } else {
            MessageId::LibraryOpenHintEdit
        }
    }

    fn handle_photo_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        id: ImageId,
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        if response.double_clicked() {
            self.selection
                .click(&self.visible, id, egui::Modifiers::NONE);
            *action = Some(PhotoAction::Open);
        } else if response.clicked() {
            let modifiers = ui.input(|i| i.modifiers);
            self.selection.click(&self.visible, id, modifiers);
        }
        if response.secondary_clicked() && self.selection.ids.contains(&id) {
            // The menu opens the photo that was clicked, not another selected one.
            self.selection.current = Some(id);
        }
        // Dragging or right-clicking another photo is not about the selected ones.
        if (response.drag_started() || response.secondary_clicked())
            && !self.selection.ids.contains(&id)
        {
            self.selection
                .click(&self.visible, id, egui::Modifiers::NONE);
        }
        if response.drag_started() {
            response.dnd_set_drag_payload(DraggedPhotos(self.selected()));
        }
        response.context_menu(|ui| {
            let ids = self.selected();
            let open = ui.button(localization.text(MessageId::LibraryOpen));
            let hint = localization.text(self.open_hint(id));
            if open.on_hover_text(hint).clicked() {
                *action = Some(PhotoAction::Open);
            }
            if ids.iter().any(|id| !self.is_video(*id)) {
                if ui
                    .button(localization.text(MessageId::LibraryExport))
                    .clicked()
                {
                    *action = Some(PhotoAction::Export);
                }
                self.ui_merge_action(ui, &ids, localization, action);
                let edits = localization.text(MessageId::LibraryEditsMenu);
                ui.menu_button(edits, |ui| self.ui_edit_actions(ui, localization, action));
            }
            let folders = localization.text(MessageId::LibraryFoldersMenu);
            ui.menu_button(folders, |ui| {
                self.ui_folder_choice(ui, &ids, localization, action);
            });
            self.ui_remove_from_folder(ui, localization, action);
            if ui
                .button(localization.text(MessageId::LibraryChangeCaptureTime))
                .clicked()
            {
                *action = Some(PhotoAction::AskForTime);
            }
            self.ui_missing_actions(ui, &ids, localization, action);
            crate::library::sidecar_writer::ui_sidecar_actions(ui, localization, action);
            self.ui_pair_actions(ui, &ids, localization, action);
            if ui
                .button(localization.text(MessageId::LibraryRemoveFromLibrary))
                .clicked()
            {
                *action = Some(PhotoAction::AskToRemove);
            }
            ui.separator();
            let warning = egui::RichText::new(localization.text(MessageId::LibraryDeleteFromDisk))
                .color(ui.visuals().warn_fg_color);
            if ui
                .button(warning)
                .on_hover_text(localization.text(MessageId::LibraryDeleteFromDiskHint))
                .clicked()
            {
                *action = Some(PhotoAction::AskToTrash);
            }
        });
        if let Some(image) = self.library.image(id)
            && !response.context_menu_opened()
        {
            response
                .clone()
                .on_hover_text_at_pointer(image.path.display().to_string());
        }
    }
}

/// Show the number of dragged photos next to the pointer.
fn ui_dragged_photos(ctx: &egui::Context, localization: &Localizer) {
    if let Some(photos) = egui::DragAndDrop::payload::<DraggedPhotos>(ctx) {
        ui_drag_label(ctx, &photo_count_localized(localization, photos.0.len()));
    }
}
