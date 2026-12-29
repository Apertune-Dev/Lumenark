//! Where new files go if they are for a project with its own folder on disk (ADR-064).

use std::path::{Path, PathBuf};

use eframe::egui;
use lumenark_catalog::Catalog;
use lumenark_core::FolderId;
use lumenark_services::{Library, ProjectPlace, ServiceError, prepare_new_files};

use crate::localization::{Localizer, MessageId};

/// The choices of a dialog about new files, as long as they are for such a project. They start
/// with what the project suggests, and are not remembered for others.
pub(crate) struct ProjectFiles<T> {
    /// The virtual folder that this is about. `None` before the first look.
    folder: Option<Option<FolderId>>,
    place: Option<(ProjectPlace, T)>,
}

impl<T> Default for ProjectFiles<T> {
    fn default() -> Self {
        Self {
            folder: None,
            place: None,
        }
    }
}

impl<T> ProjectFiles<T> {
    /// Look for the project of the chosen virtual folder if that is another one now.
    pub fn update(
        &mut self,
        library: &Library,
        catalog: Option<&Catalog>,
        folder: Option<FolderId>,
        suggest: impl FnOnce(&ProjectPlace) -> T,
    ) {
        if self.folder == Some(folder) {
            return;
        }
        self.folder = Some(folder);
        let place = catalog.map(|catalog| library.project_place(catalog, folder));
        let place = place.transpose().unwrap_or_else(|error| {
            tracing::warn!(%error, "Failed to read the folder on disk of a project");
            None
        });
        let place = place.flatten();
        // Another folder of the same project keeps what the user chose.
        if self.place.as_ref().map(|(place, _)| place) != place.as_ref() {
            self.place = place.map(|place| {
                let choice = suggest(&place);
                (place, choice)
            });
        }
    }

    /// The current choices: those for the project, or the ones that are remembered.
    pub fn choice<'a>(&'a self, remembered: &'a T) -> &'a T {
        self.place.as_ref().map_or(remembered, |(_, choice)| choice)
    }

    pub fn choice_mut<'a>(&'a mut self, remembered: &'a mut T) -> &'a mut T {
        match &mut self.place {
            Some((_, choice)) => choice,
            None => remembered,
        }
    }

    /// The folder of the project if `destination` is inside of it.
    pub fn folder_around(&self, destination: &Path) -> Option<PathBuf> {
        let (place, _) = self.place.as_ref()?;
        let folder = &place.folder.path;
        destination.starts_with(folder).then(|| folder.clone())
    }

    /// Tell that `destination` is in the folder of the project.
    pub fn ui_note(&self, ui: &mut egui::Ui, destination: &str, localization: &Localizer) {
        if self.folder_around(Path::new(destination.trim())).is_some() {
            ui.weak(localization.text(MessageId::ImportProjectFolder))
                .on_hover_text(localization.text(MessageId::ImportProjectFolderHint));
        }
    }
}

/// Prepare the folder that new files are saved in. Fails if it is in the folder of a project, and
/// that is missing.
pub(crate) fn prepare(catalog: Option<&Catalog>, folder: &Path) -> Result<(), ServiceError> {
    catalog.map_or(Ok(()), |catalog| prepare_new_files(catalog, folder))
}

#[cfg(test)]
mod tests {
    use lumenark_core::{ProjectFolder, ProjectSettings};

    use super::*;

    #[test]
    fn test_choices_for_a_project_are_not_remembered() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
        let mut library = Library::load(&catalog).unwrap();
        let smith = library.create_project(&catalog, "Smith").unwrap();
        let jones = library.create_project(&catalog, "Jones").unwrap();
        let inside = library
            .create_folder(&catalog, Some(smith), "Day 1")
            .unwrap();
        let folder = dir.path().join("smith");
        let settings = ProjectSettings {
            disk_folder: Some(ProjectFolder::new(folder.clone())),
            ..ProjectSettings::default()
        };
        library
            .set_project_settings(&catalog, smith, &settings)
            .unwrap();

        let mut remembered = PathBuf::from("/photos");
        let mut files = ProjectFiles::default();
        let look = |files: &mut ProjectFiles<PathBuf>, folder| {
            files.update(&library, Some(&catalog), folder, ProjectPlace::originals);
        };
        look(&mut files, Some(smith));
        let originals = folder.join("Originals");
        assert_eq!(files.choice(&remembered), &originals);
        assert_eq!(files.folder_around(&originals), Some(folder));
        assert_eq!(files.folder_around(Path::new("/photos")), None);

        *files.choice_mut(&mut remembered) = "/once".into();
        look(&mut files, Some(inside));
        assert_eq!(files.choice(&remembered), Path::new("/once"));
        look(&mut files, Some(jones));
        assert_eq!(files.choice(&remembered), Path::new("/photos"));
        look(&mut files, Some(smith));
        assert_eq!(files.choice(&remembered), &originals);
        look(&mut files, None);
        *files.choice_mut(&mut remembered) = "/other".into();
        assert_eq!(remembered, Path::new("/other"));
    }
}
