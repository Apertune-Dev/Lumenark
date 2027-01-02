//! The dialog for the settings of a project.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use eframe::egui;
use lumenark_core::{
    FolderId, ImageId, PhotoFilter, Place, ProjectFolder, ProjectSettings, WatermarkConfig,
};
use lumenark_services::{ProjectFolderCheck, ServiceError, check_project_folder};

use crate::app::LumenarkApp;
use crate::export::presets::builtin_preset_name;
use crate::export::watermark::WatermarkOwner;
use crate::import::view::ui_folder_field_localized;
use crate::library::view::LibraryView;
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::tasks::TaskResult;
use crate::toggle::ToggleUi;

const WIDTH: f32 = 380.0;

/// Edits of the settings of a project.
pub(crate) struct ProjectSettingsDialog {
    folder_id: FolderId,
    develop_preset: String,
    export_preset: String,
    /// Whether a watermark is configured (false = none).
    watermark_enabled: bool,
    watermark: WatermarkConfig,
    /// The photo on which the watermark is shown.
    photo: Option<ImageId>,
    /// Empty without a folder on disk.
    disk_folder: String,
    originals_name: String,
    exports_name: String,
    /// Why the folder on disk cannot be used.
    problem: Option<String>,
    /// The folder on disk that the project has now.
    saved_folder: Option<PathBuf>,
    /// What is known about it. `None` until it was checked.
    check: Option<ProjectFolderCheck>,
}

/// Photos of a project that are stored outside of its folder on disk.
pub(crate) struct PhotosElsewhere {
    project: FolderId,
    photos: HashSet<ImageId>,
}

impl LibraryView {
    /// Remember where the photos of a project are, if its settings are still open.
    pub(crate) fn set_folder_check(
        &mut self,
        project: FolderId,
        check: Option<ProjectFolderCheck>,
    ) {
        let dialog = self.project_settings_dialog.as_mut();
        if let Some(dialog) = dialog.filter(|dialog| dialog.folder_id == project) {
            dialog.check = check;
        }
    }

    /// The watermark of a project, if its settings are open.
    pub(crate) fn project_watermark(&mut self, project: FolderId) -> Option<&mut WatermarkConfig> {
        let dialog = self.project_settings_dialog.as_mut();
        let dialog = dialog.filter(|dialog| dialog.folder_id == project);
        dialog.map(|dialog| &mut dialog.watermark)
    }

    /// Show the photos of a project that are stored elsewhere.
    fn show_elsewhere(&mut self, project: FolderId, photos: HashSet<ImageId>) {
        self.place = Place::Folder(project);
        self.filter = PhotoFilter::default();
        self.dates = Default::default();
        self.shows_only_missing = false;
        self.elsewhere = Some(PhotosElsewhere { project, photos });
        self.refresh();
    }

    /// Leave out photos in the folder on disk if the user wants to see only the others. Ends that
    /// outside of the project.
    pub(crate) fn retain_elsewhere(&mut self) {
        let project = self.library.project_for_place(&self.place);
        let project = project.map(|project| project.id);
        self.elsewhere = (self.elsewhere.take()).filter(|shown| Some(shown.project) == project);
        if let Some(shown) = &self.elsewhere {
            self.visible.retain(|id| shown.photos.contains(id));
        }
    }

    /// Render a line that says that only photos stored elsewhere are shown.
    pub(crate) fn ui_elsewhere_filter(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        if self.elsewhere.is_none() {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(localization.text(MessageId::LibraryOnlyElsewhere));
            let text = localization.text(MessageId::LibraryShowAllAgain);
            if ui.button(text).clicked() {
                self.elsewhere = None;
                self.refresh();
            }
        });
    }
}

