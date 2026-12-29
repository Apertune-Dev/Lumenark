//! The page of the settings where the user changes keyboard shortcuts.

use std::path::{Path, PathBuf};

use eframe::egui;

use crate::app::LumenarkApp;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::shortcuts::{Context, KeyBinding, ShortcutAction, ShortcutCategory, Shortcuts};

const FILE_EXTENSION: &str = "json";

#[derive(Default)]
pub(crate) struct ShortcutEditor {
    search: String,
    /// The next key is for this action.
    listening: Option<ShortcutAction>,
    /// A key that other actions use already.
    conflict: Option<(ShortcutAction, KeyBinding)>,
}

enum Change {
    Listen(ShortcutAction),
    Set(ShortcutAction, Option<KeyBinding>),
    /// Also remove the key from other actions.
    Take(ShortcutAction, KeyBinding),
    Reset(ShortcutAction),
    ResetAll,
    Cancel,
    Export,
    Import,
}

impl ShortcutEditor {
    /// Whether keys must not do anything else.
    pub fn is_listening(&self) -> bool {
        self.listening.is_some()
    }

    pub fn cancel(&mut self) {
        self.listening = None;
        self.conflict = None;
    }

    /// Whether the action contains the text, by its legacy English name or key.
    /// This compatibility path is retained for callers that have not migrated.
    fn is_found(&self, shortcuts: &Shortcuts, action: ShortcutAction) -> bool {
        let key = shortcuts.get(action).map(|binding| binding.format());
        matches_search(
            &self.search,
            key.as_deref(),
            action.name(),
            action.category(),
            action.name(),
            action.category(),
        )
    }

    /// Search both the original English labels and the active localized labels.
    /// Key matching remains an exact, case-insensitive whole-key comparison.
    fn is_found_localized(
        &self,
        shortcuts: &Shortcuts,
        action: ShortcutAction,
        localization: &Localizer,
    ) -> bool {
        if self.is_found(shortcuts, action) {
            return true;
        }
        let localized_name = action.label(localization);
        let localized_category = action.category_label(localization);
        // English and the key were already checked by the compatibility path.
        matches_search(
            &self.search,
            None,
            "",
            "",
            &localized_name,
            &localized_category,
        )
    }

    /// Render the line for one action.
    fn ui_action(
        &self,
        ui: &mut egui::Ui,
        shortcuts: &Shortcuts,
        action: ShortcutAction,
        localization: &Localizer,
    ) -> Option<Change> {
        let mut change = None;
        // The same width in all categories.
        ui.horizontal(|ui| {
            ui.set_min_width(200.0);
            ui.label(action.label(localization));
        });
        ui.weak(context_label(action.context(), localization));
        if self.listening == Some(action) {
            ui.horizontal(|ui| {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    localization.text(MessageId::ShortcutPressKey),
                );
                if ui
                    .button(localization.text(MessageId::ShortcutNoKey))
                    .clicked()
                {
                    change = Some(Change::Set(action, None));
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    // Esc is a technical key token, not translated prose.
                    .on_hover_text("Esc")
                    .clicked()
                {
                    change = Some(Change::Cancel);
                }
            });
            ui.end_row();
            return change;
        }
        let binding = shortcuts.get(action);
        let conflicts = binding.map(|binding| shortcuts.conflicts(&binding, action));
        let conflicts = conflicts.unwrap_or_default();
        ui.horizontal(|ui| {
            let text = binding.map_or_else(
                || localization.text(MessageId::ShortcutNoBinding),
                |binding| binding.format(),
            );
            let mut text = egui::RichText::new(text);
            if !conflicts.is_empty() {
                text = text.color(ui.visuals().error_fg_color);
            } else if shortcuts.is_customized(action) {
                text = text.strong();
            }
            let hint = if conflicts.is_empty() {
                localization.text(MessageId::ShortcutChooseKeyHint)
            } else {
                let names = render_action_list(localization, &conflicts);
                let args = MessageArgs::new().with("names", names.as_str());
                localization.format(MessageId::ShortcutConflictAlsoUsed, &args)
            };
            let button = egui::Button::new(text).min_size(egui::vec2(90.0, 0.0));
            if ui.add(button).on_hover_text(hint).clicked() {
                change = Some(Change::Listen(action));
            }
            if shortcuts.is_customized(action)
                && ui
                    .small_button(localization.text(MessageId::ActionReset))
                    .clicked()
            {
                change = Some(Change::Reset(action));
            }
        });
        ui.end_row();
        change
    }

