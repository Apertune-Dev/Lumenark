//! The dialog for the settings of a project.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::{FolderId, ProjectFolder, ProjectSettings};
use lumenark_services::ServiceError;

use crate::app::LumenarkApp;
use crate::import::view::ui_folder_field_localized;
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::toggle::ToggleUi;

const WIDTH: f32 = 380.0;

/// Edits of the settings of a project.
pub(crate) struct ProjectSettingsDialog {
    folder_id: FolderId,
    develop_preset: String,
    export_preset: String,
    /// Whether a watermark is configured (false = none).
    watermark_enabled: bool,
    watermark: lumenark_core::WatermarkConfig,
    /// Empty without a folder on disk.
    disk_folder: String,
    originals_name: String,
    exports_name: String,
    /// Why the folder on disk cannot be used.
    problem: Option<String>,
}

impl ProjectSettingsDialog {
    fn settings(&self) -> ProjectSettings {
        // Serialize the watermark to JSON when enabled with text.
        let has_watermark = self.watermark_enabled && !self.watermark.is_empty();
        let watermark = has_watermark.then(|| serde_json::to_string(&self.watermark).ok());
        let text = |text: &String| (!text.is_empty()).then(|| text.clone());
        let path = self.disk_folder.trim();
        ProjectSettings {
            default_develop_preset: text(&self.develop_preset),
            export_preset: text(&self.export_preset),
            watermark: watermark.flatten(),
            disk_folder: (!path.is_empty()).then(|| ProjectFolder {
                path: PathBuf::from(path),
                originals: self.originals_name.trim().to_string(),
                exports: self.exports_name.trim().to_string(),
            }),
        }
    }

    fn ui_disk_folder(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.label(localization.text(MessageId::LibraryProjectDiskFolder))
            .on_hover_text(localization.text(MessageId::LibraryProjectDiskFolderHint));
        ui_folder_field_localized(
            ui,
            &mut self.disk_folder,
            MessageId::LibraryProjectDiskFolderNone,
            localization,
        );
        if !self.disk_folder.trim().is_empty() {
            egui::Grid::new("project folder names").show(ui, |ui| {
                for (label, name) in [
                    (
                        MessageId::LibraryProjectOriginalsName,
                        &mut self.originals_name,
                    ),
                    (MessageId::LibraryProjectExportsName, &mut self.exports_name),
                ] {
                    ui.label(localization.text(label));
                    // A grid gives a field only the width that its column had before.
                    let size = egui::vec2(200.0, ui.spacing().interact_size.y);
                    ui.add_sized(size, egui::TextEdit::singleline(name));
                    ui.end_row();
                }
            });
            ui.weak(localization.text(MessageId::LibraryProjectDiskFolderNote));
        }
        if let Some(problem) = &self.problem {
            ui.colored_label(ui.visuals().error_fg_color, problem);
        }
    }
}

/// Explain why a folder on disk cannot be used. `None` for errors that have other reasons.
fn folder_problem(error: &ServiceError, localization: &Localizer) -> Option<String> {
    Some(match error {
        ServiceError::ProjectFolderUsed { project } => {
            let args = MessageArgs::new().with("project", project.as_str());
            localization.format(MessageId::LibraryProjectFolderUsed, &args)
        }
        ServiceError::ProjectFolderNames => localization.text(MessageId::LibraryProjectFolderNames),
        ServiceError::ProjectFolderMissing(_) => {
            localization.text(MessageId::LibraryProjectFolderMissing)
        }
        ServiceError::RelativeDestination => {
            localization.text(MessageId::LibraryProjectFolderRelative)
        }
        ServiceError::DestinationOnCamera => {
            localization.text(MessageId::LibraryProjectFolderOnCamera)
        }
        ServiceError::Io(error) => {
            let details = error.to_string();
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, details.as_str());
            localization.format(MessageId::LibraryProjectFolderFailed, &args)
        }
        _ => return None,
    })
}

