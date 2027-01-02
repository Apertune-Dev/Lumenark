//! Presets of the Export module: built-in ones, and those that the user saved.

use eframe::egui;
use lumenark_services::{
    BuiltinExportPreset, ExportDestination, ExportFiles, ExportPreset, builtin_preset_descriptors,
    builtin_presets, find_export_preset, rename_export_preset,
};

use crate::app::LumenarkApp;
use crate::export::view::{format_label, resize_label};
use crate::export::watermark::{WatermarkOwner, watermark_label};
use crate::localization::{Localizer, MessageArgs, MessageId};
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

/// The stable catalog key of a destination, for the select expressions.
fn destination_key(destination: ExportDestination) -> &'static str {
    match destination {
        ExportDestination::Folder => "folder",
        ExportDestination::LibraryFolders => "library-folders",
        ExportDestination::Originals => "originals",
    }
}

/// Display name of a service-owned built-in preset, selected by its stable kind.
/// The raw `preset.preset.name` remains the value used for applying and storing it.
pub(crate) fn builtin_preset_name(
    localization: &Localizer,
    preset: &BuiltinExportPreset,
) -> String {
    let args = MessageArgs::new().with("preset", preset.kind.key());
    localization.format(MessageId::ExportBuiltinPresetName, &args)
}

/// Display description of a service-owned built-in preset, selected by its stable kind.
pub(crate) fn builtin_preset_description(
    localization: &Localizer,
    preset: &BuiltinExportPreset,
) -> String {
    let args = MessageArgs::new().with("preset", preset.kind.key());
    localization.format(MessageId::ExportBuiltinPresetDescription, &args)
}

/// The most important settings of a preset.
fn summary(preset: &ExportPreset, localization: &Localizer) -> String {
    let mut lines = vec![
        format_label(localization, preset.format),
        resize_label(localization, preset.resize),
        preset.color_space.name().to_string(),
    ];
    if preset.uses_camera_jpeg {
        lines.push(localization.text(MessageId::ExportPresetSummaryCameraJpeg));
    }
    if preset.enlarges && preset.resize.is_some() {
        lines.push(localization.text(MessageId::ExportPresetSummaryEnlarges));
    }
    let watermark = preset.watermark.as_ref();
    if let Some(watermark) = watermark.and_then(|watermark| watermark.active()) {
        let label = watermark_label(localization, watermark);
        let args = MessageArgs::new().with("text", label.as_str());
        lines.push(localization.format(MessageId::ExportPresetSummaryWatermark, &args));
    }
    if let Some(destination) = preset.destination() {
        let args = MessageArgs::new().with("destination", destination_key(destination));
        lines.push(localization.format(MessageId::ExportPresetSummaryDestination, &args));
    }
    if let Some(folder) = &preset.folder {
        let folder = folder.display().to_string();
        let args = MessageArgs::new().with("folder", folder.as_str());
        lines.push(localization.format(MessageId::ExportPresetSummaryFolder, &args));
    }
    // The newline join is layout between the complete lines.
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
        ui.strong(self.localization.text(MessageId::ExportPresetsTitle));
        ui.add_space(4.0);
        egui::ScrollArea::vertical().show(ui, |ui| {
            if self.is_copying_logo(WatermarkOwner::Settings) {
                // Presets contain the logo.
                ui.disable();
            }
            for builtin in builtin_preset_descriptors() {
                let preset = &builtin.preset;
                let (_, is_used) = self.is_applied(preset, &current);
                let name = builtin_preset_name(&self.localization, &builtin);
                let description = builtin_preset_description(&self.localization, &builtin);
                let label = ui.selectable_label(is_used, name);
                if label.on_hover_text(description).clicked() {
                    // Apply and persist the raw contract name, never its translation.
                    self.apply_export_preset(&preset.name);
                }
                ui.add_space(2.0);
            }
            ui.add_space(8.0);
            ui.strong(self.localization.text(MessageId::ExportMyPresets));
            ui.add_space(4.0);
            if self.export_presets.presets().is_empty() {
                ui.weak(self.localization.text(MessageId::ExportNoPresets));
            }
            let mut chosen = None;
            for preset in self.export_presets.presets() {
                let (is_last, is_used) = self.is_applied(preset, &current);
                if let Some(action) =
                    ui_own_preset(ui, preset, is_last, is_used, &self.localization)
                {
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
                .button(self.localization.text(MessageId::ExportSaveAsPreset))
                .on_hover_text(self.localization.text(MessageId::ExportSaveAsPresetHint))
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
                    Ok(()) => {
                        let args = MessageArgs::new().with("name", name.as_str());
                        self.show_message(MessageId::StatusExportPresetDeleted, &args);
                    }
                    Err(e) => self.show_message_error(MessageId::ErrorExportPresetsSave, &e),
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
            Ok(()) => {
                let args = MessageArgs::new().with("name", name.as_str());
                self.show_message(MessageId::StatusExportPresetSaved, &args);
            }
            Err(e) => self.show_message_error(MessageId::ErrorExportPresetsSave, &e),
        }
        self.export_state.preset = Some(name);
    }

    fn ui_preset_dialog(&mut self, ui: &mut egui::Ui) {
        let files = self.export_files();
        let Some(dialog) = &mut self.export_state.preset_dialog else {
            return;
        };
        let label = match &dialog.renamed {
            Some(name) => {
                let args = MessageArgs::new().with("name", name.as_str());
                self.localization
                    .format(MessageId::ExportPresetNewName, &args)
            }
            None => self.localization.text(MessageId::ExportPresetNameLabel),
        };
        ui.label(label);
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
            let key = destination_key(destination);
            let text = if destination.needs_folder()
                && let Some(folder) = &files.folder
            {
                let folder = folder.display().to_string();
                let args = MessageArgs::new()
                    .with("destination", key)
                    .with("folder", folder.as_str());
                self.localization
                    .format(MessageId::ExportPresetDestinationHover, &args)
            } else {
                // Without a folder, the hover is the destination name alone.
                let args = MessageArgs::new().with("destination", key);
                self.localization
                    .format(MessageId::ExportDestination, &args)
            };
            let toggle = self
                .localization
                .text(MessageId::ExportPresetIncludeDestination);
            ui.toggle(&mut dialog.includes_destination, toggle)
                .on_hover_text(text);
        }

        let name = dialog.name.trim().to_string();
        let is_builtin = builtin_presets().iter().any(|p| p.name == name);
        let is_own = self.export_presets.find(&name).is_some();
        let is_same = dialog.renamed.as_ref() == Some(&name);
        if is_builtin || (is_rename && is_own && !is_same) {
            let text = self.localization.text(MessageId::ExportPresetNameTaken);
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }
        let is_valid = !name.is_empty() && !is_builtin && !(is_rename && is_own);
        let text = match (is_rename, is_own) {
            (true, _) => self.localization.text(MessageId::ActionRename),
            (false, true) => self.localization.text(MessageId::ActionReplace),
            (false, false) => self.localization.text(MessageId::ActionSave),
        };
        let (mut is_done, mut is_cancelled) = (false, false);
        ui.horizontal(|ui| {
            is_done = ui.add_enabled(is_valid, egui::Button::new(text)).clicked();
            is_cancelled = ui
                .button(self.localization.text(MessageId::DialogCancel))
                .clicked();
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
            Ok(_) => {
                let args = MessageArgs::new().with("name", name.as_str());
                self.show_message(MessageId::StatusExportPresetRenamed, &args);
            }
            Err(e) => self.show_message_error(MessageId::ErrorExportPresetRename, &e),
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
    localization: &Localizer,
) -> Option<PresetAction> {
    let mut action = None;
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.menu_button("…", |ui| {
            let update = egui::Button::new(localization.text(MessageId::ExportPresetUpdate));
            if ui.add_enabled(!is_used, update).clicked() {
                action = Some(PresetAction::Update);
            }
            if ui
                .button(localization.text(MessageId::ExportPresetRenameMenu))
                .clicked()
            {
                action = Some(PresetAction::Rename);
            }
            if ui
                .button(localization.text(MessageId::ActionDelete))
                .clicked()
            {
                action = Some(PresetAction::Delete);
            }
        });
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let changed = is_last && !is_used;
            let text = if changed {
                // In front, because long names are cut off.
                let args = MessageArgs::new().with("name", preset.name.as_str());
                localization.format(MessageId::ExportPresetChangedLabel, &args)
            } else {
                preset.name.clone()
            };
            let mut details = summary(preset, localization);
            if changed {
                // The two newlines are layout between the complete messages.
                details.push_str("\n\n");
                details.push_str(&localization.text(MessageId::ExportPresetChangedHint));
            }
            let label = ui.add(egui::Button::selectable(is_used, text).truncate());
            if label.on_hover_text(details).clicked() {
                action = Some(PresetAction::Apply);
            }
        });
    });
    action
}

