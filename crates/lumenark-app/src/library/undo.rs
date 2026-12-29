//! Undo and redo in the Library module.

use std::collections::HashSet;

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::UndoneStep;

use crate::app::LumenarkApp;
use crate::develop::tool_bar::{Icon, tool_button};
use crate::library::sidebar::ui_choose;
use crate::library::view::LibraryView;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::shortcuts::{ShortcutAction, Shortcuts};

/// Something to do with the last change of the library.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Travel {
    Undo,
    Redo,
}

impl Travel {
    /// The stable app-side key for the travel select messages.
    const fn key(self) -> &'static str {
        match self {
            Self::Undo => "undo",
            Self::Redo => "redo",
        }
    }
}

/// An import that is undone if the user agrees.
pub(crate) struct ImportToUndo {
    photos: Vec<ImageId>,
    /// See `note_kind_for_others`.
    note_kind: &'static str,
}

impl LibraryView {
    /// Render the buttons for undo and redo. Returns the one that was clicked.
    pub(crate) fn ui_undo(
        &self,
        ui: &mut egui::Ui,
        shortcuts: &Shortcuts,
        localization: &Localizer,
    ) -> Option<Travel> {
        let mut clicked = None;
        for (travel, icon, name, action, step) in [
            (
                Travel::Undo,
                Icon::Undo,
                MessageId::LibraryUndo,
                ShortcutAction::Undo,
                self.library.kind_of_undo(),
            ),
            (
                Travel::Redo,
                Icon::Redo,
                MessageId::LibraryRedo,
                ShortcutAction::Redo,
                self.library.kind_of_redo(),
            ),
        ] {
            let name = localization.text(name);
            let text = match step {
                Some(step) => {
                    let args = MessageArgs::new()
                        .with("travel", travel.key())
                        .with("step", step.key());
                    localization.format(MessageId::LibraryUndoHint, &args)
                }
                None => {
                    let args = MessageArgs::new().with("travel", travel.key());
                    localization.format(MessageId::LibraryNothingToUndo, &args)
                }
            };
            let hint = hint_with_shortcut(localization, shortcuts, text, action);
            ui.add_enabled_ui(step.is_some(), |ui| {
                let button = tool_button(ui, (icon, &name), false, false);
                let button = button.on_hover_text(&hint).on_disabled_hover_text(hint);
                if button.clicked() {
                    clicked = Some(travel);
                }
            });
        }
        clicked
    }
}

/// A hint with its shortcut key, formatted as one message so a translation can
/// change the order. Like `Shortcuts::localized_hint`, but for a text that
/// already has arguments.
fn hint_with_shortcut(
    localization: &Localizer,
    shortcuts: &Shortcuts,
    text: String,
    action: ShortcutAction,
) -> String {
    match shortcuts.get(action) {
        Some(binding) => {
            let shortcut = binding.format();
            let args = MessageArgs::new()
                .with("action", text.as_str())
                .with("shortcut", shortcut.as_str());
            localization.format(MessageId::ShortcutHint, &args)
        }
        None => text,
    }
}

impl LumenarkApp {
    pub(crate) fn handle_undo_shortcuts(&mut self, ctx: &egui::Context) {
        if self.library.import_to_undo.is_some() {
            return;
        }
        let shortcuts = &self.settings.shortcuts;
        // Extra modifiers are ignored, so the one with Shift comes first.
        if shortcuts.consume(ShortcutAction::Redo, ctx) {
            self.travel_library(Travel::Redo);
        } else if shortcuts.consume(ShortcutAction::Undo, ctx) {
            self.travel_library(Travel::Undo);
        }
    }

    /// Undo or redo the last change of the library. Asks before it undoes an import, because that
    /// could be a mistake that costs much time.
    pub(crate) fn travel_library(&mut self, travel: Travel) {
        if travel == Travel::Undo
            && let Some(photos) = self.library.library.import_to_undo()
            && !photos.is_empty()
        {
            let note_kind = self.note_kind_for_others(&photos);
            self.library.import_to_undo = Some(ImportToUndo { photos, note_kind });
            return;
        }
        self.travel_now(travel);
    }

    /// Ask before an import is undone.
    pub(crate) fn ui_undo_import(&mut self, ctx: &egui::Context) {
        let Some(import) = &self.library.import_to_undo else {
            return;
        };
        let localization = self.localization.clone();
        let [title, text] = undo_import_texts(&localization, import);
        let accept = localization.text(MessageId::LibraryUndoImportConfirm);
        let decline = localization.text(MessageId::LibraryUndoImportDecline);
        let Some(is_confirmed) = ui_choose(ctx, &title, &text, &accept, &decline) else {
            return;
        };
        let import = self.library.import_to_undo.take();
        // Another import could have ended in the meantime.
        let is_same = self.library.library.import_to_undo() == import.map(|import| import.photos);
        if !is_confirmed || !is_same {
            return;
        }
        // They can come back.
        if let Err(e) = self.save_edits() {
            return self.show_service_error(MessageId::ErrorSaveEdits, &e);
        }
        self.travel_now(Travel::Undo);
    }