impl LumenarkApp {
    /// Open the settings dialog of a project.
    pub(crate) fn start_editing_project_settings(&mut self, id: FolderId) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let settings = self
            .library
            .library
            .project_settings(catalog, id)
            .ok()
            .flatten()
            .unwrap_or_default();
        // Parse the stored watermark JSON into editable fields.
        let watermark = settings
            .watermark
            .as_deref()
            .and_then(|json| serde_json::from_str::<lumenark_core::WatermarkConfig>(json).ok());
        let watermark = watermark.unwrap_or_default();
        let usual = ProjectFolder::new("");
        let folder = settings.disk_folder.unwrap_or(usual);
        self.library.project_settings_dialog = Some(ProjectSettingsDialog {
            folder_id: id,
            develop_preset: settings.default_develop_preset.unwrap_or_default(),
            export_preset: settings.export_preset.unwrap_or_default(),
            watermark_enabled: !watermark.is_empty(),
            watermark,
            disk_folder: folder.path.display().to_string(),
            originals_name: folder.originals,
            exports_name: folder.exports,
            problem: None,
        });
    }

    /// Render the project settings dialog.
    pub(crate) fn ui_project_settings_dialog(&mut self, ctx: &egui::Context) {
        if self.library.project_settings_dialog.is_none() {
            return;
        }
        // Collect the choices before borrowing the dialog state.
        let develop_presets: Vec<String> = self
            .preset_store
            .presets()
            .iter()
            .map(|p| p.name.clone())
            .collect();
        let mut export_presets = lumenark_services::builtin_presets();
        export_presets.extend_from_slice(self.export_presets.presets());
        let export_presets: Vec<String> = export_presets.into_iter().map(|p| p.name).collect();
        let localization = self.localization.clone();

        let mut open = true;
        let mut save = false;
        let mut cancel = false;

        {
            let Some(dialog) = &mut self.library.project_settings_dialog else {
                return;
            };
            egui::Window::new(localization.text(MessageId::LibraryProjectSettingsTitle))
                // The title is display-only; this salt preserves the window
                // identity when its translation changes.
                .id(egui::Id::unique("Project settings"))
                .collapsible(false)
                .resizable(false)
                .open(&mut open)
                .show(ctx, |ui| {
                    ui.set_width(WIDTH);
                    ui.label(localization.text(MessageId::LibraryDefaultDevelopPreset));
                    ui_optional_choice(
                        ui,
                        "develop_preset",
                        &mut dialog.develop_preset,
                        &develop_presets,
                        &localization,
                    )
                    .on_hover_text(localization.text(MessageId::LibraryDefaultDevelopPresetHint));
                    ui.label(localization.text(MessageId::LibraryExportPreset));
                    ui_optional_choice(
                        ui,
                        "export_preset",
                        &mut dialog.export_preset,
                        &export_presets,
                        &localization,
                    )
                    .on_hover_text(localization.text(MessageId::LibraryExportPresetHint));

                    ui.separator();
                    ui.toggle(
                        &mut dialog.watermark_enabled,
                        localization.text(MessageId::SettingsWatermarkEnabled),
                    );
                    if dialog.watermark_enabled {
                        crate::settings::ui_watermark_fields(
                            ui,
                            "project_watermark",
                            &mut dialog.watermark,
                            &localization,
                        );
                    }

                    ui.separator();
                    dialog.ui_disk_folder(ui, &localization);

                    ui.add_space(12.0);
                    ui.horizontal(|ui| {
                        if ui
                            .button(localization.text(MessageId::ActionSave))
                            .clicked()
                        {
                            save = true;
                        }
                        if ui
                            .button(localization.text(MessageId::DialogCancel))
                            .clicked()
                        {
                            cancel = true;
                        }
                    });
                });
        }

        if save {
            self.save_project_settings();
        }
        if !open || cancel {
            self.library.project_settings_dialog = None;
        }
    }

    /// Store the settings and close the dialog. It stays open if the folder on disk cannot be used.
    fn save_project_settings(&mut self) {
        let Some(mut dialog) = self.library.project_settings_dialog.take() else {
            return;
        };
        let Some(catalog) = &self.catalog else {
            return;
        };
        let before = self.project_export_files(dialog.folder_id);
        let library = &mut self.library.library;
        let result = library.set_project_settings(catalog, dialog.folder_id, &dialog.settings());
        self.library.refresh();
        let Err(error) = result else {
            let files = self.project_export_files(dialog.folder_id);
            if files != before {
                self.export_state.change_files(dialog.folder_id, files);
            }
            return;
        };
        let Some(problem) = folder_problem(&error, &self.localization) else {
            self.show_service_error(MessageId::ErrorLibraryChange, &error);
            return;
        };
        dialog.problem = Some(problem);
        self.library.project_settings_dialog = Some(dialog);
    }
}

/// A dropdown with a "none" choice (empty string) and one entry per name.
fn ui_optional_choice(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    choices: &[impl AsRef<str>],
    localization: &Localizer,
) -> egui::Response {
    let none = localization.text(MessageId::LibraryNoneChoice);
    let text = if value.is_empty() {
        none.clone()
    } else {
        value.clone()
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(text)
        .show_ui(ui, |ui| {
            ui.selectable_value(value, String::new(), none);
            for choice in choices {
                let name = choice.as_ref();
                ui.selectable_value(value, name.to_string(), name);
            }
        })
        .response
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_folder_on_disk_is_optional() {
        let mut dialog = ProjectSettingsDialog {
            folder_id: FolderId(1),
            develop_preset: String::new(),
            export_preset: String::new(),
            watermark_enabled: false,
            watermark: lumenark_core::WatermarkConfig::default(),
            disk_folder: " ".into(),
            originals_name: "Raw ".into(),
            exports_name: ProjectFolder::EXPORTS.into(),
            problem: None,
        };
        assert_eq!(dialog.settings(), ProjectSettings::default());

        dialog.disk_folder = "/photos/smith ".into();
        let folder = dialog.settings().disk_folder.unwrap();
        let expected = ProjectFolder {
            originals: "Raw".into(),
            ..ProjectFolder::new("/photos/smith")
        };
        assert_eq!(folder, expected);
    }
}