    /// Ask what to do with a key that is used already.
    fn ui_conflict(
        &self,
        ui: &mut egui::Ui,
        shortcuts: &Shortcuts,
        localization: &Localizer,
    ) -> Option<Change> {
        let (action, binding) = self.conflict?;
        let mut change = None;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            let others = render_action_list(localization, &shortcuts.conflicts(&binding, action));
            let binding_text = binding.format();
            let args = MessageArgs::new()
                .with("binding", binding_text.as_str())
                .with("names", others.as_str());
            let text = localization.format(MessageId::ShortcutConflictDescription, &args);
            ui.colored_label(ui.visuals().warn_fg_color, text);
            ui.horizontal(|ui| {
                let args = MessageArgs::new().with("names", others.as_str());
                let hint = localization.format(MessageId::ShortcutConflictTakeHint, &args);
                let action_name = action.label(localization);
                let args = MessageArgs::new().with("action", action_name.as_str());
                let text = localization.format(MessageId::ShortcutConflictTake, &args);
                if ui.button(text).on_hover_text(hint).clicked() {
                    change = Some(Change::Take(action, binding));
                }
                if ui
                    .button(localization.text(MessageId::ShortcutChooseAnotherKey))
                    .clicked()
                {
                    change = Some(Change::Listen(action));
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    .clicked()
                {
                    change = Some(Change::Cancel);
                }
            });
        });
        change
    }

    /// Render the page. Returns what the user chose.
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        shortcuts: &Shortcuts,
        localization: &Localizer,
    ) -> Option<Change> {
        let mut change = self.pressed_key(ui);
        ui.horizontal(|ui| {
            let search = egui::TextEdit::singleline(&mut self.search);
            ui.add(
                search
                    .hint_text(localization.text(MessageId::ShortcutSearch))
                    .desired_width(160.0),
            );
            if ui
                .button(localization.text(MessageId::ShortcutResetAll))
                .clicked()
            {
                change = Some(Change::ResetAll);
            }
            if ui
                .button(localization.text(MessageId::ActionImport))
                .clicked()
            {
                change = Some(Change::Import);
            }
            let hint = localization.text(MessageId::ShortcutExportHint);
            if ui
                .button(localization.text(MessageId::ActionExport))
                .on_hover_text(hint)
                .clicked()
            {
                change = Some(Change::Export);
            }
        });
        ui.weak(localization.text(MessageId::ShortcutSameKeyHint));
        change = self.ui_conflict(ui, shortcuts, localization).or(change);
        let mut is_empty = true;
        for category in ShortcutCategory::ALL {
            let actions = ShortcutAction::ALL.iter().copied();
            let mut actions = actions
                .filter(|action| action.category_id() == category)
                .filter(|action| self.is_found_localized(shortcuts, *action, localization))
                .peekable();
            if actions.peek().is_none() {
                continue;
            }
            is_empty = false;
            ui.add_space(8.0);
            ui.strong(category.label(localization));
            // Keep the exact legacy English grid salt, never the translated label.
            egui::Grid::new(("shortcuts", category.legacy_name()))
                .num_columns(3)
                .min_col_width(60.0)
                .spacing(egui::vec2(12.0, 4.0))
                .show(ui, |ui| {
                    for action in actions {
                        change = self
                            .ui_action(ui, shortcuts, action, localization)
                            .or(change.take());
                    }
                });
        }
        if is_empty {
            ui.add_space(8.0);
            ui.weak(localization.text(MessageId::ShortcutNothingFound));
        }
        change
    }

    /// The key that was pressed for the action that waits for one.
    fn pressed_key(&self, ui: &egui::Ui) -> Option<Change> {
        let action = self.listening?;
        let binding = ui.input(|i| i.events.iter().find_map(KeyBinding::from_event))?;
        if binding == KeyBinding::new(egui::Key::Escape) {
            return Some(Change::Cancel);
        }
        Some(Change::Set(action, Some(binding)))
    }
}

