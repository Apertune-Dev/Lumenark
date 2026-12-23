//! Mass export dialog: pick a preset and destination folder for selected photos.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{ExportPreset, OverwritePolicy, builtin_presets};

/// State of the mass export dialog.
pub(crate) struct MassExportDialog {
    /// Whether the dialog is open.
    open: bool,
    /// Photos to export.
    photo_ids: Vec<ImageId>,
    /// Index of the selected preset in `builtin_presets()`.
    preset_index: usize,
    /// Destination folder, chosen by the user.
    destination: Option<PathBuf>,
    /// How to handle existing files.
    policy: OverwritePolicy,
}

impl MassExportDialog {
    pub fn new() -> Self {
        Self {
            open: false,
            photo_ids: Vec::new(),
            preset_index: 0,
            destination: None,
            policy: OverwritePolicy::Rename,
        }
    }

    /// Open the dialog for the given photos. `preset_name` preselects a
    /// built-in preset, e.g. the default of the current project.
    pub fn open(&mut self, photo_ids: Vec<ImageId>, preset_name: Option<&str>) {
        self.open = true;
        self.photo_ids = photo_ids;
        self.destination = None;
        if let Some(name) = preset_name {
            let presets = builtin_presets();
            if let Some(index) = presets.iter().position(|p| p.name == name) {
                self.preset_index = index;
                self.policy = presets[index].overwrite_policy;
            }
        }
    }

    /// Render the dialog. Returns the export request if the user confirmed.
    pub fn ui(
        &mut self,
        ctx: &egui::Context,
    ) -> Option<(Vec<ImageId>, ExportPreset, PathBuf, OverwritePolicy)> {
        if !self.open {
            return None;
        }

        let presets = builtin_presets();
        let mut confirmed = None;
        let mut open = self.open;

        egui::Window::new(format!("Export {} photos", self.photo_ids.len()))
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label("Preset:");
                for (index, preset) in presets.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.radio_value(&mut self.preset_index, index, preset.name);
                        ui.label(preset.description).on_hover_text(format!(
                            "{}: {} quality, {:?}",
                            preset.format.as_str(),
                            preset.jpeg_quality,
                            preset.resize
                        ));
                    });
                }

                ui.add_space(8.0);
                ui.separator();
                ui.add_space(8.0);

                ui.label("Destination folder:");
                ui.horizontal(|ui| {
                    if ui.button("Choose folder…").clicked() {
                        self.destination = rfd::FileDialog::new().pick_folder();
                    }
                    if let Some(path) = &self.destination {
                        ui.label(path.display().to_string());
                    } else {
                        ui.weak("No folder chosen");
                    }
                });

                ui.add_space(8.0);
                ui.label("If a file exists:");
                ui.horizontal(|ui| {
                    ui.radio_value(&mut self.policy, OverwritePolicy::Rename, "Rename");
                    ui.radio_value(&mut self.policy, OverwritePolicy::Skip, "Skip");
                    ui.radio_value(&mut self.policy, OverwritePolicy::Overwrite, "Overwrite");
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    let can_export = self.destination.is_some();
                    if ui
                        .add_enabled(can_export, egui::Button::new("Export"))
                        .clicked()
                        && let Some(folder) = &self.destination
                    {
                        let preset = presets[self.preset_index].clone();
                        confirmed =
                            Some((self.photo_ids.clone(), preset, folder.clone(), self.policy));
                    }
                    if ui.button("Cancel").clicked() {
                        self.open = false;
                    }
                });
            });

        self.open = open;
        confirmed
    }
}
