//! Presets of the Export module: built-in ones, and those that the user saved.

use eframe::egui;
use lumenark_services::{
    ExportFiles, ExportPreset, builtin_presets, find_export_preset, rename_export_preset,
};

use crate::app::LumenarkApp;
use crate::export::view::{format_label, resize_label};
use crate::toggle::ToggleUi;

/// Asks for the name of a preset.
#[derive(Default)]
pub(crate) struct PresetDialog {
    name: String,
    /// The preset to rename. `None` saves the current settings.
    renamed: Option<String>,
    includes_destination: bool,
    is_shown: bool,
}

/// What the user chose in the menu of a preset.
enum PresetAction {
    Apply,
    Update,
    Rename,
    Delete,
}

/// The most important settings of a preset.
fn summary(preset: &ExportPreset) -> String {
    let mut lines = vec![
        format_label(preset.format).to_string(),
        resize_label(preset.resize),
        preset.color_space.name().to_string(),
    ];
    if preset.uses_camera_jpeg {
        lines.push("JPEG of RAW+JPEG pairs".into());
    }
    if preset.enlarges && preset.resize.is_some() {
        lines.push("Smaller photos are enlarged with AI".into());
    }
    let watermark = preset.watermark.as_ref();
    if let Some(watermark) = watermark.and_then(|watermark| watermark.active()) {
        lines.push(format!("Watermark: {}", watermark.text));
    }
    if let Some(destination) = preset.destination() {
        lines.push(format!("Save to: {}", destination.name()));
    }
    if let Some(folder) = &preset.folder {
        lines.push(format!("Folder: {}", folder.display()));
    }
    lines.join("\n")
}

impl LumenarkApp {
    /// Copy the values of a preset into the export settings. Returns whether it exists.
    pub(crate) fn apply_export_preset(&mut self, name: &str) -> bool {
        let Some(preset) = find_export_preset(&self.export_presets, name) else {
            return false;
        };
        let mut preset = preset.clone();
        if let Some(destination) = preset.destination() {
            let folder = preset.folder.take();
            preset.destination = None;
            self.set_export_files(ExportFiles {
                destination,
                folder: folder.or(self.export_files().folder),
            });
        }
        self.settings.apply_export_preset(&preset);
        self.export_state.preset = Some(preset.name);
        true
    }

    /// The current export settings as a preset, with what the photos in the queue use.
    fn current_export_preset(&self, name: String) -> ExportPreset {
        let files = self.export_files();
        let needs_folder = files.destination.needs_folder();
        ExportPreset {
            destination: Some(files.destination),
            folder: files.folder.filter(|_| needs_folder),
            ..self.settings.export_preset(name)
        }
    }

    /// Whether a preset was applied last, and whether the settings are still the same.
    fn is_applied(&self, preset: &ExportPreset, current: &ExportPreset) -> (bool, bool) {
        let is_last = self.export_state.preset.as_ref() == Some(&preset.name);
        (is_last, is_last && preset.is_used_in(current))
    }

