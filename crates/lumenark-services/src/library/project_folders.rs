//! The folder on disk of a project (ADR-064).
//!
//! It only says where new files go. Nothing here moves or deletes a file.

use std::path::{Path, PathBuf};

use lumenark_catalog::Catalog;
use lumenark_core::{FolderId, Place, ProjectFolder};

use crate::error::ServiceError;
use crate::import::usb_camera::safe_file_name;
use crate::import::{Destination, is_on_camera};
use crate::library::Library;

/// A project with a folder on disk, as the place for new files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPlace {
    pub project: FolderId,
    pub folder: ProjectFolder,
}

impl ProjectPlace {
    /// The folder for imports and sessions. It may not exist yet, see [`prepare_new_files`].
    pub fn originals(&self) -> PathBuf {
        self.folder.path.join(&self.folder.originals)
    }

    /// The folder for exports. It may not exist yet, as above.
    pub fn exports(&self) -> PathBuf {
        self.folder.path.join(&self.folder.exports)
    }

    /// Where an import copies files to if nobody chose anything else. Their sources stay.
    pub fn destination(&self, by_date: bool) -> Destination {
        Destination {
            path: self.originals(),
            by_date,
            remove_source: false,
            project_folder: Some(self.folder.path.clone()),
        }
    }
}

/// Create a folder for new files if it belongs to a project. Fails if the folder of the project
/// itself is missing, which must not be created again: its drive may not be connected. Other
/// folders are not changed.
pub fn prepare_new_files(catalog: &Catalog, folder: &Path) -> Result<(), ServiceError> {
    if !folder.is_absolute() {
        return Ok(());
    }
    let real = real_path(folder);
    for (project, used) in catalog.project_folders()? {
        if !real.starts_with(real_path(&used.path)) {
            continue;
        }
        if !used.path.is_dir() {
            let folders = catalog.folders()?;
            let project = folders.into_iter().find(|folder| folder.id == project);
            return Err(ServiceError::ProjectFolderNotFound {
                project: project.map(|project| project.name).unwrap_or_default(),
                path: used.path,
            });
        }
        std::fs::create_dir_all(folder)?;
    }
    Ok(())
}

/// Folders for exports inside of `source`, which are not photos to import. Empty if the source
/// is such a folder itself.
pub fn export_folders_inside(
    catalog: &Catalog,
    source: &Path,
) -> Result<Vec<PathBuf>, ServiceError> {
    let folders = catalog.project_folders()?;
    if folders.is_empty() {
        return Ok(Vec::new());
    }
    let real = real_path(source);
    let exports = folders.into_iter().filter_map(|(_, folder)| {
        let exports = folder.path.join(folder.exports);
        let inside = real_path(&exports).strip_prefix(&real).ok()?.to_path_buf();
        let is_inside = exports.is_dir() && !inside.as_os_str().is_empty();
        is_inside.then(|| source.join(inside))
    });
    Ok(exports.collect())
}

/// Whether a file is in a folder, also if a link leads there.
pub(crate) fn is_inside(folder: &Path, file: &Path) -> bool {
    real_path(file).starts_with(real_path(folder))
}

impl Library {
    /// The folder on disk for new files of a virtual folder, if its project has one.
    pub fn project_place(
        &self,
        catalog: &Catalog,
        folder: Option<FolderId>,
    ) -> Result<Option<ProjectPlace>, ServiceError> {
        let place = folder.map(Place::Folder);
        let project = place.and_then(|place| self.project_for_place(&place));
        let Some(project) = project.map(|project| project.id) else {
            return Ok(None);
        };
        let settings = catalog.project_settings(project)?;
        let folder = settings.and_then(|settings| settings.disk_folder);
        Ok(folder.map(|folder| ProjectPlace { project, folder }))
    }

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

    #[test]
    fn test_place_for_new_files() {
        let mut setup = Setup::new();
        let (smith, jones) = (setup.projects[0], setup.projects[1]);
        let folder = setup.folder("smith");
        setup.set(0, folder.clone()).unwrap();
        let catalog = &setup.catalog;
        let inside = setup.library.create_folder(catalog, Some(smith), "Day 1");
        let inside = inside.unwrap();
        let place = |id| setup.library.project_place(catalog, id).unwrap();
        assert_eq!(place(None), None);
        assert_eq!(place(Some(jones)), None);
        let found = place(Some(inside)).unwrap();
        assert_eq!((found.project, &found.folder), (smith, &folder));
        let destination = found.destination(true);
        assert_eq!(destination.path, folder.path.join("Originals"));
        assert!(destination.by_date && !destination.remove_source);

        prepare_new_files(catalog, &destination.path).unwrap();
        assert!(destination.path.is_dir() && !found.exports().exists());
        // Others are left to whoever chose them.
        let other = setup.dir.path().join("other");
        prepare_new_files(catalog, &other).unwrap();
        assert!(!other.exists());

        // A disconnected drive must not get a new folder in its place.
        std::fs::remove_dir_all(&folder.path).unwrap();
        let result = prepare_new_files(catalog, &found.exports());
        assert!(
            matches!(&result, Err(ServiceError::ProjectFolderNotFound { project, path })
                if project == "Smith" && *path == folder.path),
            "{result:?}"
        );
        assert!(!folder.path.exists());
    }

    #[test]
    fn test_exports_are_not_photos_to_import() {
        let mut setup = Setup::new();
        let folder = setup.folder("smith");
        setup.set(0, folder.clone()).unwrap();
        let exports = folder.path.join("Exports");
        let inside = |source: &Path| export_folders_inside(&setup.catalog, source).unwrap();
        // It was not created yet.
        assert!(inside(&folder.path).is_empty());
        std::fs::create_dir_all(exports.join("web")).unwrap();
        assert_eq!(inside(&folder.path), std::slice::from_ref(&exports));
        assert_eq!(inside(setup.dir.path()), std::slice::from_ref(&exports));
        // The user wants these.
        assert!(inside(&exports).is_empty());
        assert!(inside(&exports.join("web")).is_empty());
        assert!(inside(&folder.path.join("Originals")).is_empty());
    }
}
