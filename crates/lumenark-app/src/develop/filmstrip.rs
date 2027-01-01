//! The photos of the library below the photo that is edited.

use eframe::egui::{
    self, Align2, Color32, FontId, Rect, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use lumenark_core::{ColorLabel, Flag, ImageId};

use crate::app::LumenarkApp;
use crate::library::filter::{ui_label_button_localized, ui_stars};
use crate::library::view::LibraryView;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::shortcuts::ShortcutAction;
use crate::theme;

/// Height of the whole panel: a line of controls, the photos, and a scroll bar.
pub fn height(ctx: &egui::Context) -> f32 {
    theme::sized(ctx, 126.0, 104.0)
}

fn cell_size(ctx: &egui::Context) -> Vec2 {
    let height = theme::sized(ctx, 72.0, 56.0);
    vec2((height * 1.45).round(), height)
}

const GAP: f32 = 6.0;

/// Whether the open photo is another one than before, or at another place because the order of the
/// photos has changed.
fn must_scroll(before: Option<(ImageId, usize)>, now: Option<(ImageId, usize)>) -> bool {
    now.is_some() && before != now
}

impl LumenarkApp {
    /// The photo that is open, or being opened.
    pub(crate) fn current_photo(&self) -> Option<ImageId> {
        self.opening
            .or_else(|| Some(self.session.as_ref()?.image_ref().id))
    }

    /// Position of the current photo in the filmstrip.
    fn filmstrip_position(&self) -> Option<usize> {
        let current = self.current_photo()?;
        self.library.photos.iter().position(|id| *id == current)
    }

    /// Open the next photo, or the previous one if `distance` is negative.
    pub(crate) fn open_neighbor(&mut self, ctx: &egui::Context, distance: isize) {
        let position = match self.filmstrip_position() {
            Some(position) => position.checked_add_signed(distance),
            None => Some(0),
        };
        let next = position.and_then(|position| self.library.photos.get(position));
        if let Some(&id) = next {
            self.open_from_filmstrip(ctx, id);
        }
    }

    fn open_from_filmstrip(&mut self, ctx: &egui::Context, id: ImageId) {
        // The library shows the same photo afterwards.
        self.library.select_photo(id);
        self.open_from_library(ctx, id);
    }

    /// Render information about the photo, and the photos to choose from.
    pub(crate) fn ui_filmstrip(&mut self, ui: &mut egui::Ui) {
        self.reload_library();
        let localization = self.localization.clone();
        let position = self.filmstrip_position();
        self.ui_photo_line(ui, position);

        let cell = cell_size(ui.ctx());
        let count = self.library.photos.len();
        if count == 0 {
            ui.allocate_ui(vec2(ui.available_width(), cell.y), |ui| {
                ui.centered_and_justified(|ui| {
                    ui.weak(localization.text(MessageId::DevelopFilmstripEmpty))
                });
            });
            return;
        }

        let current = self.current_photo().zip(position);
        let has_changed = must_scroll(self.shown_in_filmstrip, current);
        let mut clicked = None;
        let mut shown = Vec::new();
        let step = cell.x + GAP;
        ui.scope(|ui| {
            // The mouse wheel scrolls sideways.
            ui.style_mut().always_scroll_the_only_direction = true;
            egui::ScrollArea::horizontal()
                .auto_shrink(false)
                .show_viewport(ui, |ui, viewport| {
                    ui.set_width(count as f32 * step - GAP);
                    ui.set_height(cell.y);
                    let origin = ui.max_rect().min;
                    let rect_of = |index: usize| {
                        Rect::from_min_size(origin + vec2(index as f32 * step, 0.0), cell)
                    };
                    if has_changed && let Some(position) = position {
                        let center = Some(egui::Align::Center);
                        ui.scroll_to_rect(rect_of(position), center);
                    }
                    let first = (viewport.left() / step).max(0.0) as usize;
                    let last = (viewport.right() / step).ceil().max(0.0) as usize;
                    for index in first..last.min(count) {
                        let id = self.library.photos[index];
                        shown.push(id);
                        let is_current = position == Some(index);
                        if self.library.ui_filmstrip_photo(
                            ui,
                            id,
                            rect_of(index),
                            is_current,
                            &localization,
                        ) {
                            clicked = Some(id);
                        }
                    }
                });
        });
        if current.is_some() {
            self.shown_in_filmstrip = current;
        }
        self.request_thumbnails(ui.ctx(), &shown);
        if let Some(id) = clicked {
            self.open_from_filmstrip(ui.ctx(), id);
        }
    }

    /// Render the name and rating of the photo, and buttons to go to the next one.
    fn ui_photo_line(&mut self, ui: &mut egui::Ui, position: Option<usize>) {
        let localization = self.localization.clone();
        let shortcuts = self.settings.shortcuts.clone();
        let count = self.library.photos.len();
        ui.horizontal(|ui| {
            for (name, help, action, distance) in [
                (
                    "⏴",
                    MessageId::LibraryPreviousPhotoHint,
                    ShortcutAction::PreviousPhoto,
                    -1,
                ),
                (
                    "⏵",
                    MessageId::LibraryNextPhotoHint,
                    ShortcutAction::NextPhoto,
                    1,
                ),
            ] {
                let next = position.map_or(Some(0), |at| at.checked_add_signed(distance));
                let is_enabled = next.is_some_and(|next| next < count);
                let hint = shortcuts.localized_hint(&localization, help, action);
                if ui
                    .add_enabled(is_enabled, egui::Button::new(name))
                    .on_hover_text(hint)
                    .clicked()
                {
                    self.open_neighbor(ui.ctx(), distance);
                }
            }
            if let Some(position) = position {
                // The raw 1-based position and total stay verbatim in their arguments.
                let args = MessageArgs::new()
                    .with("position", position + 1)
                    .with("count", count);
                ui.weak(localization.format(MessageId::DevelopFilmstripPosition, &args));
            }

            let current = self.current_photo();
            let image = current.and_then(|id| self.library.library.image(id));
            let Some(image) = image.cloned() else { return };
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.ui_photo_marks(ui, &image);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    // The filename is a raw stored value and stays verbatim.
                    let text = if image.variant > 0 {
                        let args = MessageArgs::new()
                            .with("name", image.filename.as_str())
                            .with("variant", u64::from(image.variant));
                        localization.format(MessageId::DevelopFilmstripVariant, &args)
                    } else {
                        image.filename.clone()
                    };
                    ui.add(egui::Label::new(egui::RichText::new(text).strong()).truncate());
                    if self.opening.is_none()
                        && let Some(session) = &self.session
                    {
                        let [width, height] = session.size();
                        let is_cropped = !session.graph().geometry.is_neutral();
                        // The raw pixel dimensions stay verbatim in their arguments.
                        let args = MessageArgs::new()
                            .with("cropped", if is_cropped { "cropped" } else { "neutral" })
                            .with("width", u64::from(width))
                            .with("height", u64::from(height));
                        let text = localization.format(MessageId::DevelopFilmstripSize, &args);
                        ui.add(egui::Label::new(egui::RichText::new(text).weak()).truncate());
                    }
                });
            });
        });
    }

    /// Render flag, color label, and rating, from right to left.
    pub(crate) fn ui_photo_marks(&mut self, ui: &mut egui::Ui, image: &lumenark_core::ImageRef) {
        let localization = self.localization.clone();
        let ids = [image.id];
        let shortcuts = self.settings.shortcuts.clone();
        for (flag, name, action) in [
            (
                Flag::Reject,
                MessageId::LibraryFlagReject,
                ShortcutAction::FlagReject,
            ),
            (
                Flag::Pick,
                MessageId::LibraryFlagPick,
                ShortcutAction::FlagPick,
            ),
        ] {
            let is_on = image.flag == flag;
            let label = localization.text(name);
            let hint = shortcuts.localized_hint(&localization, name, action);
            if ui
                .selectable_label(is_on, label)
                .on_hover_text(hint)
                .clicked()
            {
                let flag = if is_on { Flag::None } else { flag };
                self.change_library(|library, catalog| library.set_flag(catalog, &ids, flag));
            }
        }
        ui.separator();
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            for label in ColorLabel::ALL.into_iter().rev() {
                let is_on = image.label == Some(label);
                if ui_label_button_localized(ui, label, is_on, &localization) {
                    let label = (!is_on).then_some(label);
                    self.change_library(|library, catalog| library.set_label(catalog, &ids, label));
                }
            }
        });
        ui.separator();
        // Stars go from left to right.
        let size = vec2(90.0, ui.available_height());
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        let rating = ui
            .allocate_ui_with_layout(size, layout, |ui| ui_stars(ui, image.rating))
            .inner;
        if let Some(rating) = rating {
            self.change_library(|library, catalog| library.set_rating(catalog, &ids, rating));
        }
    }
}