    fn travel_now(&mut self, travel: Travel) {
        let step = self.change_library(|library, catalog| match travel {
            Travel::Undo => library.undo(catalog),
            Travel::Redo => library.redo(catalog),
        });
        // An error is visible already.
        let Some(step) = step else { return };
        let Some(step) = step else {
            let args = MessageArgs::new().with("travel", travel.key());
            return self.show_message(MessageId::StatusNothingToTravel, &args);
        };

        // It may not exist any more.
        self.library.renamed_node = None;
        if !step.removed.is_empty() {
            self.forget_removed_photos(&step.removed);
        }
        if !step.removed.is_empty() || !step.restored.is_empty() {
            // Other photos of such a step use another file now.
            let others = step.removed.iter().chain(&step.restored);
            let others: HashSet<_> = others.collect();
            let changed = step.changed.iter().filter(|id| !others.contains(id));
            let changed: Vec<_> = changed.copied().collect();
            self.reload_changed_files(&changed);
        }
        if let Some(first) = step.restored.first() {
            self.refresh_catalog_info();
            self.missing_files.check();
            // Show what came back.
            self.library.select_photo(*first);
            self.library.selection.ids = step.restored.iter().copied().collect();
            let visible: HashSet<_> = self.library.visible.iter().collect();
            self.library.selection.ids.retain(|id| visible.contains(id));
        }
        let args = travel_args(travel, &step);
        self.show_message(MessageId::StatusTravel, &args);
    }
}

/// The question before an import is undone, and what happens then.
fn undo_import_texts(localization: &Localizer, import: &ImportToUndo) -> [String; 2] {
    let args = MessageArgs::new().with("count", import.photos.len());
    let title = localization.format(MessageId::LibraryUndoImportQuestion, &args);
    let args = MessageArgs::new().with("note-kind", import.note_kind);
    [
        title,
        localization.format(MessageId::LibraryUndoImportText, &args),
    ]
}

/// The arguments of the undo/redo status, including the stable step descriptor.
fn travel_args(travel: Travel, step: &UndoneStep) -> MessageArgs<'static> {
    let count_kind = match step.changed.len() {
        0 if step.changes_nodes || step.changes_kept => "nodes",
        // Something else changed the same photos since, or deleted them.
        0 => "nothing",
        _ => "count",
    };
    MessageArgs::new()
        .with("verb", travel.key())
        .with("step", step.kind.key())
        .with("count-kind", count_kind)
        .with("count", step.changed.len())
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageId;
    use lumenark_services::LibraryStepKind;

    use super::*;

    #[test]
    fn test_travel_text() {
        let localization = Localizer::bootstrap();
        let step = |count| UndoneStep {
            kind: LibraryStepKind::Rating,
            changed: (0..count).map(|_| ImageId::new()).collect(),
            changes_nodes: false,
            changes_kept: false,
            restored: Vec::new(),
            removed: Vec::new(),
        };
        let text = |travel, count| {
            let args = travel_args(travel, &step(count));
            localization.format(MessageId::StatusTravel, &args)
        };
        assert_eq!(text(Travel::Undo, 1), "Undone: Rating, 1 photo");
        assert_eq!(text(Travel::Redo, 20), "Redone: Rating, 20 photos");
        assert_eq!(
            text(Travel::Undo, 0),
            "Undone: Rating, nothing left to change"
        );
        let step = UndoneStep {
            kind: LibraryStepKind::MoveFolder,
            changes_nodes: true,
            ..step(0)
        };
        let args = travel_args(Travel::Undo, &step);
        assert_eq!(
            localization.format(MessageId::StatusTravel, &args),
            "Undone: Moving a folder"
        );
        let step = UndoneStep {
            changes_nodes: false,
            changes_kept: true,
            ..step
        };
        let args = travel_args(Travel::Undo, &step);
        assert_eq!(
            localization.format(MessageId::StatusTravel, &args),
            "Undone: Moving a folder"
        );
    }

    #[test]
    fn test_question_before_an_import_is_undone() {
        let localization = Localizer::bootstrap();
        let texts = |count, note_kind| {
            let photos = (0..count).map(|_| ImageId::new()).collect();
            undo_import_texts(&localization, &ImportToUndo { photos, note_kind })
        };
        let [title, text] = texts(1, "zero");
        assert_eq!(title, "Undo the import of 1 photo?");
        assert!(text.contains("files stay on disk"));
        assert!(!text.contains("shared project"));
        let [title, text] = texts(20, "told");
        assert_eq!(title, "Undo the import of 20 photos?");
        assert!(text.contains("shared project"));
    }

    #[test]
    fn every_step_kind_has_its_exact_english_name() {
        let localization = Localizer::bootstrap();
        let expected = [
            "Adding to a folder",
            "Removing from a folder",
            "Creating a folder",
            "Creating a smart folder",
            "Creating a project",
            "Project settings",
            "Changing a smart folder",
            "Moving a folder",
            "Renaming a folder",
            "Deleting a folder",
            "Adding a keyword",
            "Creating a keyword",
            "Removing a keyword",
            "Renaming a keyword",
            "Moving a keyword",
            "Merging keywords",
            "Deleting a keyword",
            "Custom field",
            "Metadata template",
            "Removing from the library",
            "Deciding about similar photos",
            "Rating",
            "Label",
            "Flag",
            "Title",
            "Caption",
            "Creator",
            "Copyright",
            "Location",
            "Creator and copyright",
            "Capture time",
            "Capture time offset",
            "Reset capture time",
            "Import",
        ];
        for (kind, expected) in LibraryStepKind::ALL.into_iter().zip(expected) {
            let args = MessageArgs::new()
                .with("travel", Travel::Undo.key())
                .with("step", kind.key());
            assert_eq!(
                localization.format(MessageId::LibraryUndoHint, &args),
                format!("Undo: {expected}"),
                "{}",
                kind.key()
            );
        }
    }
}