impl ProjectSettingsDialog {
    fn settings(&self) -> ProjectSettings {
        // Serialize the watermark to JSON when enabled. One of the other kind is kept as well.
        let has_watermark = self.watermark_enabled && self.watermark.has_content();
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

    /// Returns whether the user wants to see the photos that are stored elsewhere.
    fn ui_disk_folder(&mut self, ui: &mut egui::Ui, localization: &Localizer) -> bool {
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
        let chosen = Path::new(self.disk_folder.trim());
        let is_saved = self.saved_folder.as_deref() == Some(chosen);
        match &self.check {
            Some(check) => ui_folder_check(ui, check, is_saved, localization),
            None => false,
        }
    }
}

/// Tell whether the saved folder is there and how many photos are stored elsewhere. Returns whether
/// the user wants to see them.
fn ui_folder_check(
    ui: &mut egui::Ui,
    check: &ProjectFolderCheck,
    is_saved: bool,
    localization: &Localizer,
) -> bool {
    if !check.is_there {
        // Stays while the user enters the new place, to say what happens with the photos.
        let text = localization.text(MessageId::LibraryProjectFolderLost);
        ui.colored_label(ui.visuals().warn_fg_color, text);
    }
    if !is_saved || check.photos == 0 {
        return false;
    }
    if check.elsewhere.is_empty() {
        ui.weak(localization.text(MessageId::LibraryProjectAllInside));
        return false;
    }
    let args = MessageArgs::new()
        .with("count", check.elsewhere.len())
        .with("total", check.photos);
    let text = localization.format(MessageId::LibraryProjectElsewhere, &args);
    ui.horizontal(|ui| {
        ui.label(text);
        ui.button(localization.text(MessageId::LibraryShowThem))
            .clicked()
    })
    .inner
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
    pub(crate) fn start_editing_project_settings(&mut self, ctx: &egui::Context, id: FolderId) {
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
            .and_then(|json| serde_json::from_str::<WatermarkConfig>(json).ok());
        let watermark_enabled = watermark.is_some();
        let watermark = watermark.unwrap_or_default();
        let library = &self.library.library;
        let photos = library.photos(Place::Folder(id), &PhotoFilter::default());
        let is_photo = |id: &ImageId| {
            let image = library.image(*id);
            image.is_some_and(|image| !image.format.is_video())
        };
        let photo = photos.into_iter().find(is_photo);
        self.forget_watermark_fields(WatermarkOwner::Project(id));
        let saved_folder = (settings.disk_folder.as_ref()).map(|folder| folder.path.clone());
        if let Some(folder) = saved_folder.clone() {
            let photos = self.library.library.files_in_folder(id);
            let work = move || Ok(check_project_folder(&folder, &photos));
            self.tasks.run(ctx, work, move |check| {
                let check = check.ok();
                TaskResult::ProjectFolderChecked { project: id, check }
            });
        }
        let folder = settings.disk_folder.unwrap_or(ProjectFolder::new(""));
        self.library.project_settings_dialog = Some(ProjectSettingsDialog {
            folder_id: id,
            develop_preset: settings.default_develop_preset.unwrap_or_default(),
            export_preset: settings.export_preset.unwrap_or_default(),
            watermark_enabled,
            watermark,
            photo,
            disk_folder: folder.path.display().to_string(),
            originals_name: folder.originals,
            exports_name: folder.exports,
            problem: None,
            saved_folder,
            check: None,
        });
    }

    /// Render the project settings dialog.
    pub(crate) fn ui_project_settings_dialog(&mut self, ctx: &egui::Context) {
        // Taken out, because its fields need the rest of the app.
        let Some(mut dialog) = self.library.project_settings_dialog.take() else {
            return;
        };
        // Collect the choices before borrowing the dialog state. Values remain
        // raw persisted names; only their display labels are localized.
        let develop_presets: Vec<OptionalChoice> = self
            .preset_store
            .presets()
            .iter()
            .map(|preset| OptionalChoice {
                value: preset.name.clone(),
                label: preset.name.clone(),
            })
            .collect();
        let localization = self.localization.clone();
        let mut export_presets: Vec<OptionalChoice> =
            lumenark_services::builtin_preset_descriptors()
                .into_iter()
                .map(|builtin| OptionalChoice {
                    value: builtin.preset.name.clone(),
                    label: builtin_preset_name(&localization, &builtin),
                })
                .collect();
        export_presets.extend(
            self.export_presets
                .presets()
                .iter()
                .map(|preset| OptionalChoice {
                    value: preset.name.clone(),
                    label: preset.name.clone(),
                }),
        );

        let mut open = true;
        let mut save = false;
        let mut cancel = false;
        let mut shows_elsewhere = false;

        // The buttons stay visible in small windows.
        let owner = WatermarkOwner::Project(dialog.folder_id);
        let max_height = (ctx.content_rect().height() - 110.0).max(100.0);
        egui::Window::new(localization.text(MessageId::LibraryProjectSettingsTitle))
            // The title is display-only; this salt preserves the window
            // identity when its translation changes.
            .id(egui::Id::unique("Project settings"))
            .collapsible(false)
            .resizable(false)
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_width(WIDTH);
                let content = egui::ScrollArea::vertical().max_height(max_height);
                content.show(ui, |ui| {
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
                        let photo = dialog.photo;
                        self.ui_watermark_fields(ui, owner, &mut dialog.watermark, photo);
                    }

                    ui.separator();
                    shows_elsewhere = dialog.ui_disk_folder(ui, &localization);
                });

                ui.add_space(12.0);
                ui.horizontal(|ui| {
                    // Otherwise, the new logo would be lost.
                    let can_save = !self.is_copying_logo(owner);
                    let text = localization.text(MessageId::ActionSave);
                    if ui.add_enabled(can_save, egui::Button::new(text)).clicked() {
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

        self.library.project_settings_dialog = Some(dialog);

        if shows_elsewhere
            && let Some(dialog) = self.library.project_settings_dialog.take()
            && let Some(check) = dialog.check
        {
            self.library
                .show_elsewhere(dialog.folder_id, check.elsewhere);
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
            let folder = dialog.settings().disk_folder.map(|folder| folder.path);
            if folder != dialog.saved_folder {
                // It would show what was outside of the old one.
                self.library.elsewhere = None;
                self.library.refresh();
                if let (Some(from), Some(to)) = (dialog.saved_folder, folder) {
                    self.missing_files.follow_folder(from, to);
                }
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

/// A raw persisted choice and its display label. Keeping these separate lets
/// built-in preset names be localized without translating the stored value.
#[derive(Debug, Clone)]
struct OptionalChoice {
    value: String,
    label: String,
}

/// A dropdown with a "none" choice (empty string) and one entry per name.
fn ui_optional_choice(
    ui: &mut egui::Ui,
    id: &str,
    value: &mut String,
    choices: &[OptionalChoice],
    localization: &Localizer,
) -> egui::Response {
    let none = localization.text(MessageId::LibraryNoneChoice);
    let text = if value.is_empty() {
        none.clone()
    } else {
        choices
            .iter()
            .find(|choice| choice.value == *value)
            .map(|choice| choice.label.clone())
            .unwrap_or_else(|| value.clone())
    };
    egui::ComboBox::from_id_salt(id)
        .selected_text(text)
        .show_ui(ui, |ui| {
            ui.selectable_value(value, String::new(), none);
            for choice in choices {
                ui.selectable_value(value, choice.value.clone(), choice.label.clone());
            }
        })
        .response
}

#[cfg(test)]
mod tests {
    use lumenark_catalog::Catalog;
    use lumenark_core::{ImageFormat, ImageRef, WatermarkKind};
    use lumenark_services::{Library, Thumbnails};

    use super::*;
    use crate::thumbnail_textures::ThumbnailTextures;

    #[test]
    fn test_showing_photos_elsewhere_ends_outside_of_the_project() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::create(&dir.path().join("c.lumcat")).unwrap();
        let mut library = Library::load(&catalog).unwrap();
        let project = library.create_project(&catalog, "Smith").unwrap();
        let ids = ["a.jpg", "b.jpg"].map(|name| {
            let image = ImageRef::new(name.into(), 60, 40, ImageFormat::Jpeg, name.into());
            catalog.insert_image(&image).unwrap();
            image.id
        });
        let mut library = Library::load(&catalog).unwrap();
        library.add_to_folder(&catalog, project, &ids).unwrap();
        let thumbnails = Thumbnails::new(dir.path().join("thumbnails"));
        let mut view = LibraryView::new(ThumbnailTextures::new(thumbnails));
        view.library = library;

        view.show_elsewhere(project, HashSet::from([ids[1]]));
        assert_eq!(view.visible, [ids[1]]);
        view.place = Place::AllPhotos;
        view.refresh();
        assert!(view.elsewhere.is_none() && view.visible.len() == 2);
        view.place = Place::Folder(project);
        view.refresh();
        assert_eq!(view.visible.len(), 2);
    }

    #[test]
    fn test_folder_on_disk_is_optional() {
        let mut dialog = ProjectSettingsDialog {
            folder_id: FolderId(1),
            develop_preset: String::new(),
            export_preset: String::new(),
            watermark_enabled: false,
            watermark: lumenark_core::WatermarkConfig::default(),
            photo: None,
            disk_folder: " ".into(),
            originals_name: "Raw ".into(),
            exports_name: ProjectFolder::EXPORTS.into(),
            problem: None,
            saved_folder: None,
            check: None,
        };
        assert_eq!(dialog.settings(), ProjectSettings::default());

        // Neither kind gets lost by switching to the other one before saving.
        dialog.watermark_enabled = true;
        dialog.watermark.text = "Studio".into();
        dialog.watermark.kind = WatermarkKind::Logo;
        let saved = dialog.settings().watermark.unwrap();
        let saved: WatermarkConfig = serde_json::from_str(&saved).unwrap();
        assert_eq!(saved, dialog.watermark);
        dialog.watermark.text.clear();
        dialog.watermark.kind = WatermarkKind::Text;
        assert_eq!(dialog.settings().watermark, None);

        dialog.disk_folder = "/photos/smith ".into();
        let folder = dialog.settings().disk_folder.unwrap();
        let expected = ProjectFolder {
            originals: "Raw".into(),
            ..ProjectFolder::new("/photos/smith")
        };
        assert_eq!(folder, expected);
    }
}