    pub(crate) fn ui_export_presets(&mut self, ui: &mut egui::Ui) {
        let current = self.current_export_preset(String::new());
        ui.add_space(8.0);
        ui.strong("Presets");
        ui.add_space(4.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            for preset in builtin_presets() {
                let (_, is_used) = self.is_applied(&preset, &current);
                let label = ui.selectable_label(is_used, &preset.name);
                if label.on_hover_text(preset.description).clicked() {
                    self.apply_export_preset(&preset.name);
                }
                ui.add_space(2.0);
            }
            ui.add_space(8.0);
            ui.strong("My presets");
            ui.add_space(4.0);
            if self.export_presets.presets().is_empty() {
                ui.weak("None yet. Choose the settings on the right and save them.");
            }
            let mut chosen = None;
            for preset in self.export_presets.presets() {
                let (is_last, is_used) = self.is_applied(preset, &current);
                if let Some(action) = ui_own_preset(ui, preset, is_last, is_used) {
                    chosen = Some((preset.name.clone(), action));
                }
                ui.add_space(2.0);
            }
            if let Some((name, action)) = chosen {
                self.change_export_preset(name, &action);
            }
            ui.add_space(4.0);
            if self.export_state.preset_dialog.is_some() {
                self.ui_preset_dialog(ui);
            } else if ui
                .button("Save as preset…")
                .on_hover_text("Save the settings on the right to use them again")
                .clicked()
            {
                self.export_state.preset_dialog = Some(PresetDialog::default());
            }
        });
    }

    fn change_export_preset(&mut self, name: String, action: &PresetAction) {
        match action {
            PresetAction::Apply => {
                self.apply_export_preset(&name);
            }
            PresetAction::Update => {
                let old = self.export_presets.find(&name);
                let has_destination = old.is_some_and(|preset| preset.destination().is_some());
                self.save_export_preset(name, has_destination);
            }
            PresetAction::Rename => {
                self.export_state.preset_dialog = Some(PresetDialog {
                    name: name.clone(),
                    renamed: Some(name),
                    ..PresetDialog::default()
                });
            }
            PresetAction::Delete => {
                self.export_presets.remove(&name);
                // It could be about this preset.
                self.export_state.preset_dialog = None;
                match self.export_presets.save() {
                    Ok(()) => self.show_status(format!("Deleted the export preset \"{name}\"")),
                    Err(e) => self.show_error("Failed to save presets", &e),
                }
            }
        }
    }

    /// Save the current settings, and replace a preset with the same name.
    fn save_export_preset(&mut self, name: String, has_destination: bool) {
        let mut preset = self.current_export_preset(name.clone());
        if !has_destination {
            preset.destination = None;
            preset.folder = None;
        }
        self.export_presets.upsert(preset);
        match self.export_presets.save() {
            Ok(()) => self.show_status(format!("Saved the export preset \"{name}\"")),
            Err(e) => self.show_error("Failed to save presets", &e),
        }
        self.export_state.preset = Some(name);
    }

    fn ui_preset_dialog(&mut self, ui: &mut egui::Ui) {
        let files = self.export_files();
        let Some(dialog) = &mut self.export_state.preset_dialog else {
            return;
        };
        ui.label(match &dialog.renamed {
            Some(name) => format!("New name of \"{name}\""),
            None => "Name of the preset".to_string(),
        });
        let edit = egui::TextEdit::singleline(&mut dialog.name).desired_width(f32::INFINITY);
        let field = ui.add(edit);
        if !dialog.is_shown {
            dialog.is_shown = true;
            field.request_focus();
        }
        let is_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let is_rename = dialog.renamed.is_some();
        if !is_rename && files.is_complete() {
            let destination = files.destination;
            let mut text = destination.name().to_string();
            if destination.needs_folder()
                && let Some(folder) = &files.folder
            {
                text = format!("{text}: {}", folder.display());
            }
            ui.toggle(&mut dialog.includes_destination, "Include where to save")
                .on_hover_text(text);
        }

        let name = dialog.name.trim().to_string();
        let is_builtin = builtin_presets().iter().any(|p| p.name == name);
        let is_own = self.export_presets.find(&name).is_some();
        let is_same = dialog.renamed.as_ref() == Some(&name);
        if is_builtin || (is_rename && is_own && !is_same) {
            ui.colored_label(ui.visuals().warn_fg_color, "Another preset has this name");
        }
        let is_valid = !name.is_empty() && !is_builtin && !(is_rename && is_own);
        let text = match (is_rename, is_own) {
            (true, _) => "Rename",
            (false, true) => "Replace",
            (false, false) => "Save",
        };
        let (mut is_done, mut is_cancelled) = (false, false);
        ui.horizontal(|ui| {
            is_done = ui.add_enabled(is_valid, egui::Button::new(text)).clicked();
            is_cancelled = ui.button("Cancel").clicked();
        });
        // Replacing needs a click, because the name can be the same by accident.
        is_done |= is_entered && is_valid && !is_own;
        if !is_done && !is_cancelled {
            if is_entered {
                field.request_focus();
            }
            return;
        }
        let Some(dialog) = self.export_state.preset_dialog.take() else {
            return;
        };
        if is_cancelled {
            return;
        }
        let Some(old_name) = dialog.renamed else {
            self.save_export_preset(name, dialog.includes_destination);
            return;
        };
        let presets = &mut self.export_presets;
        let result = rename_export_preset(presets, self.catalog.as_ref(), &old_name, &name);
        match result {
            Ok(_) => self.show_status(format!("Renamed the export preset to \"{name}\"")),
            Err(e) => self.show_error("Failed to rename the preset", &e),
        }
        if self.export_state.preset.as_ref() == Some(&old_name) {
            self.export_state.preset = Some(name);
        }
    }
}

/// `is_last` is whether the preset was applied last, and `is_used` whether the settings did not
/// change since.
fn ui_own_preset(
    ui: &mut egui::Ui,
    preset: &ExportPreset,
    is_last: bool,
    is_used: bool,
) -> Option<PresetAction> {
    let mut action = None;
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.menu_button("…", |ui| {
            let update = egui::Button::new("Update with current settings");
            if ui.add_enabled(!is_used, update).clicked() {
                action = Some(PresetAction::Update);
            }
            if ui.button("Rename…").clicked() {
                action = Some(PresetAction::Rename);
            }
            if ui.button("Delete").clicked() {
                action = Some(PresetAction::Delete);
            }
        });
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let mut text = preset.name.clone();
            let mut details = summary(preset);
            if is_last && !is_used {
                // In front, because long names are cut off.
                text.insert_str(0, "* ");
                details.push_str("\n\nThe settings changed since. Click to use the preset again.");
            }
            let label = ui.add(egui::Button::selectable(is_used, text).truncate());
            if label.on_hover_text(details).clicked() {
                action = Some(PresetAction::Apply);
            }
        });
    });
    action
}