#[cfg(test)]
mod tests {
    use lumenark_services::BuiltinExportPresetKind;

    use super::*;

    #[test]
    fn builtin_preset_text_uses_stable_kinds_and_exact_english() {
        let localization = Localizer::bootstrap();
        let descriptors = builtin_preset_descriptors();
        let expected = [
            (
                BuiltinExportPresetKind::Original,
                "Original",
                "Full resolution, minimal compression",
            ),
            (
                BuiltinExportPresetKind::Instagram,
                "Instagram",
                "1080px JPEG, optimized for social media",
            ),
            (
                BuiltinExportPresetKind::Web,
                "Web",
                "2048px JPEG for web galleries",
            ),
            (
                BuiltinExportPresetKind::WebWebp,
                "Web (WebP)",
                "2048px WebP for modern browsers",
            ),
            (
                BuiltinExportPresetKind::Print,
                "Print",
                "Full-resolution 16-bit TIFF in Adobe RGB",
            ),
            (
                BuiltinExportPresetKind::PrintJpeg,
                "Print (JPEG)",
                "Full-resolution JPEG q95 in Adobe RGB",
            ),
            (
                BuiltinExportPresetKind::Email,
                "Email",
                "1024px JPEG for sharing",
            ),
            (
                BuiltinExportPresetKind::DngArchive,
                "DNG (Archive)",
                "Copy the original RAW file as DNG",
            ),
        ];
        assert_eq!(descriptors.len(), expected.len());
        for (builtin, (kind, name, description)) in descriptors.iter().zip(expected) {
            assert_eq!(builtin.kind, kind);
            // The service contract remains raw even though the app display is localized.
            assert_eq!(builtin.preset.name, name);
            assert_eq!(builtin.preset.description, description);
            assert_eq!(builtin_preset_name(&localization, builtin), name);
            assert_eq!(
                builtin_preset_description(&localization, builtin),
                description
            );
        }
    }
}
