//! Undo and redo in the Library module.

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::UndoneStep;

use crate::app::LumenarkApp;
use crate::develop::tool_bar::{Icon, tool_button};
use crate::library::view::{LibraryView, photo_count};
use crate::shortcuts::{ShortcutAction, Shortcuts};

/// Something to do with the last change of the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Travel {
    Undo,
    Redo,
}

impl LibraryView {
    /// Render the buttons for undo and redo. Returns the one that was clicked.
    pub(crate) fn ui_undo(&self, ui: &mut egui::Ui, shortcuts: &Shortcuts) -> Option<Travel> {
        let mut clicked = None;
        for (travel, icon, name, action, step) in [
            (
                Travel::Undo,
                Icon::Undo,
                "Undo",
                ShortcutAction::Undo,
                self.library.name_of_undo(),
            ),
            (
                Travel::Redo,
                Icon::Redo,
                "Redo",
                ShortcutAction::Redo,
                self.library.name_of_redo(),
            ),
        ] {
            let hint = match step {
                Some(step) => format!("{name}: {step}"),
                None => format!("Nothing to {}", name.to_lowercase()),
            };
            let hint = shortcuts.hint(&hint, action);
            ui.add_enabled_ui(step.is_some(), |ui| {
                let button = tool_button(ui, (icon, name), false, false);
                let button = button.on_hover_text(&hint).on_disabled_hover_text(hint);
                if button.clicked() {
                    clicked = Some(travel);
                }
            });
        }
        clicked
    }
}

impl LumenarkApp {
    pub(crate) fn handle_undo_shortcuts(&mut self, ctx: &egui::Context) {
        let shortcuts = &self.settings.shortcuts;
        // Extra modifiers are ignored, so the one with Shift comes first.
        if shortcuts.consume(ShortcutAction::Redo, ctx) {
            self.travel_library(Travel::Redo);
        } else if shortcuts.consume(ShortcutAction::Undo, ctx) {
            self.travel_library(Travel::Undo);
        }
    }

    /// Undo or redo the last change of the library.
    pub(crate) fn travel_library(&mut self, travel: Travel) {
        let step = self.change_library(|library, catalog| match travel {
            Travel::Undo => library.undo(catalog),
            Travel::Redo => library.redo(catalog),
        });
        // An error is visible already.
        let Some(step) = step else { return };
        let Some(step) = step else {
            let what = if travel == Travel::Undo {
                "undo"
            } else {
                "redo"
            };
            return self.show_status(format!("Nothing to {what} in the library"));
        };

        // It may not exist any more.
        self.library.renamed_node = None;
        if !step.removed.is_empty() {
            self.forget_removed_photos(&step.removed);
        }
        if !step.removed.is_empty() || !step.restored.is_empty() {
            // Other photos of such a step use another file now.
            let is_same = |id: &&ImageId| step.removed.contains(id) || step.restored.contains(id);
            let changed = step.changed.iter().filter(|id| !is_same(id));
            let changed: Vec<_> = changed.copied().collect();
            self.reload_changed_files(&changed);
        }
        if let Some(first) = step.restored.first() {
            self.refresh_catalog_info();
            self.missing_files.check();
            // Show what came back.
            self.library.select_photo(*first);
            self.library.selection.ids = step.restored.iter().copied().collect();
            let visible = &self.library.visible;
            self.library.selection.ids.retain(|id| visible.contains(id));
        }
        self.show_status(travel_text(travel, &step));
    }
}

fn travel_text(travel: Travel, step: &UndoneStep) -> String {
    let verb = match travel {
        Travel::Undo => "Undone",
        Travel::Redo => "Redone",
    };
    let count = match step.changed.len() {
        0 if step.changes_nodes || step.changes_kept => return format!("{verb}: {}", step.name),
        // Something else changed the same photos since, or deleted them.
        0 => "nothing left to change".to_string(),
        count => photo_count(count),
    };
    format!("{verb}: {}, {count}", step.name)
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageId;

    use super::*;

    #[test]
    fn test_travel_text() {
        let step = |count| UndoneStep {
            name: "Rating",
            changed: (0..count).map(|_| ImageId::new()).collect(),
            changes_nodes: false,
            changes_kept: false,
            restored: Vec::new(),
            removed: Vec::new(),
        };
        let text = |travel, count| travel_text(travel, &step(count));
        assert_eq!(text(Travel::Undo, 1), "Undone: Rating, 1 photo");
        assert_eq!(text(Travel::Redo, 20), "Redone: Rating, 20 photos");
        assert_eq!(
            text(Travel::Undo, 0),
            "Undone: Rating, nothing left to change"
        );
        let step = UndoneStep {
            name: "Moving a folder",
            changes_nodes: true,
            ..step(0)
        };
        assert_eq!(travel_text(Travel::Undo, &step), "Undone: Moving a folder");
        let step = UndoneStep {
            changes_nodes: false,
            changes_kept: true,
            ..step
        };
        assert_eq!(travel_text(Travel::Undo, &step), "Undone: Moving a folder");
    }
}
