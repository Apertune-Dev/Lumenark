//! The folder on disk of a project (ADR-064).
//!
//! It only says where new files go. Nothing here moves or deletes a file.

use std::path::{Path, PathBuf};

use lumenark_catalog::Catalog;
use lumenark_core::{FolderId, ProjectFolder};

use crate::error::ServiceError;
use crate::import::is_on_camera;
use crate::import::usb_camera::safe_file_name;
use crate::library::Library;

impl Library {
    /// Check a new folder on disk for a project, and create it. The folder around it must exist,
    /// because a drive that is not connected would otherwise look like a new folder.
    pub(super) fn prepare_project_folder(
        &self,
        catalog: &Catalog,
        project: FolderId,
        folder: &ProjectFolder,
    ) -> Result<(), ServiceError> {
        check_names(folder)?;
        let path = &folder.path;
        if !path.is_absolute() {
            return Err(ServiceError::RelativeDestination);
        }
        if is_on_camera(path) {
            return Err(ServiceError::DestinationOnCamera);
        }
        let real = real_path(path);
        for (other, used) in catalog.project_folders()? {
            let used = real_path(&used.path);
            if other != project && (real.starts_with(&used) || used.starts_with(&real)) {
                let other = self.folders.iter().find(|folder| folder.id == other);
                let project = other.map(|other| other.name.clone()).unwrap_or_default();
                return Err(ServiceError::ProjectFolderUsed { project });
            }
        }
        if path.is_dir() {
            return Ok(());
        }
        if !path.parent().is_some_and(Path::is_dir) {
            return Err(ServiceError::ProjectFolderMissing(path.clone()));
        }
        Ok(std::fs::create_dir(path)?)
    }
}

/// The subfolders need names that work on all systems, and must be different ones.
fn check_names(folder: &ProjectFolder) -> Result<(), ServiceError> {
    let [originals, exports] = [&folder.originals, &folder.exports];
    let is_valid = |name: &str| safe_file_name(name) == name && !name.starts_with(['.', ' ']);
    if is_valid(originals)
        && is_valid(exports)
        && originals.to_lowercase() != exports.to_lowercase()
    {
        Ok(())
    } else {
        Err(ServiceError::ProjectFolderNames)
    }
}

/// The path without links, and with the case of letters that the disk has. The end of it does
/// not have to exist.
fn real_path(path: &Path) -> PathBuf {
    for known in path.ancestors() {
        if let Ok(real) = known.canonicalize()
            && let Ok(rest) = path.strip_prefix(known)
        {
            // Joining an empty path would add a separator.
            return real.components().chain(rest.components()).collect();
        }
    }
    path.to_path_buf()
}

#[cfg(test)]
mod tests {
    use lumenark_core::ProjectSettings;

    use super::*;

    struct Setup {
        dir: tempfile::TempDir,
        catalog: Catalog,
        library: Library,
        projects: [FolderId; 2],
    }

    impl Setup {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let catalog = Catalog::open_or_create(&dir.path().join("c.lumcat")).unwrap();
            let mut library = Library::load(&catalog).unwrap();
            let projects =
                ["Smith", "Jones"].map(|name| library.create_project(&catalog, name).unwrap());
            Self {
                dir,
                catalog,
                library,
                projects,
            }
        }

        fn set(&mut self, project: usize, folder: ProjectFolder) -> Result<(), ServiceError> {
            let settings = ProjectSettings {
                disk_folder: Some(folder),
                ..ProjectSettings::default()
            };
            let id = self.projects[project];
            self.library
                .set_project_settings(&self.catalog, id, &settings)
        }

        fn folder(&self, name: &str) -> ProjectFolder {
            ProjectFolder::new(self.dir.path().join(name))
        }

