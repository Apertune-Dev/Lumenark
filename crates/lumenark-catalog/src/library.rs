//! Ratings, labels, flags, virtual folders, and keywords.

use std::collections::{HashMap, HashSet};

use lumenark_core::{
    ColorLabel, CustomFieldId, CustomMetadataField, CustomMetadataImportReport, EditGraph, Flag,
    Folder, FolderId, ImageId, ImageRef, Keyword, KeywordId, LensProfile, MAX_RATING,
    ProjectFolder, ProjectSettings, SharedKind, SmartRule, StartingDetail,
};
use rusqlite::{OptionalExtension, Row, ToSql, params};

use crate::error::CatalogError;
use crate::history::HistorySave;
use crate::sidecars::PhotoMetadata;
use crate::store::Catalog;
use crate::tree::{FOLDERS, KEYWORDS};

/// A photo to add to the library.
#[derive(Debug, Clone)]
pub struct NewPhoto {
    pub image: ImageRef,
    /// Names of nested virtual folders to put it in, inside the folder chosen for
    /// the import. They are created if necessary.
    pub subfolders: Vec<String>,
    /// What its sidecar and the file itself say. Only for photos that are new.
    pub metadata: PhotoMetadata,
    pub has_sidecar: bool,
    /// Whether `metadata` has a description that neither of them contains.
    pub has_own_description: bool,
    /// Keywords that the import adds, like those of `metadata`.
    pub added_keywords: Vec<Vec<String>>,
    /// Edits that the import adds, as a step that the user can undo.
    pub added_edits: Option<EditGraph>,
    /// Values of custom fields that the import adds where `custom_metadata` has none.
    pub added_custom_values: Vec<(CustomFieldId, String)>,
    /// What the photo starts with, if `metadata` has no edits.
    pub start: StartingDetail,
    pub start_lens: Option<LensProfile>,
    /// Supported custom definitions and values from the same sidecar or embedded XMP.
    pub custom_metadata: Vec<CustomMetadataField>,
}

/// The columns that [`project_settings_from_row`] reads.
pub(crate) const PROJECT_SETTINGS_COLUMNS: &str =
    "default_develop_preset, export_preset, watermark, disk_folder, originals_name, exports_name";

/// Read the settings of a project, which start at the column `first`.
pub(crate) fn project_settings_from_row(
    row: &Row<'_>,
    first: usize,
) -> rusqlite::Result<ProjectSettings> {
    let path: Option<String> = row.get(first + 3)?;
    let names: [Option<String>; 2] = [row.get(first + 4)?, row.get(first + 5)?];
    let [originals, exports] = names;
    Ok(ProjectSettings {
        default_develop_preset: row.get(first)?,
        export_preset: row.get(first + 1)?,
        watermark: row.get(first + 2)?,
        disk_folder: path.map(|path| {
            let usual = ProjectFolder::new(path);
            ProjectFolder {
                originals: originals.unwrap_or_else(|| usual.originals.clone()),
                exports: exports.unwrap_or_else(|| usual.exports.clone()),
                path: usual.path,
            }
        }),
    })
}

impl Catalog {
    /// Rate photos with 0 to 5 stars.
    pub fn set_rating(&self, ids: &[ImageId], rating: u8) -> Result<(), CatalogError> {
        self.check_may_change(ids, SharedKind::Rating)?;
        self.set_column("rating", ids, rating.min(MAX_RATING))
    }

    pub fn set_label(
        &self,
        ids: &[ImageId],
        label: Option<ColorLabel>,
    ) -> Result<(), CatalogError> {
        self.check_may_change(ids, SharedKind::ColorTag)?;
        self.set_column("label", ids, label.map(ColorLabel::as_str))
    }

    pub fn set_flag(&self, ids: &[ImageId], flag: Flag) -> Result<(), CatalogError> {
        self.check_may_change(ids, SharedKind::Photo)?;
        self.set_column("flag", ids, flag.as_number())
    }

    fn set_column(
        &self,
        column: &'static str,
        ids: &[ImageId],
        value: impl ToSql,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let mut statement =
            tx.prepare(&format!("UPDATE images SET {column} = ?1 WHERE id = ?2"))?;
        for id in ids {
            if statement.execute(params![value, id.to_string()])? == 0 {
                return Err(CatalogError::ImageNotFound(id.to_string()));
            }
        }
        drop(statement);
        tx.commit()?;
        Ok(())
    }

    /// All virtual folders, sorted by name.
    pub fn folders(&self) -> Result<Vec<Folder>, CatalogError> {
        let mut statement = self.conn.prepare(
            "SELECT id, parent_id, name, rule, is_project FROM folders ORDER BY name COLLATE NOCASE, id",
        )?;
        let mut rows = statement.query([])?;
        let mut folders = Vec::new();
        while let Some(row) = rows.next()? {
            let rule: Option<String> = row.get(3)?;
            folders.push(Folder {
                id: FolderId(row.get(0)?),
                parent: row.get::<_, Option<i64>>(1)?.map(FolderId),
                name: row.get(2)?,
                rule: rule.map(|rule| serde_json::from_str(&rule)).transpose()?,
                is_project: row.get::<_, i64>(4)? != 0,
            });
        }
        Ok(folders)
    }

