//! The page of the settings where the user changes keyboard shortcuts.

use std::path::{Path, PathBuf};

use eframe::egui;

use crate::app::LumenarkApp;
use crate::shortcuts::{Context, KeyBinding, ShortcutAction, Shortcuts};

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

    /// Whether the action contains the text, by its name or its key.
    fn is_found(&self, shortcuts: &Shortcuts, action: ShortcutAction) -> bool {
        let search = self.search.trim().to_lowercase();
        let key = shortcuts.get(action).map(|binding| binding.format());
        action.name().to_lowercase().contains(&search)
            || action.category().to_lowercase().contains(&search)
            || key.is_some_and(|key| key.to_lowercase() == search)
    }

    /// Render the line for one action.
    fn ui_action(
        &self,
        ui: &mut egui::Ui,
        shortcuts: &Shortcuts,
        action: ShortcutAction,
    ) -> Option<Change> {
        let mut change = None;
        // The same width in all categories.
        ui.horizontal(|ui| {
            ui.set_min_width(200.0);
            ui.label(action.name());
        });
        ui.weak(match action.context() {
            Context::Everywhere => "",
            Context::Library => "in Library",
            Context::Develop => "in Develop",
        });
        if self.listening == Some(action) {
            ui.horizontal(|ui| {
                ui.colored_label(ui.visuals().warn_fg_color, "Press a key…");
                if ui.button("No key").clicked() {
                    change = Some(Change::Set(action, None));
                }
                if ui.button("Cancel").on_hover_text("Esc").clicked() {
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
            let text = binding.map_or_else(|| "None".to_string(), |binding| binding.format());
            let mut text = egui::RichText::new(text);
            if !conflicts.is_empty() {
                text = text.color(ui.visuals().error_fg_color);
            } else if shortcuts.is_customized(action) {
                text = text.strong();
            }
            let hint = if conflicts.is_empty() {
                "Click to choose another key".to_string()
            } else {
                format!("Also used for {}", names(&conflicts))
            };
            let button = egui::Button::new(text).min_size(egui::vec2(90.0, 0.0));
            if ui.add(button).on_hover_text(hint).clicked() {
                change = Some(Change::Listen(action));
            }
            if shortcuts.is_customized(action) && ui.small_button("Reset").clicked() {
                change = Some(Change::Reset(action));
            }
        });
        ui.end_row();
        change
    }

    /// Ask what to do with a key that is used already.
    fn ui_conflict(&self, ui: &mut egui::Ui, shortcuts: &Shortcuts) -> Option<Change> {
        let (action, binding) = self.conflict?;
        let mut change = None;
        egui::Frame::group(ui.style()).show(ui, |ui| {
            let others = names(&shortcuts.conflicts(&binding, action));
            let text = format!("{} is already used for {others}.", binding.format());
            ui.colored_label(ui.visuals().warn_fg_color, text);
            ui.horizontal(|ui| {
                let hint = format!("Then there is no key for {others}");
                let text = format!("Use it for “{}”", action.name());
                if ui.button(text).on_hover_text(hint).clicked() {
                    change = Some(Change::Take(action, binding));
                }
                if ui.button("Choose another key").clicked() {
                    change = Some(Change::Listen(action));
                }
                if ui.button("Cancel").clicked() {
                    change = Some(Change::Cancel);
                }
            });
        });
        change
    }

    /// Render the page. Returns what the user chose.
    fn ui(&mut self, ui: &mut egui::Ui, shortcuts: &Shortcuts) -> Option<Change> {
        let mut change = self.pressed_key(ui);
        ui.horizontal(|ui| {
            let search = egui::TextEdit::singleline(&mut self.search);
            ui.add(search.hint_text("Search").desired_width(160.0));
            if ui.button("Reset all").clicked() {
                change = Some(Change::ResetAll);
            }
            if ui.button("Import…").clicked() {
                change = Some(Change::Import);
            }
            let hint = "Save the shortcuts as a file for another computer";
            if ui.button("Export…").on_hover_text(hint).clicked() {
                change = Some(Change::Export);
            }
        });
        ui.weak("The same key can do different things in Library and in Develop.");
        change = self.ui_conflict(ui, shortcuts).or(change);
        let mut is_empty = true;
        for category in ShortcutAction::CATEGORIES {
            let actions = ShortcutAction::ALL.iter().copied();
            let mut actions = actions
                .filter(|action| action.category() == category)
                .filter(|action| self.is_found(shortcuts, *action))
                .peekable();
            if actions.peek().is_none() {
                continue;
            }
            is_empty = false;
            ui.add_space(8.0);
            ui.strong(category);
            egui::Grid::new(("shortcuts", category))
                .num_columns(3)
                .min_col_width(60.0)
                .spacing(egui::vec2(12.0, 4.0))
                .show(ui, |ui| {
                    for action in actions {
                        change = self.ui_action(ui, shortcuts, action).or(change.take());
                    }
                });
        }
        if is_empty {
            ui.add_space(8.0);
            ui.weak("Nothing found");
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

fn names(actions: &[ShortcutAction]) -> String {
    let names = actions.iter().map(|action| format!("“{}”", action.name()));
    names.collect::<Vec<_>>().join(" and ")
}

fn read_file(path: &Path) -> std::io::Result<Shortcuts> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

fn write_file(path: &Path, shortcuts: &Shortcuts) -> std::io::Result<()> {
    std::fs::write(path, serde_json::to_vec_pretty(shortcuts)?)
}

fn choose_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Keyboard shortcuts", &[FILE_EXTENSION])
        .pick_file()
}

fn choose_new_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Keyboard shortcuts", &[FILE_EXTENSION])
        .set_file_name(format!("Lumenark shortcuts.{FILE_EXTENSION}"))
        .save_file()
}

impl LumenarkApp {
    /// Render the page with all shortcuts.
    pub(crate) fn ui_shortcuts(&mut self, ui: &mut egui::Ui) {
        let editor = &mut self.settings_window.shortcuts;
        if let Some(change) = editor.ui(ui, &self.settings.shortcuts) {
            editor.cancel();
            self.change_shortcuts(change);
        }
    }

    fn change_shortcuts(&mut self, change: Change) {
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
                let Some(path) = choose_new_file() else {
                    return;
                };
                match write_file(&path, shortcuts) {
                    Ok(()) => self.show_status(format!("Exported to {}", path.display())),
                    Err(e) => self.show_error("Failed to export the shortcuts", &e),
                }
            }
            Change::Import => {
                let Some(path) = choose_file() else { return };
                match read_file(&path) {
                    Ok(imported) => {
                        *shortcuts = imported;
                        self.show_status("Imported the shortcuts");
                    }
                    Err(e) => self.show_error("Failed to import the shortcuts", &e),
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
}