fn context_label(context: Context, localization: &Localizer) -> String {
    let args = MessageArgs::new().with("context", context.key());
    localization.format(MessageId::ShortcutContext, &args)
}

/// Match the original English labels and the localized labels independently.
/// The formatted key remains a technical token and is matched only as a whole.
fn matches_search(
    search: &str,
    key: Option<&str>,
    english_name: &str,
    english_category: &str,
    localized_name: &str,
    localized_category: &str,
) -> bool {
    let search = search.trim().to_lowercase();
    let key_matches = key.is_some_and(|key| key.to_lowercase() == search);
    key_matches
        || english_name.to_lowercase().contains(&search)
        || english_category.to_lowercase().contains(&search)
        || localized_name.to_lowercase().contains(&search)
        || localized_category.to_lowercase().contains(&search)
}

/// Render a conflict list from stable actions at display time.
///
/// Every conjunction and punctuation mark belongs to a complete Fluent
/// message. The recursive `rest` value is freshly rendered for this call and
/// is never cached; Rust never joins translated fragments with `and`.
fn render_action_list(localization: &Localizer, actions: &[ShortcutAction]) -> String {
    match actions {
        [] => String::new(),
        [action] => {
            let name = action.label(localization);
            let args = MessageArgs::new().with("name", name.as_str());
            localization.format(MessageId::ShortcutListOne, &args)
        }
        [first, second] => {
            let first = first.label(localization);
            let second = second.label(localization);
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("second", second.as_str());
            localization.format(MessageId::ShortcutListTwo, &args)
        }
        [first, rest @ ..] => {
            let first = first.label(localization);
            let rest = render_action_list(localization, rest);
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("rest", rest.as_str());
            localization.format(MessageId::ShortcutListMany, &args)
        }
    }
}

fn read_file(path: &Path) -> std::io::Result<Shortcuts> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

fn write_file(path: &Path, shortcuts: &Shortcuts) -> std::io::Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(shortcuts)?)
}

fn choose_file(localization: &Localizer) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::ShortcutFileFilter),
            &[FILE_EXTENSION],
        )
        .pick_file()
}

fn choose_new_file(localization: &Localizer) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::ShortcutFileFilter),
            &[FILE_EXTENSION],
        )
        // The default filename is a file value and remains byte-identical.
        .set_file_name(format!("Lumenark shortcuts.{FILE_EXTENSION}"))
        .save_file()
}

impl LumenarkApp {
    /// Render the page with all shortcuts.
    pub(crate) fn ui_shortcuts(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let editor = &mut self.settings_window.shortcuts;
        if let Some(change) = editor.ui(ui, &self.settings.shortcuts, &localization) {
            editor.cancel();
            self.change_shortcuts(change);
        }
    }