    /// The photos directly in each virtual folder. Empty folders are left out.
    pub fn folder_contents(&self) -> Result<HashMap<FolderId, HashSet<ImageId>>, CatalogError> {
        let contents = FOLDERS.contents(self)?.into_iter();
        Ok(contents
            .map(|(id, images)| (FolderId(id), images))
            .collect())
    }

    /// Create a virtual folder. Adds a number if the name is taken.
    pub fn create_folder(
        &self,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<FolderId, CatalogError> {
        let tx = self.write_transaction()?;
        self.check_folder(parent)?;
        let id = self.insert_folder(parent, name)?;
        tx.commit()?;
        Ok(id)
    }

    /// Create a top-level project. Projects are folders with `is_project = 1`
    /// and no parent. Adds a number if the name is taken.
    pub fn create_project(&self, name: &str) -> Result<FolderId, CatalogError> {
        let tx = self.write_transaction()?;
        let id = self.insert_project(name)?;
        tx.commit()?;
        Ok(id)
    }

    /// Like [`Self::create_project`], as a part of another change.
    pub(crate) fn insert_project(&self, name: &str) -> Result<FolderId, CatalogError> {
        self.conn.execute(
            "INSERT INTO folders (parent_id, name, is_project) VALUES (NULL, ?1, 1)",
            [FOLDERS.free_name(self, None, name)?],
        )?;
        Ok(FolderId(self.conn.last_insert_rowid()))
    }

    /// Read the settings of a project. Returns `None` if the folder is not
    /// a project or has no settings row yet.
    pub fn project_settings(&self, id: FolderId) -> Result<Option<ProjectSettings>, CatalogError> {
        if !self.is_project(id)? {
            return Ok(None);
        }
        let sql =
            format!("SELECT {PROJECT_SETTINGS_COLUMNS} FROM project_settings WHERE folder_id = ?1");
        let mut statement = self.conn.prepare_cached(&sql)?;
        let row = statement.query_row([id.0], |row| project_settings_from_row(row, 0));
        Ok(row.optional()?)
    }

    /// Write the settings of a project. Creates or replaces the row.
    pub fn set_project_settings(
        &self,
        id: FolderId,
        settings: &ProjectSettings,
    ) -> Result<(), CatalogError> {
        if !self.is_project(id)? {
            return Err(CatalogError::EntryNotFound);
        }
        let tx = self.write_transaction()?;
        self.write_project_settings(id, settings)?;
        tx.commit()?;
        Ok(())
    }

    /// Replace the settings of a project, as a part of another change.
    pub(crate) fn write_project_settings(
        &self,
        id: FolderId,
        settings: &ProjectSettings,
    ) -> Result<(), CatalogError> {
        let folder = settings.disk_folder.as_ref();
        self.conn.execute(
            &format!(
                "INSERT OR REPLACE INTO project_settings (folder_id, {PROJECT_SETTINGS_COLUMNS})
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)"
            ),
            params![
                id.0,
                settings.default_develop_preset,
                settings.export_preset,
                settings.watermark,
                folder.map(|folder| folder.path.to_string_lossy()),
                folder.map(|folder| &folder.originals),
                folder.map(|folder| &folder.exports),
            ],
        )?;
        Ok(())
    }

    /// The folders on disk of all projects that have one.
    pub fn project_folders(&self) -> Result<Vec<(FolderId, ProjectFolder)>, CatalogError> {
        let sql = format!(
            "SELECT id, {PROJECT_SETTINGS_COLUMNS} FROM project_settings JOIN folders ON folder_id = id
             WHERE disk_folder IS NOT NULL ORDER BY id"
        );
        let mut statement = self.conn.prepare_cached(&sql)?;
        let rows = statement.query_map([], |row| {
            let settings = project_settings_from_row(row, 1)?;
            Ok((FolderId(row.get(0)?), settings.disk_folder))
        })?;
        let folders: Vec<_> = rows.collect::<Result<_, _>>()?;
        Ok(folders
            .into_iter()
            .filter_map(|(id, folder)| Some((id, folder?)))
            .collect())
    }

    /// Change the name of an export preset in all projects that use it.
    pub fn rename_export_preset(&self, old_name: &str, new_name: &str) -> Result<(), CatalogError> {
        let sql = "UPDATE project_settings SET export_preset = ?2 WHERE export_preset = ?1";
        self.conn.execute(sql, [old_name, new_name])?;
        Ok(())
    }

    /// Change the name of a develop preset in all projects that use it.
    pub fn rename_develop_preset(
        &self,
        old_name: &str,
        new_name: &str,
    ) -> Result<(), CatalogError> {
        let sql = "UPDATE project_settings SET default_develop_preset = ?2
                   WHERE default_develop_preset = ?1";
        self.conn.execute(sql, [old_name, new_name])?;
        Ok(())
    }