impl LibraryView {
    /// Render one photo of the filmstrip. Returns whether it was clicked.
    fn ui_filmstrip_photo(
        &self,
        ui: &mut egui::Ui,
        id: ImageId,
        rect: Rect,
        is_current: bool,
        localization: &Localizer,
    ) -> bool {
        let Some(image) = self.library.image(id) else {
            return false;
        };
        let response = ui.interact(rect, ui.scope_id().with(id), Sense::click());
        let painter = ui.painter_at(rect);
        let visuals = ui.visuals();
        painter.rect_filled(rect, 3.0, visuals.widgets.inactive.weak_bg_fill);
        self.paint_photo_localized(
            ui,
            &painter,
            id,
            rect.shrink(3.0),
            visuals.weak_text_color(),
            localization,
        );
        if image.rating > 0 {
            let font = FontId::proportional(11.0);
            let text = format!("{} ★", image.rating);
            let galley = painter.layout_no_wrap(text, font, Color32::WHITE);
            let size = galley.size() + vec2(6.0, 2.0);
            let place = Align2::RIGHT_BOTTOM.anchor_size(rect.max - vec2(4.0, 4.0), size);
            painter.rect_filled(place, 2.0, Color32::from_black_alpha(170));
            painter.galley(place.min + vec2(3.0, 1.0), galley, Color32::WHITE);
        }
        if let Some(label) = image.label {
            let bar = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 3.0), rect.max);
            painter.rect_filled(bar, 0.0, crate::library::view::label_color(label));
        }
        let highlight = visuals.selection.bg_fill;
        if is_current {
            let stroke = Stroke::new(2.5_f32, highlight);
            painter.rect_stroke(rect, 3.0, stroke, StrokeKind::Inside);
        } else if response.hovered() {
            let stroke = Stroke::new(1.0_f32, visuals.text_color());
            painter.rect_stroke(rect, 3.0, stroke, StrokeKind::Inside);
        }
        response.on_hover_text(&image.filename).clicked()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::Localizer;

    #[test]
    fn test_scrolling_to_the_open_photo() {
        let [a, b] = [ImageId::new(), ImageId::new()];
        assert!(must_scroll(None, Some((a, 0))));
        assert!(must_scroll(Some((a, 0)), Some((b, 1))));
        // Sorted in another way.
        assert!(must_scroll(Some((a, 0)), Some((a, 900))));
        // The user can look at other photos.
        assert!(!must_scroll(Some((a, 0)), Some((a, 0))));
        assert!(!must_scroll(Some((a, 0)), None));
    }

    #[test]
    fn exact_english_for_the_filmstrip_texts() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.text(MessageId::DevelopFilmstripEmpty),
            "The library shows no photos"
        );
        // The raw position and count stay verbatim in their arguments.
        let args = MessageArgs::new()
            .with("position", 3_usize)
            .with("count", 12_usize);
        assert_eq!(
            localization.format(MessageId::DevelopFilmstripPosition, &args),
            "3 of 12"
        );
        // Large counts keep their previous ungrouped formatting.
        let args = MessageArgs::new()
            .with("position", 45000_usize)
            .with("count", 123456_usize);
        assert_eq!(
            localization.format(MessageId::DevelopFilmstripPosition, &args),
            "45000 of 123456"
        );
        // The raw filename stays verbatim; the copy number is a raw argument.
        let args = MessageArgs::new()
            .with("name", "photo.jpg")
            .with("variant", 2_u64);
        assert_eq!(
            localization.format(MessageId::DevelopFilmstripVariant, &args),
            "photo.jpg, copy 2"
        );
        // The pixel dimensions keep their previous formatting, with and
        // without the cropped note.
        let size = |cropped: &str, width: u64, height: u64| {
            let args = MessageArgs::new()
                .with("cropped", cropped)
                .with("width", width)
                .with("height", height);
            localization.format(MessageId::DevelopFilmstripSize, &args)
        };
        assert_eq!(size("neutral", 6000, 4000), "6000 × 4000");
        assert_eq!(size("cropped", 6000, 4000), "6000 × 4000, cropped");
        assert_eq!(size("neutral", 45000, 30000), "45000 × 30000");
        // Reused hint and flag messages keep their previous text.
        for (id, expected) in [
            (MessageId::LibraryPreviousPhotoHint, "Previous photo"),
            (MessageId::LibraryNextPhotoHint, "Next photo"),
            (MessageId::LibraryFlagPick, "Pick"),
            (MessageId::LibraryFlagReject, "Reject"),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }
}