    fn change_shortcuts(&mut self, change: Change) {
        let localization = self.localization.clone();
        let editor = &mut self.settings_window.shortcuts;
        let shortcuts = &mut self.settings.shortcuts;
        match change {
            Change::Listen(action) => editor.listening = Some(action),
            Change::Set(action, Some(binding))
                if !shortcuts.conflicts(&binding, action).is_empty() =>
            {
                editor.conflict = Some((action, binding));
            }
            Change::Set(action, binding) => shortcuts.set(action, binding),
            Change::Take(action, binding) => shortcuts.take(action, binding),
            Change::Reset(action) => shortcuts.reset(action),
            Change::ResetAll => shortcuts.reset_all(),
            Change::Cancel => {}
            Change::Export => {
                let Some(path) = choose_new_file(&localization) else {
                    return;
                };
                match write_file(&path, shortcuts) {
                    Ok(()) => {
                        let path = path.display().to_string();
                        let args = MessageArgs::new().with("path", path.as_str());
                        self.show_message(MessageId::StatusShortcutsExported, &args);
                    }
                    Err(e) => self.show_message_error(MessageId::ErrorShortcutsExport, &e),
                }
            }
            Change::Import => {
                let Some(path) = choose_file(&localization) else {
                    return;
                };
                match read_file(&path) {
                    Ok(imported) => {
                        *shortcuts = imported;
                        self.show_message(MessageId::StatusShortcutsImported, &MessageArgs::new());
                    }
                    Err(e) => self.show_message_error(MessageId::ErrorShortcutsImport, &e),
                }
            }
        }
        // Keys do not release the mouse, which is when settings are saved otherwise.
        self.save_settings();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_export_and_import() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("shortcuts.json");
        let mut shortcuts = Shortcuts::default();
        shortcuts.set(ShortcutAction::ToolCrop, None);
        write_file(&path, &shortcuts).unwrap();
        let read = read_file(&path).unwrap();
        assert_eq!(read.get(ShortcutAction::ToolCrop), None);
        std::fs::write(&path, "something else").unwrap();
        assert!(read_file(&path).is_err());
    }

    #[test]
    fn test_search() {
        let shortcuts = Shortcuts::default();
        let find = |search: &str| {
            let editor = ShortcutEditor {
                search: search.into(),
                ..ShortcutEditor::default()
            };
            let all = ShortcutAction::ALL.iter().copied();
            all.filter(|action| editor.is_found(&shortcuts, *action))
                .collect::<Vec<_>>()
        };
        assert_eq!(find(" CROP"), [ShortcutAction::ToolCrop]);
        // Keys as well.
        assert_eq!(find("tab"), []);
        assert!(find("v").contains(&ShortcutAction::ToggleLayer));
        assert_eq!(find("").len(), ShortcutAction::ALL.len());
    }

    #[test]
    fn search_keeps_english_and_also_matches_localized_labels() {
        // Token-only values exercise the matcher without creating a translated
        // catalog fixture or claiming any translation review.
        assert!(matches_search(
            "crop",
            None,
            "Crop tool",
            "Tools",
            "action-token",
            "category-token"
        ));
        assert!(matches_search(
            "action-token",
            None,
            "Crop tool",
            "Tools",
            "action-token",
            "category-token"
        ));
        assert!(matches_search(
            "category-token",
            None,
            "Crop tool",
            "Tools",
            "action-token",
            "category-token"
        ));
        assert!(!matches_search(
            "missing",
            None,
            "Crop tool",
            "Tools",
            "action-token",
            "category-token"
        ));
        assert!(matches_search(
            "v",
            Some("V"),
            "Crop tool",
            "Tools",
            "action-token",
            "category-token"
        ));
        assert!(!matches_search(
            "V",
            Some("Ctrl+V"),
            "Crop tool",
            "Tools",
            "action-token",
            "category-token"
        ));
    }

    #[test]
    fn conflict_lists_keep_the_exact_english_order_and_punctuation() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            render_action_list(&localization, &[ShortcutAction::ToolCrop]),
            "“Crop tool”"
        );
        assert_eq!(
            render_action_list(
                &localization,
                &[ShortcutAction::ToolCrop, ShortcutAction::ComparePhotos]
            ),
            "“Crop tool” and “Compare two photos”"
        );
        assert_eq!(
            render_action_list(
                &localization,
                &[
                    ShortcutAction::ToolCrop,
                    ShortcutAction::ComparePhotos,
                    ShortcutAction::Undo,
                ]
            ),
            "“Crop tool” and “Compare two photos” and “Undo”"
        );
    }
}