    /// Create a smart folder. Adds a number if the name is taken.
    pub fn create_smart_folder(
        &self,
        parent: Option<FolderId>,
        name: &str,
        rule: &SmartRule,
    ) -> Result<FolderId, CatalogError> {
        let tx = self.write_transaction()?;
        let id = self.insert_folder(parent, name)?;
        self.store_rule(id, rule)?;
        tx.commit()?;
        Ok(id)
    }

    /// Change which photos a smart folder contains.
    pub fn set_rule(&self, id: FolderId, rule: &SmartRule) -> Result<(), CatalogError> {
        if self.is_smart(id)? {
            self.store_rule(id, rule)
        } else {
            // Its photos would not be visible any more.
            Err(CatalogError::EntryNotFound)
        }
    }

    fn store_rule(&self, id: FolderId, rule: &SmartRule) -> Result<(), CatalogError> {
        self.conn.execute(
            "UPDATE folders SET rule = ?1 WHERE id = ?2",
            params![serde_json::to_string(rule)?, id.0],
        )?;
        Ok(())
    }

    /// Needs a transaction.
    fn insert_folder(
        &self,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<FolderId, CatalogError> {
        self.check_accepts_content(parent)?;
        let parent = parent.map(|id| id.0);
        let free_name = FOLDERS.free_name(self, parent, name)?;
        Ok(FolderId(FOLDERS.insert(self, parent, &free_name)?))
    }

    /// Fails if a folder does not exist.
    fn is_smart(&self, id: FolderId) -> Result<bool, CatalogError> {
        let sql = "SELECT rule IS NOT NULL FROM folders WHERE id = ?1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let is_smart = statement.query_row([id.0], |row| row.get(0));
        is_smart.optional()?.ok_or(CatalogError::EntryNotFound)
    }

    fn is_project(&self, id: FolderId) -> Result<bool, CatalogError> {
        let sql = "SELECT is_project FROM folders WHERE id = ?1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let is_project = statement.query_row([id.0], |row| row.get(0));
        is_project.optional()?.ok_or(CatalogError::EntryNotFound)
    }

    /// Nothing can be put into a smart folder.
    fn check_accepts_content(&self, folder: Option<FolderId>) -> Result<(), CatalogError> {
        match folder {
            Some(id) if self.is_smart(id)? => Err(CatalogError::SmartFolder),
            _ => Ok(()),
        }
    }

    /// Rename a virtual folder. Fails if its parent has another folder with this name.
    pub fn rename_folder(&self, id: FolderId, name: &str) -> Result<(), CatalogError> {
        self.check_folder_itself(id)?;
        FOLDERS.rename(self, id.0, name)
    }

    /// Put a virtual folder with its subfolders into another one, or at the top level.
    pub fn move_folder(&self, id: FolderId, parent: Option<FolderId>) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        self.check_accepts_content(parent)?;
        self.check_folder_itself(id)?;
        self.check_folder(parent)?;
        if parent.is_some() && self.is_project(id)? {
            return Err(CatalogError::ProjectNesting);
        }
        FOLDERS.move_to(self, id.0, parent.map(|id| id.0))?;
        tx.commit()?;
        Ok(())
    }

    /// Delete a virtual folder and its subfolders. The photos stay in the library.
    pub fn delete_folder(&self, id: FolderId) -> Result<(), CatalogError> {
        self.check_folder_itself(id)?;
        FOLDERS.delete(self, id.0)
    }

