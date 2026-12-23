//! Ratings, labels, flags, and virtual folders.

use std::collections::{HashMap, HashSet};

use lumenark_core::{ColorLabel, EditGraph, Flag, Folder, FolderId, ImageId, ImageRef, MAX_RATING};
use rusqlite::{OptionalExtension, ToSql, params};

use crate::error::CatalogError;
use crate::store::Catalog;

/// A photo to add to the library.
#[derive(Debug, Clone)]
pub struct NewPhoto {
    pub image: ImageRef,
    /// Names of nested virtual folders to put it in, inside the folder chosen for
    /// the import. They are created if necessary.
    pub subfolders: Vec<String>,
}

impl Catalog {
    /// Rate photos with 0 to 5 stars.
    pub fn set_rating(&self, ids: &[ImageId], rating: u8) -> Result<(), CatalogError> {
        self.set_column("rating", ids, rating.min(MAX_RATING))
    }

    pub fn set_label(
        &self,
        ids: &[ImageId],
        label: Option<ColorLabel>,
    ) -> Result<(), CatalogError> {
        self.set_column("label", ids, label.map(ColorLabel::as_str))
    }

    pub fn set_flag(&self, ids: &[ImageId], flag: Flag) -> Result<(), CatalogError> {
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
        let mut statement = self
            .conn
            .prepare("SELECT id, parent_id, name FROM folders ORDER BY name COLLATE NOCASE, id")?;
        let folders = statement.query_map([], |row| {
            Ok(Folder {
                id: FolderId(row.get(0)?),
                parent: row.get::<_, Option<i64>>(1)?.map(FolderId),
                name: row.get(2)?,
            })
        })?;
        Ok(folders.collect::<Result<_, _>>()?)
    }

    /// The photos directly in each virtual folder. Empty folders are left out.
    pub fn folder_contents(&self) -> Result<HashMap<FolderId, HashSet<ImageId>>, CatalogError> {
        let mut statement = self
            .conn
            .prepare("SELECT folder_id, image_id FROM folder_images")?;
        let mut rows = statement.query([])?;
        let mut contents: HashMap<FolderId, HashSet<ImageId>> = HashMap::new();
        while let Some(row) = rows.next()? {
            let image = crate::store::image_id(&row.get::<_, String>(1)?)?;
            contents
                .entry(FolderId(row.get(0)?))
                .or_default()
                .insert(image);
        }
        Ok(contents)
    }

    /// Create a virtual folder. Adds a number if the name is taken.
    pub fn create_folder(
        &self,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<FolderId, CatalogError> {
        let mut free_name = name.to_string();
        let mut number = 2;
        while self.find_folder(parent, &free_name)?.is_some() {
            free_name = format!("{name} {number}");
            number += 1;
        }
        self.insert_folder(parent, &free_name)
    }

    fn insert_folder(
        &self,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<FolderId, CatalogError> {
        self.conn.execute(
            "INSERT INTO folders (parent_id, name) VALUES (?1, ?2)",
            params![parent.map(|id| id.0), name],
        )?;
        Ok(FolderId(self.conn.last_insert_rowid()))
    }

    fn find_folder(
        &self,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<Option<FolderId>, CatalogError> {
        let id = self
            .conn
            .query_row(
                "SELECT id FROM folders WHERE parent_id IS ?1 AND name = ?2",
                params![parent.map(|id| id.0), name],
                |row| row.get(0),
            )
            .optional()?;
        Ok(id.map(FolderId))
    }

    /// Rename a virtual folder. Fails if its parent has another folder with this name.
    pub fn rename_folder(&self, id: FolderId, name: &str) -> Result<(), CatalogError> {
        let parent: Option<i64> = self
            .conn
            .query_row(
                "SELECT parent_id FROM folders WHERE id = ?1",
                [id.0],
                |row| row.get(0),
            )
            .optional()?
            .ok_or(CatalogError::FolderNotFound)?;
        if self
            .find_folder(parent.map(FolderId), name)?
            .is_some_and(|other| other != id)
        {
            return Err(CatalogError::FolderExists(name.to_string()));
        }
        self.conn.execute(
            "UPDATE folders SET name = ?1 WHERE id = ?2",
            params![name, id.0],
        )?;
        Ok(())
    }

    /// Delete a virtual folder and its subfolders. The photos stay in the library.
    pub fn delete_folder(&self, id: FolderId) -> Result<(), CatalogError> {
        self.conn
            .execute("DELETE FROM folders WHERE id = ?1", [id.0])?;
        Ok(())
    }

    /// Show photos in a virtual folder as well. They stay in their other folders.
    pub fn add_to_folder(&self, folder: FolderId, ids: &[ImageId]) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        self.insert_into_folder(folder, ids)?;
        tx.commit()?;
        Ok(())
    }

    fn insert_into_folder(&self, folder: FolderId, ids: &[ImageId]) -> Result<(), CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "INSERT INTO folder_images (folder_id, image_id) VALUES (?1, ?2)
             ON CONFLICT DO NOTHING",
        )?;
        for id in ids {
            statement.execute(params![folder.0, id.to_string()])?;
        }
        Ok(())
    }

    /// Stop showing photos in a virtual folder. They stay in the library.
    pub fn remove_from_folder(
        &self,
        folder: FolderId,
        ids: &[ImageId],
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let mut statement =
            tx.prepare("DELETE FROM folder_images WHERE folder_id = ?1 AND image_id = ?2")?;
        for id in ids {
            statement.execute(params![folder.0, id.to_string()])?;
        }
        drop(statement);
        tx.commit()?;
        Ok(())
    }

    /// Add imported photos, all or none of them. Photos whose file is in the
    /// library already keep their entry and are only added to the folders.
    pub fn add_photos(
        &self,
        photos: &[NewPhoto],
        folder: Option<FolderId>,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        // The user may have deleted the folder during the import.
        let folder = match folder {
            Some(id) if self.folder_exists(id)? => Some(id),
            _ => None,
        };
        for NewPhoto { image, subfolders } in photos {
            let id = match self.find_by_path(&image.path)? {
                Some(existing) => existing.id,
                None => {
                    self.insert_image_with_graph(image, &EditGraph::new(image.id))?;
                    image.id
                }
            };
            let mut target = folder;
            for name in subfolders {
                target = Some(match self.find_folder(target, name)? {
                    Some(existing) => existing,
                    None => self.insert_folder(target, name)?,
                });
            }
            if let Some(target) = target {
                self.insert_into_folder(target, &[id])?;
            }
        }
        tx.commit()?;
        Ok(())
    }

    fn folder_exists(&self, id: FolderId) -> Result<bool, CatalogError> {
        let mut statement = self
            .conn
            .prepare_cached("SELECT 1 FROM folders WHERE id = ?1")?;
        Ok(statement.exists([id.0])?)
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

        catalog.remove_from_folder(italy, &ids[..1]).unwrap();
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
        catalog.delete_image(ids[0]).unwrap();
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
        assert!(matches!(result, Err(CatalogError::FolderExists(_))));
        catalog.rename_folder(second, "Italy 2").unwrap();
        catalog.rename_folder(second, "France").unwrap();
        let result = catalog.rename_folder(FolderId(99), "Spain");
        assert!(matches!(result, Err(CatalogError::FolderNotFound)));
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
}
