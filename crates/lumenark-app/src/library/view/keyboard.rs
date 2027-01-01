//! What keyboard shortcuts do in the library.

use eframe::egui;
use lumenark_core::{ColorLabel, Flag, ImageId};

use crate::app::LumenarkApp;
use crate::library::view::LibraryMode;

impl LumenarkApp {
    pub(crate) fn handle_library_shortcuts(&mut self, ctx: &egui::Context) {
        use crate::shortcuts::ShortcutAction;

        let shortcuts = self.settings.shortcuts.clone();
        let none = egui::Modifiers::NONE;
        let pressed = |modifiers, key| ctx.input_mut(|i| i.consume_key(modifiers, key));

        if let Some(view) = &mut self.import.view {
            // Escape closes the list of a combo box first.
            if !egui::Popup::is_any_open(ctx) && pressed(none, egui::Key::Escape) {
                // The comparison closes first, which goes back to all photos.
                self.next_photos.clear();
                // The next press closes an open stack.
                if view.review.take().is_none()
                    && view.new_review.take().is_none()
                    && view.large.take().is_none()
                    && !view.photos.close_stack()
                {
                    self.import.view = None;
                }
            } else if shortcuts.consume(ShortcutAction::SelectAll, ctx) {
                view.photos.select_visible(true);
            }
            return;
        }

        if self.similar.review.is_some() {
            self.handle_similar_shortcuts(ctx);
            return;
        }

        self.handle_undo_shortcuts(ctx);

        for (mode, action) in [
            (LibraryMode::Grid, ShortcutAction::ShowGrid),
            (LibraryMode::Loupe, ShortcutAction::ShowLoupe),
            (LibraryMode::Compare, ShortcutAction::ComparePhotos),
        ] {
            if shortcuts.consume(action, ctx) {
                self.show_library_as(ctx, mode);
                return;
            }
        }
        if shortcuts.consume(ShortcutAction::CopyAdjustments, ctx) {
            self.copy_adjustments(ctx);
        } else if shortcuts.consume(ShortcutAction::PasteAdjustments, ctx) {
            let ids = self.library.with_originals(self.library.selected());
            if !ids.is_empty() {
                self.paste_adjustments_to(ctx, &ids);
            }
        }

        // Compare view has its own navigation.
        if self.compare_active {
            if pressed(none, egui::Key::Escape) {
                self.show_library_as(ctx, LibraryMode::Grid);
                return;
            }
            if pressed(none, egui::Key::ArrowLeft) {
                self.compare_step(ctx, -1);
                return;
            }
            if pressed(none, egui::Key::ArrowRight) {
                self.compare_step(ctx, 1);
                return;
            }
            // Pick/reject flags work on the candidate.
            if let Some(id) = self.compare_photo_id {
                self.handle_mark_shortcuts(ctx, &[id]);
            }
            return;
        }

        // Loupe view has its own navigation.
        if self.loupe_active {
            if pressed(none, egui::Key::Escape) {
                self.loupe_active = false;
                return;
            }
            if pressed(none, egui::Key::ArrowLeft) {
                self.loupe_step(ctx, -1);
                return;
            }
            if pressed(none, egui::Key::ArrowRight) {
                self.loupe_step(ctx, 1);
                return;
            }
            // Pick/reject flags work in loupe mode.
            if let Some(id) = self.library.selection.current {
                self.handle_mark_shortcuts(ctx, &[id]);
            }
            return;
        }

        if shortcuts.consume(ShortcutAction::SelectAll, ctx) {
            self.library.selection.ids = self.library.visible.iter().copied().collect();
        }
        // Grid navigation with arrow keys (not customizable — spatial navigation).
        let columns = self.library.columns as isize;
        for (key, distance) in [
            (egui::Key::ArrowLeft, -1),
            (egui::Key::ArrowRight, 1),
            (egui::Key::ArrowUp, -columns),
            (egui::Key::ArrowDown, columns),
        ] {
            if pressed(none, key) {
                self.library.move_selection(distance);
            }
        }

        let ids = self.library.selected();
        if ids.is_empty() {
            return;
        }
        self.handle_mark_shortcuts(ctx, &ids);
        if shortcuts.consume(ShortcutAction::Delete, ctx) {
            self.library.photos_to_remove.clone_from(&ids);
        }
        if shortcuts.consume(ShortcutAction::OpenPhoto, ctx)
            && let Some(id) = self.library.selection.current.or(ids.first().copied())
        {
            self.open_or_play(ctx, id);
        }
    }

    /// Rate photos with number keys, and flag them.
    pub(crate) fn handle_mark_shortcuts(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        use crate::shortcuts::ShortcutAction;

        let shortcuts = self.settings.shortcuts.clone();

        for (rating, action) in [
            (0, ShortcutAction::Rating0),
            (1, ShortcutAction::Rating1),
            (2, ShortcutAction::Rating2),
            (3, ShortcutAction::Rating3),
            (4, ShortcutAction::Rating4),
            (5, ShortcutAction::Rating5),
        ] {
            if shortcuts.consume(action, ctx) {
                self.change_library(|library, catalog| library.set_rating(catalog, ids, rating));
            }
        }
        for (action, label) in [
            (ShortcutAction::LabelRed, ColorLabel::Red),
            (ShortcutAction::LabelOrange, ColorLabel::Orange),
            (ShortcutAction::LabelYellow, ColorLabel::Yellow),
            (ShortcutAction::LabelGreen, ColorLabel::Green),
            (ShortcutAction::LabelBlue, ColorLabel::Blue),
            (ShortcutAction::LabelPurple, ColorLabel::Purple),
            (ShortcutAction::LabelMagenta, ColorLabel::Magenta),
        ] {
            if shortcuts.consume(action, ctx) {
                // The same key again removes the label.
                let has_label = |id: &ImageId| {
                    let image = self.library.library.image(*id);
                    image.is_some_and(|image| image.label == Some(label))
                };
                let label = (!ids.iter().all(has_label)).then_some(label);
                self.change_library(|library, catalog| library.set_label(catalog, ids, label));
            }
        }
        for (action, flag) in [
            (ShortcutAction::FlagPick, Flag::Pick),
            (ShortcutAction::FlagReject, Flag::Reject),
            (ShortcutAction::FlagNone, Flag::None),
        ] {
            if shortcuts.consume(action, ctx) {
                self.change_library(|library, catalog| library.set_flag(catalog, ids, flag));
            }
        }
    }
}