    /// Show photos in a virtual folder as well. They stay in their other folders.
    pub fn add_to_folder(&self, folder: FolderId, ids: &[ImageId]) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        self.check_accepts_content(Some(folder))?;
        self.check_folder(Some(folder))?;
        FOLDERS.link(self, folder.0, ids)?;
        tx.commit()?;
        Ok(())
    }

    /// Stop showing photos in virtual folders. They stay in the library.
    pub fn remove_from_folders(
        &self,
        folders: &[FolderId],
        ids: &[ImageId],
    ) -> Result<(), CatalogError> {
        for folder in folders {
            self.check_folder(Some(*folder))?;
        }
        let folders: Vec<_> = folders.iter().map(|id| id.0).collect();
        FOLDERS.unlink(self, &folders, ids)
    }

    /// All keywords, sorted by name.
    pub fn keywords(&self) -> Result<Vec<Keyword>, CatalogError> {
        let mut statement = self
            .conn
            .prepare("SELECT id, parent_id, name FROM keywords ORDER BY name COLLATE NOCASE, id")?;
        let keywords = statement.query_map([], |row| {
            Ok(Keyword {
                id: KeywordId(row.get(0)?),
                parent: row.get::<_, Option<i64>>(1)?.map(KeywordId),
                name: row.get(2)?,
            })
        })?;
        Ok(keywords.collect::<Result<_, _>>()?)
    }

    /// The photos with each keyword, without those that only have one inside of it.
    pub fn keyword_contents(&self) -> Result<HashMap<KeywordId, HashSet<ImageId>>, CatalogError> {
        let contents = KEYWORDS.contents(self)?.into_iter();
        Ok(contents
            .map(|(id, images)| (KeywordId(id), images))
            .collect())
    }

    /// Get the keyword with a path like `Places/Europe/France`, which starts in
    /// `parent`. Creates what does not exist yet.
    pub fn create_keyword(
        &self,
        parent: Option<KeywordId>,
        path: &str,
    ) -> Result<KeywordId, CatalogError> {
        let tx = self.write_transaction()?;
        let id = self.keyword_with_names(parent, path.split('/'))?;
        let id = id.ok_or(CatalogError::InvalidKeyword)?;
        tx.commit()?;
        Ok(id)
    }

    /// Get or create a keyword as a part of another change. `None` if all names are empty.
    pub(crate) fn keyword_with_names<'a>(
        &self,
        parent: Option<KeywordId>,
        names: impl Iterator<Item = &'a str>,
    ) -> Result<Option<KeywordId>, CatalogError> {
        let mut node = parent.map(|id| id.0);
        let mut has_name = false;
        for name in names.map(str::trim).filter(|name| !name.is_empty()) {
            // Paths would not find it otherwise.
            let name = &name.replace('/', "-");
            node = Some(match KEYWORDS.find(self, node, name)? {
                Some(existing) => existing,
                None => KEYWORDS.insert(self, node, name)?,
            });
            has_name = true;
        }
        Ok(node.filter(|_| has_name).map(KeywordId))
    }

    pub(crate) fn link_keyword(&self, id: KeywordId, image: ImageId) -> Result<(), CatalogError> {
        KEYWORDS.link(self, id.0, &[image])
    }

    /// Rename a keyword. Fails if its parent has another keyword with this name.
    pub fn rename_keyword(&self, id: KeywordId, name: &str) -> Result<(), CatalogError> {
        if name.trim().is_empty() || name.contains('/') {
            return Err(CatalogError::InvalidKeyword);
        }
        KEYWORDS.rename(self, id.0, name.trim())
    }

    /// Put a keyword with everything inside of it into another one.
    pub fn move_keyword(
        &self,
        id: KeywordId,
        parent: Option<KeywordId>,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        KEYWORDS.move_to(self, id.0, parent.map(|id| id.0))?;
        tx.commit()?;
        Ok(())
    }

    /// Replace a keyword by another one. The keywords inside of it are moved.
    pub fn merge_keyword(&self, from: KeywordId, into: KeywordId) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        KEYWORDS.merge(self, from.0, into.0)?;
        tx.commit()?;
        Ok(())
    }

    /// Delete a keyword and everything inside of it, also from all photos.
    pub fn delete_keyword(&self, id: KeywordId) -> Result<(), CatalogError> {
        KEYWORDS.delete(self, id.0)
    }

    pub fn add_keyword(&self, id: KeywordId, images: &[ImageId]) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        self.check_may_change(images, SharedKind::Keyword)?;
        KEYWORDS.link(self, id.0, images)?;
        tx.commit()?;
        Ok(())
    }

    pub fn remove_keywords(
        &self,
        keywords: &[KeywordId],
        images: &[ImageId],
    ) -> Result<(), CatalogError> {
        let keywords: Vec<_> = keywords.iter().map(|id| id.0).collect();
        self.check_may_change(images, SharedKind::Keyword)?;
        KEYWORDS.unlink(self, &keywords, images)
    }

    /// Add imported photos, all or none of them. Photos whose file is in the
    /// library already keep their entry and are only added to the folders.
    pub fn add_photos(
        &self,
        photos: &[NewPhoto],
        folder: Option<FolderId>,
    ) -> Result<(), CatalogError> {
        self.add_photos_with_custom_metadata(photos, folder)
            .map(|_| ())
    }

    /// Add photos and their custom metadata atomically, returning per-field compatibility reports.
    pub fn add_photos_with_custom_metadata(
        &self,
        photos: &[NewPhoto],
        folder: Option<FolderId>,
    ) -> Result<CustomMetadataImportReport, CatalogError> {
        let tx = self.write_transaction()?;
        let mut report = CustomMetadataImportReport::default();
        // The user may have deleted the folder during the import, or lost the rights for it. The
        // photos are more important.
        let folder = match folder {
            Some(id) => match self
                .check_accepts_content(Some(id))
                .and_then(|()| self.check_folder(Some(id)))
            {
                Ok(()) => Some(id),
                Err(CatalogError::EntryNotFound | CatalogError::NotAllowed) => None,
                Err(e) => return Err(e),
            },
            None => None,
        };
        for photo in photos {
            let NewPhoto {
                image, subfolders, ..
            } = photo;
            let id = match self.find_by_path(&image.path)? {
                Some(existing) => existing.id,
                None => {
                    let edits = photo.metadata.edits.clone();
                    let mut graph = edits.unwrap_or_else(|| {
                        EditGraph::starting_with(image.id, photo.start)
                            .with_start_lens(photo.start_lens.clone())
                    });
                    // It can come from the catalog of another computer.
                    graph.image_id = image.id;
                    self.insert_image_with_graph(image, &graph)?;
                    self.set_metadata(image.id, &photo.metadata)?;
                    self.import_custom_metadata(image.id, &photo.custom_metadata, &mut report)?;
                    self.mark_sidecar_as_current(image.id, photo.has_sidecar)?;
                    if photo.has_own_description {
                        self.mark_description_as_own(image.id)?;
                    }
                    self.add_to_new_photo(photo)?;
                    image.id
                }
            };
            let mut target = folder;
            for name in subfolders {
                target = Some(self.folder_for_photos(target, name)?);
            }
            if let Some(target) = target {
                FOLDERS.link(self, target.0, &[id])?;
            }
        }
        tx.commit()?;
        Ok(report)
    }

    /// Add the keywords, custom values, and edits of the import, which its sidecar does not contain.
    fn add_to_new_photo(&self, photo: &NewPhoto) -> Result<(), CatalogError> {
        let id = photo.image.id;
        self.fill_new_photo(id, &photo.added_custom_values)?;
        for names in &photo.added_keywords {
            let names = names.iter().map(String::as_str);
            if let Some(keyword) = self.keyword_with_names(None, names)? {
                self.link_keyword(keyword, id)?;
            }
        }
        if let Some(edits) = &photo.added_edits {
            let mut edits = edits.clone();
            edits.image_id = id;
            let save = HistorySave {
                based_on: None,
                graph: &edits,
                position: 1,
                // The first entry is how the photo was before.
                new_entries: &[(1, None, edits.clone())],
                renamed: &[],
            };
            self.write_history(id, &save)?;
        }
        Ok(())
    }

    /// Find or create a folder. A smart folder with this name cannot be used, so
    /// a number is added.
    fn folder_for_photos(
        &self,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<FolderId, CatalogError> {
        let mut candidate = name.to_string();
        let mut number = 2;
        while let Some(id) = FOLDERS.find(self, parent.map(|id| id.0), &candidate)? {
            if !self.is_smart(FolderId(id))? {
                return Ok(FolderId(id));
            }
            candidate = format!("{name} {number}");
            number += 1;
        }
        self.insert_folder(parent, &candidate)
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageFormat;

    use super::*;

    fn image(name: &str) -> ImageRef {
        let path = format!("/photos/{name}").into();
        ImageRef::new(path, 60, 40, ImageFormat::Jpeg, format!("hash of {name}"))
    }

    fn catalog_with(names: &[&str]) -> (Catalog, Vec<ImageId>) {
        let catalog = Catalog::in_memory().unwrap();
        let ids = names.iter().map(|name| {
            let image = image(name);
            catalog.insert_image(&image).unwrap();
            image.id
        });
        let ids = ids.collect();
        (catalog, ids)
    }

    fn photos_in(catalog: &Catalog, folder: FolderId) -> HashSet<ImageId> {
        let mut contents = catalog.folder_contents().unwrap();
        contents.remove(&folder).unwrap_or_default()
    }

    #[test]
    fn test_rating_label_and_flag_are_saved() {
        let (catalog, ids) = catalog_with(&["a.jpg", "b.jpg", "c.jpg"]);
        catalog.set_rating(&ids[..2], 4).unwrap();
        catalog
            .set_label(&ids[..1], Some(ColorLabel::Green))
            .unwrap();
        catalog.set_flag(&ids[1..2], Flag::Reject).unwrap();

        let values = |id| {
            let image = catalog.get_image(id).unwrap().0;
            (image.rating, image.label, image.flag)
        };
        assert_eq!(values(ids[0]), (4, Some(ColorLabel::Green), Flag::None));
        assert_eq!(values(ids[1]), (4, None, Flag::Reject));
        assert_eq!(values(ids[2]), (0, None, Flag::None));

        // All or nothing.
        let unknown = [ids[2], ImageId::new()];
        assert!(catalog.set_rating(&unknown, 1).is_err());
        assert_eq!(values(ids[2]).0, 0);
    }

    #[test]
    fn test_a_photo_can_be_in_several_folders() {
        let (catalog, ids) = catalog_with(&["a.jpg", "b.jpg"]);
        let italy = catalog.create_folder(None, "Italy").unwrap();
        let best = catalog.create_folder(None, "Best").unwrap();
        catalog.add_to_folder(italy, &ids).unwrap();
        catalog.add_to_folder(best, &ids[..1]).unwrap();
        catalog.add_to_folder(best, &ids[..1]).unwrap(); // no effect

        assert_eq!(photos_in(&catalog, italy).len(), 2);
        assert_eq!(photos_in(&catalog, best), HashSet::from([ids[0]]));

        catalog.remove_from_folders(&[italy], &ids[..1]).unwrap();
        assert_eq!(photos_in(&catalog, italy), HashSet::from([ids[1]]));
        assert_eq!(photos_in(&catalog, best), HashSet::from([ids[0]]));
    }

    #[test]
    fn test_deleting_a_folder_keeps_photos() {
        let (catalog, ids) = catalog_with(&["a.jpg"]);
        let trips = catalog.create_folder(None, "Trips").unwrap();
        let italy = catalog.create_folder(Some(trips), "Italy").unwrap();
        catalog.add_to_folder(italy, &ids).unwrap();

        catalog.delete_folder(trips).unwrap();
        assert!(catalog.folders().unwrap().is_empty());
        assert!(catalog.folder_contents().unwrap().is_empty());
        assert_eq!(catalog.count().unwrap(), 1);
    }

    #[test]
    fn test_deleting_a_photo_removes_it_from_folders() {
        let (catalog, ids) = catalog_with(&["a.jpg"]);
        let folder = catalog.create_folder(None, "Trips").unwrap();
        catalog.add_to_folder(folder, &ids).unwrap();
        catalog.delete_images(&ids).unwrap();
        assert!(catalog.folder_contents().unwrap().is_empty());
    }

    #[test]
    fn test_folder_names_are_unique_within_their_parent() {
        let catalog = Catalog::in_memory().unwrap();
        let first = catalog.create_folder(None, "Italy").unwrap();
        let second = catalog.create_folder(None, "Italy").unwrap();
        catalog.create_folder(Some(first), "Italy").unwrap();

        let names: Vec<_> = catalog.folders().unwrap();
        let names: Vec<_> = names.iter().map(|folder| folder.name.as_str()).collect();
        assert_eq!(names, ["Italy", "Italy", "Italy 2"]);

        let result = catalog.rename_folder(second, "Italy");
        assert!(matches!(result, Err(CatalogError::NameExists(_))));
        catalog.rename_folder(second, "Italy 2").unwrap();
        catalog.rename_folder(second, "France").unwrap();
        let result = catalog.rename_folder(FolderId(99), "Spain");
        assert!(matches!(result, Err(CatalogError::EntryNotFound)));
    }

    #[test]
    fn test_virtual_copies_start_in_the_same_folders() {
        let (catalog, ids) = catalog_with(&["a.jpg"]);
        let folder = catalog.create_folder(None, "Italy").unwrap();
        catalog.add_to_folder(folder, &ids).unwrap();
        catalog.set_rating(&ids, 3).unwrap();

        let copy = catalog.create_variant(ids[0]).unwrap();
        assert_eq!(copy.rating, 3);
        assert!(photos_in(&catalog, folder).contains(&copy.id));
    }

    #[test]
    fn test_add_photos_creates_nested_folders() {
        let (catalog, ids) = catalog_with(&["a.jpg"]);
        let trips = catalog.create_folder(None, "Trips").unwrap();
        let new_photo = |name, subfolders: &[&str]| NewPhoto {
            image: image(name),
            subfolders: subfolders.iter().map(ToString::to_string).collect(),
            metadata: PhotoMetadata::default(),
            has_sidecar: false,
            has_own_description: false,
            added_custom_values: Vec::new(),
            added_keywords: Vec::new(),
            added_edits: None,
            start: StartingDetail::default(),
            start_lens: None,
            custom_metadata: Vec::new(),
        };
        let photos = [
            new_photo("a.jpg", &["Italy"]), // in the library already
            new_photo("b.jpg", &["Italy", "Rome"]),
            new_photo("c.jpg", &["Italy", "Rome"]),
            new_photo("d.jpg", &[]),
        ];
        catalog.add_photos(&photos, Some(trips)).unwrap();

        assert_eq!(catalog.count().unwrap(), 4);
        let folders = catalog.folders().unwrap();
        assert_eq!(folders.len(), 3);
        let id_of = |name: &str| folders.iter().find(|f| f.name == name).unwrap().id;
        assert_eq!(photos_in(&catalog, id_of("Italy")), HashSet::from([ids[0]]));
        assert_eq!(photos_in(&catalog, id_of("Rome")).len(), 2);
        assert_eq!(photos_in(&catalog, trips).len(), 1);

        // The folder was deleted during the import.
        catalog
            .add_photos(&[new_photo("e.jpg", &[])], Some(FolderId(99)))
            .unwrap();
        assert_eq!(catalog.count().unwrap(), 5);
    }

    #[test]
    fn test_moving_folders() {
        let (catalog, ids) = catalog_with(&["a.jpg"]);
        let trips = catalog.create_folder(None, "Trips").unwrap();
        let italy = catalog.create_folder(None, "Italy").unwrap();
        let rome = catalog.create_folder(Some(italy), "Rome").unwrap();
        catalog.add_to_folder(rome, &ids).unwrap();

        catalog.move_folder(italy, Some(trips)).unwrap();
        let parent = |id| {
            let folders = catalog.folders().unwrap();
            folders.into_iter().find(|f| f.id == id).unwrap().parent
        };
        assert_eq!(parent(italy), Some(trips));
        assert_eq!(parent(rome), Some(italy));
        assert_eq!(photos_in(&catalog, rome).len(), 1);

        // This would cut the folders off from the top level.
        for target in [trips, rome] {
            let result = catalog.move_folder(trips, Some(target));
            assert!(matches!(result, Err(CatalogError::InsideItself)));
        }
        catalog.create_folder(None, "Italy").unwrap();
        let result = catalog.move_folder(italy, None);
        assert!(matches!(result, Err(CatalogError::NameExists(_))));
        assert_eq!(parent(italy), Some(trips));
    }

    #[test]
    fn test_smart_folders_accept_no_content() {
        let (catalog, ids) = catalog_with(&["a.jpg"]);
        let mut rule = SmartRule::default();
        rule.filter.min_rating = 4;
        rule.filter.last_days = Some(30);
        let smart = catalog.create_smart_folder(None, "Best", &rule).unwrap();
        assert_eq!(catalog.folders().unwrap()[0].rule.as_ref(), Some(&rule));
        rule.filter.min_rating = 5;
        catalog.set_rule(smart, &rule).unwrap();
        assert_eq!(catalog.folders().unwrap()[0].rule.as_ref(), Some(&rule));

        let normal = catalog.create_folder(None, "Trips").unwrap();
        for result in [
            catalog.add_to_folder(smart, &ids),
            catalog.move_folder(normal, Some(smart)),
            catalog.create_folder(Some(smart), "Inside").map(|_| ()),
        ] {
            assert!(matches!(result, Err(CatalogError::SmartFolder)));
        }
        assert!(catalog.set_rule(normal, &rule).is_err());

        // An import that recreates folders finds the same one again.
        for name in ["b.jpg", "c.jpg"] {
            let photo = NewPhoto {
                image: image(name),
                subfolders: vec!["Best".into()],
                metadata: PhotoMetadata::default(),
                has_sidecar: false,
                has_own_description: false,
                added_custom_values: Vec::new(),
                added_keywords: Vec::new(),
                added_edits: None,
                start: StartingDetail::default(),
                start_lens: None,
                custom_metadata: Vec::new(),
            };
            catalog.add_photos(&[photo], None).unwrap();
        }
        let folders = catalog.folders().unwrap();
        assert_eq!(folders.len(), 3);
        assert_eq!(folders[1].name, "Best 2");
        assert_eq!(photos_in(&catalog, folders[1].id).len(), 2);
    }

    #[test]
    fn test_projects_stay_at_the_top_level() {
        let (catalog, _ids) = catalog_with(&["a.jpg"]);
        let project = catalog.create_project("Wedding").unwrap();
        let folder = catalog.create_folder(None, "Trips").unwrap();
        let subfolder = catalog.create_folder(Some(folder), "Italy").unwrap();

        // A project cannot be moved into a folder.
        for target in [folder, subfolder] {
            let result = catalog.move_folder(project, Some(target));
            assert!(matches!(result, Err(CatalogError::ProjectNesting)));
        }
        // A project can be moved to the top level (no-op, already there).
        assert!(catalog.move_folder(project, None).is_ok());
        // A regular folder can be moved into a project.
        assert!(catalog.move_folder(folder, Some(project)).is_ok());
        // A regular folder can still be moved into another regular folder.
        let another = catalog.create_folder(None, "Another").unwrap();
        assert!(catalog.move_folder(subfolder, Some(another)).is_ok());
    }

    #[test]
    fn test_project_settings_round_trip() {
        let (catalog, _ids) = catalog_with(&["a.jpg"]);
        let project = catalog.create_project("Wedding").unwrap();
        let folder = catalog.create_folder(None, "Trips").unwrap();

        // No settings yet.
        assert_eq!(catalog.project_settings(project).unwrap(), None);

        // Non-project folders have no settings.
        assert_eq!(catalog.project_settings(folder).unwrap(), None);
        let settings = ProjectSettings {
            default_develop_preset: Some("Portrait".into()),
            export_preset: Some("Web".into()),
            watermark: Some("{\"text\":\"© 2025\"}".into()),
            disk_folder: Some(ProjectFolder {
                originals: "Raw".into(),
                ..ProjectFolder::new("/photos/wedding")
            }),
        };
        assert!(catalog.set_project_settings(folder, &settings).is_err());

        // Write and read back.
        catalog.set_project_settings(project, &settings).unwrap();
        assert_eq!(
            catalog.project_settings(project).unwrap(),
            Some(settings.clone())
        );
        let folder = settings.disk_folder.clone().unwrap();
        assert_eq!(catalog.project_folders().unwrap(), [(project, folder)]);

        // Update (upsert).
        let updated = ProjectSettings {
            default_develop_preset: Some("Landscape".into()),
            ..ProjectSettings::default()
        };
        catalog.set_project_settings(project, &updated).unwrap();
        assert_eq!(catalog.project_settings(project).unwrap(), Some(updated));
        assert_eq!(catalog.project_folders().unwrap(), []);
    }

    /// Paths of all keywords with their number of photos.
    fn keyword_paths(catalog: &Catalog) -> Vec<(String, usize)> {
        let keywords = catalog.keywords().unwrap();
        let contents = catalog.keyword_contents().unwrap();
        let path = |keyword: &Keyword| {
            let mut names = vec![keyword.name.clone()];
            let mut parent = keyword.parent;
            while let Some(id) = parent {
                let keyword = keywords.iter().find(|k| k.id == id).unwrap();
                names.insert(0, keyword.name.clone());
                parent = keyword.parent;
            }
            let count = contents.get(&keyword.id).map_or(0, HashSet::len);
            (names.join("/"), count)
        };
        let mut paths: Vec<_> = keywords.iter().map(path).collect();
        paths.sort();
        paths
    }

    #[test]
    fn test_keyword_paths() {
        let (catalog, ids) = catalog_with(&["a.jpg"]);
        let paris = catalog.create_keyword(None, "Places/France/Paris").unwrap();
        assert_eq!(
            catalog
                .create_keyword(None, " places / FRANCE/paris/")
                .unwrap(),
            paris
        );
        let france = catalog.create_keyword(None, "Places/France").unwrap();
        let lyon = catalog.create_keyword(Some(france), "Lyon").unwrap();
        catalog.add_keyword(paris, &ids).unwrap();
        catalog.add_keyword(lyon, &ids).unwrap();
        catalog.remove_keywords(&[lyon], &ids).unwrap();
        assert_eq!(catalog.keywords().unwrap().len(), 4);

        catalog.rename_keyword(france, "French Republic").unwrap();
        catalog.rename_keyword(paris, "PARIS").unwrap();
        let expected = ["", "/French Republic", "/French Republic/Lyon"];
        let mut expected = expected.map(|p| (format!("Places{p}"), 0)).to_vec();
        expected.push(("Places/French Republic/PARIS".into(), 1));
        assert_eq!(keyword_paths(&catalog), expected);

        for path in ["", " / ", "/"] {
            assert!(catalog.create_keyword(Some(france), path).is_err());
        }
        assert!(catalog.rename_keyword(paris, "a/b").is_err());
        assert!(catalog.rename_keyword(paris, "lyon").is_err());
    }

    #[test]
    fn test_merging_keywords() {
        let (catalog, ids) = catalog_with(&["a.jpg", "b.jpg", "c.jpg"]);
        let add = |path: &str, ids: &[ImageId]| {
            let id = catalog.create_keyword(None, path).unwrap();
            catalog.add_keyword(id, ids).unwrap();
            id
        };
        let france = add("France", &ids[..1]);
        add("France/Paris", &ids[..2]);
        add("France/Lyon", &ids[..1]);
        let frankreich = add("Frankreich", &ids[..2]);
        add("Frankreich/Paris/Louvre", &ids[2..]);
        let paris = add("Frankreich/Paris", &ids[1..]);

        assert!(catalog.merge_keyword(frankreich, paris).is_err());
        catalog.merge_keyword(frankreich, france).unwrap();
        let expected = [
            ("France", 2),
            ("France/Lyon", 1),
            ("France/Paris", 3),
            ("France/Paris/Louvre", 1),
        ];
        let expected = expected.map(|(path, count)| (path.to_string(), count));
        assert_eq!(keyword_paths(&catalog), expected);
    }

    #[test]
    fn test_merging_a_keyword_into_its_parent() {
        let (catalog, ids) = catalog_with(&["a.jpg", "b.jpg"]);
        let id = |path| catalog.create_keyword(None, path).unwrap();
        catalog.add_keyword(id("A/B/B"), &ids[..1]).unwrap();
        catalog.add_keyword(id("A/B/B/C"), &ids[1..]).unwrap();
        catalog.merge_keyword(id("A/B"), id("A")).unwrap();
        let expected = [("A", 0), ("A/B", 1), ("A/B/C", 1)];
        let expected = expected.map(|(path, count)| (path.to_string(), count));
        assert_eq!(keyword_paths(&catalog), expected);
    }

    #[test]
    fn test_deleting_photos() {
        let (catalog, ids) = catalog_with(&["a.jpg", "b.jpg"]);
        let copy = catalog.create_variant(ids[0]).unwrap();
        let unknown = [ids[0], ImageId::new()];
        assert!(catalog.delete_images(&unknown).is_err());
        assert_eq!(catalog.count().unwrap(), 3);

        // The virtual copy is still found, so its file is not imported again.
        catalog.delete_images(&ids).unwrap();
        let found = catalog.find_by_hash("hash of a.jpg").unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].id, copy.id);
    }
}