        fn stored(&self, project: usize) -> Option<ProjectFolder> {
            let id = self.projects[project];
            let settings = self.library.project_settings(&self.catalog, id).unwrap();
            settings.and_then(|settings| settings.disk_folder)
        }
    }

    #[test]
    fn test_new_folder_is_created_without_subfolders() {
        let mut setup = Setup::new();
        let smith = setup.folder("smith");
        setup.set(0, smith.clone()).unwrap();
        assert_eq!(setup.stored(0), Some(smith.clone()));
        assert_eq!(std::fs::read_dir(&smith.path).unwrap().count(), 0);

        // A drive that is not connected is not created.
        let lost = setup.folder("drive/jones");
        let result = setup.set(1, lost.clone());
        assert!(
            matches!(result, Err(ServiceError::ProjectFolderMissing(path)) if path == lost.path)
        );
        assert!(!setup.dir.path().join("drive").exists());
        assert_eq!(setup.stored(1), None);
    }

    #[test]
    fn test_projects_have_separate_folders() {
        let mut setup = Setup::new();
        std::fs::create_dir_all(setup.dir.path().join("jobs/smith/inside")).unwrap();
        setup.set(0, setup.folder("jobs/smith")).unwrap();
        for name in ["jobs/smith", "jobs", "jobs/smith/inside", "jobs/smith/new"] {
            let result = setup.set(1, setup.folder(name));
            assert!(
                matches!(&result, Err(ServiceError::ProjectFolderUsed { project }) if project == "Smith"),
                "{name}: {result:?}"
            );
        }
        assert!(!setup.dir.path().join("jobs/smith/new").exists());
        // Similar names are not inside of each other.
        setup.set(1, setup.folder("jobs/smith 2")).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn test_links_to_the_folder_of_another_project() {
        let mut setup = Setup::new();
        setup.set(0, setup.folder("smith")).unwrap();
        let link = setup.folder("link");
        std::os::unix::fs::symlink(setup.dir.path().join("smith"), &link.path).unwrap();
        for folder in [link, setup.folder("link/new")] {
            let result = setup.set(1, folder);
            assert!(matches!(
                result,
                Err(ServiceError::ProjectFolderUsed { .. })
            ));
        }
    }

    #[test]
    fn test_invalid_folders() {
        let mut setup = Setup::new();
        let relative = setup.set(0, ProjectFolder::new("smith"));
        assert!(matches!(relative, Err(ServiceError::RelativeDestination)));
        let camera = setup.set(0, setup.folder("DCIM"));
        assert!(matches!(camera, Err(ServiceError::DestinationOnCamera)));
        for [originals, exports] in [
            ["", "Exports"],
            ["Same", "same"],
            ["a/b", "Exports"],
            ["Originals", ".."],
        ] {
            let folder = ProjectFolder {
                originals: originals.into(),
                exports: exports.into(),
                ..setup.folder("smith")
            };
            let result = setup.set(0, folder);
            assert!(matches!(result, Err(ServiceError::ProjectFolderNames)));
        }
        assert!(!setup.dir.path().join("smith").exists());
    }

    #[test]
    fn test_files_stay_and_undo_brings_the_folder_back() {
        let mut setup = Setup::new();
        let smith = setup.folder("smith");
        std::fs::create_dir(&smith.path).unwrap();
        let file = smith.path.join("a.jpg");
        std::fs::write(&file, "photo").unwrap();
        setup.set(0, smith.clone()).unwrap();

        let Setup {
            catalog,
            library,
            projects,
            ..
        } = &mut setup;
        library
            .rename_folder(catalog, projects[0], "Smith 2025")
            .unwrap();
        library.delete_folder(catalog, projects[0]).unwrap();
        assert_eq!(catalog.project_folders().unwrap(), []);
        library.undo(catalog).unwrap();
        assert_eq!(setup.stored(0), Some(smith.clone()));
        assert_eq!(std::fs::read(&file).unwrap(), b"photo");

        // Other settings can be changed while its drive is not connected.
        std::fs::rename(&smith.path, setup.dir.path().join("away")).unwrap();
        let settings = ProjectSettings {
            export_preset: Some("Web".into()),
            disk_folder: Some(smith.clone()),
            ..ProjectSettings::default()
        };
        let id = setup.projects[0];
        setup
            .library
            .set_project_settings(&setup.catalog, id, &settings)
            .unwrap();
        assert!(!smith.path.exists());
    }
}
