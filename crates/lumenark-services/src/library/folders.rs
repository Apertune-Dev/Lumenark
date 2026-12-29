//! Folders, smart folders, and projects.

use lumenark_catalog::{Catalog, TreeKind};
use lumenark_core::{Folder, FolderId, ImageId, Place, ProjectSettings, SmartRule};

use super::changes::{
    differences, folder_changes, node_changes, photos_in, photos_without, remove,
};
use super::{Library, LibraryStepKind};
use crate::error::ServiceError;

impl Library {
    /// Show photos in a virtual folder as well. No file is moved.
    pub fn add_to_folder(
        &mut self,
        catalog: &Catalog,
        folder: FolderId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        self.link_folder(catalog, folder, ids, false)
    }

    fn link_folder(
        &mut self,
        catalog: &Catalog,
        folder: FolderId,
        ids: &[ImageId],
        joins_last: bool,
    ) -> Result<(), ServiceError> {
        let images = photos_without(self.contents.get(&folder), ids);
        catalog.add_to_folder(folder, ids)?;
        self.contents.entry(folder).or_default().extend(ids);
        let changes = folder_changes([(folder, images)], true);
        self.steps
            .record(catalog, LibraryStepKind::AddToFolder, changes, joins_last);
        Ok(())
    }

    /// Stop showing photos in a virtual folder and its subfolders. They stay in the
    /// library.
    pub fn remove_from_folder(
        &mut self,
        catalog: &Catalog,
        folder: FolderId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        let folders = self.with_subfolders(folder);
        let images = photos_in(&self.contents, &folders, ids);
        catalog.remove_from_folders(&folders, ids)?;
        remove(&mut self.contents, &folders, ids);
        let changes = folder_changes(images, false);
        self.steps
            .record(catalog, LibraryStepKind::RemoveFromFolder, changes, false);
        Ok(())
    }

    /// Create a virtual folder. Adds a number if the name is taken.
    pub fn create_folder(
        &mut self,
        catalog: &Catalog,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<FolderId, ServiceError> {
        self.change_folders(catalog, LibraryStepKind::CreateFolder, || {
            catalog.create_folder(parent, name)
        })
    }

    /// Show photos in a new folder at the top level, which is undone together.
    pub fn add_to_new_folder(
        &mut self,
        catalog: &Catalog,
        name: &str,
        ids: &[ImageId],
    ) -> Result<FolderId, ServiceError> {
        let id = self.create_folder(catalog, None, name)?;
        self.link_folder(catalog, id, ids, true)?;
        Ok(id)
    }

    /// Create a smart folder at the top level. Adds a number if the name is taken.
    ///
    /// The place of the rule must not be a smart folder.
    pub fn create_smart_folder(
        &mut self,
        catalog: &Catalog,
        name: &str,
        rule: &SmartRule,
    ) -> Result<FolderId, ServiceError> {
        self.check_rule(rule)?;
        self.change_folders(catalog, LibraryStepKind::CreateSmartFolder, || {
            catalog.create_smart_folder(None, name, rule)
        })
    }

    /// Create a top-level project. Adds a number if the name is taken.
    pub fn create_project(
        &mut self,
        catalog: &Catalog,
        name: &str,
    ) -> Result<FolderId, ServiceError> {
        self.change_folders(catalog, LibraryStepKind::CreateProject, || {
            catalog.create_project(name)
        })
    }

    /// All top-level projects, sorted by name.
    pub fn projects(&self) -> Vec<&Folder> {
        self.folders
            .iter()
            .filter(|folder| folder.is_project)
            .collect()
    }

    /// Read the settings of a project.
    pub fn project_settings(
        &self,
        catalog: &Catalog,
        id: FolderId,
    ) -> Result<Option<ProjectSettings>, ServiceError> {
        Ok(catalog.project_settings(id)?)
    }

    /// Write the settings of a project. A new folder on disk is checked and created before.
    pub fn set_project_settings(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        settings: &ProjectSettings,
    ) -> Result<(), ServiceError> {
        if let Some(folder) = &settings.disk_folder {
            let before = catalog.project_settings(id)?;
            // Its drive may not be connected while other settings are changed.
            if before.and_then(|before| before.disk_folder).as_ref() != Some(folder) {
                self.prepare_project_folder(catalog, id, folder)?;
            }
        }
        self.change_folders(catalog, LibraryStepKind::ProjectSettings, || {
            catalog.set_project_settings(id, settings)
        })
    }

    /// The top-level project that contains a place: the project itself, or the
    /// project above a folder (or smart folder) inside it. Places that are not
    /// folders, and folders outside any project, have no project.
    pub fn project_for_place(&self, place: &Place) -> Option<&Folder> {
        let Place::Folder(mut id) = *place else {
            return None;
        };
        loop {
            let folder = self.folders.iter().find(|f| f.id == id)?;
            if folder.is_project {
                return Some(folder);
            }
            id = folder.parent?;
        }
    }

    /// The settings of the project that contains a place, if any.
    pub fn project_settings_for_place(
        &self,
        catalog: &Catalog,
        place: &Place,
    ) -> Result<Option<ProjectSettings>, ServiceError> {
        let Some(project) = self.project_for_place(place) else {
            return Ok(None);
        };
        Ok(catalog.project_settings(project.id)?)
    }

    pub fn set_rule(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        rule: &SmartRule,
    ) -> Result<(), ServiceError> {
        self.check_rule(rule)?;
        self.change_folders(catalog, LibraryStepKind::ChangeSmartFolder, || {
            catalog.set_rule(id, rule)
        })
    }

    fn check_rule(&self, rule: &SmartRule) -> Result<(), ServiceError> {
        match self.rule_of(rule.place) {
            Some(_) => Err(ServiceError::NestedRule),
            None => Ok(()),
        }
    }

    /// Put a virtual folder into another one, or at the top level. No file is moved.
    pub fn move_folder(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        parent: Option<FolderId>,
    ) -> Result<(), ServiceError> {
        self.change_folders(catalog, LibraryStepKind::MoveFolder, || {
            catalog.move_folder(id, parent)
        })
    }

    pub fn rename_folder(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        name: &str,
    ) -> Result<(), ServiceError> {
        self.change_folders(catalog, LibraryStepKind::RenameFolder, || {
            catalog.rename_folder(id, name)
        })
    }

    /// Delete a virtual folder and its subfolders. The photos stay in the library.
    pub fn delete_folder(&mut self, catalog: &Catalog, id: FolderId) -> Result<(), ServiceError> {
        let before = catalog.tree_nodes(TreeKind::Folders)?;
        let contents = catalog.folder_contents()?;
        catalog.delete_folder(id)?;
        self.folders = catalog.folders()?;
        self.contents = catalog.folder_contents()?;
        let (removed, _) = differences(&contents, &self.contents);
        // Undone from the last to the first: photos need their folders.
        let mut changes = folder_changes(removed, false);
        changes.extend(node_changes(catalog, TreeKind::Folders, before)?);
        self.steps
            .record(catalog, LibraryStepKind::DeleteFolder, changes, false);
        Ok(())
    }
}
