//! JPEG files that a camera saved together with a RAW photo. They are a part of the RAW photo and
//! no photos of their own.

use std::path::{Path, PathBuf};

use lumenark_core::{ImageId, ImageRef};
use rusqlite::{OptionalExtension, params};

use crate::error::CatalogError;
use crate::history::HistorySave;
use crate::sidecars::PhotoMetadata;
use crate::store::{Catalog, IMAGE_COLUMNS, image_from_row};
use crate::tree::FOLDERS;

/// A file that belongs to a photo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Companion {
    pub path: PathBuf,
    pub file_hash: String,
}

impl Catalog {
    pub fn companion_of(&self, photo: &Path) -> Result<Option<Companion>, CatalogError> {
        let sql = "SELECT path, file_hash FROM companions WHERE photo_path = ?1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let companion = statement.query_row([photo.to_string_lossy()], |row| {
            Ok(Companion {
                path: PathBuf::from(row.get::<_, String>(0)?),
                file_hash: row.get(1)?,
            })
        });
        Ok(companion.optional()?)
    }

    /// Set the companion of a photo and its virtual copies. Replaces another one.
    pub fn set_companion(&self, photo: &Path, companion: &Companion) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO companions (photo_path, path, file_hash) VALUES (?1, ?2, ?3)
             ON CONFLICT (photo_path) DO UPDATE SET path = ?2, file_hash = ?3",
            params![
                photo.to_string_lossy(),
                companion.path.to_string_lossy(),
                companion.file_hash
            ],
        )?;
        Ok(())
    }

    /// The photo that a file is the companion of.
    pub fn photo_with_companion(&self, path: &Path) -> Result<Option<ImageRef>, CatalogError> {
        self.find_with_companion("path", &path.to_string_lossy())
    }

    /// A photo that has a companion with this content.
    pub fn photo_with_companion_hash(
        &self,
        file_hash: &str,
    ) -> Result<Option<ImageRef>, CatalogError> {
        self.find_with_companion("file_hash", file_hash)
    }

    fn find_with_companion(
        &self,
        column: &'static str,
        value: &str,
    ) -> Result<Option<ImageRef>, CatalogError> {
        let mut statement = self.conn.prepare_cached(&format!(
            "SELECT {IMAGE_COLUMNS} FROM images
             WHERE path IN (SELECT photo_path FROM companions WHERE {column} = ?1)
             ORDER BY variant LIMIT 1"
        ))?;
        Ok(statement.query_row([value], image_from_row).optional()?)
    }

    /// Whether a file is a photo or the companion of one.
    pub fn has_file(&self, path: &Path) -> Result<bool, CatalogError> {
        let is_photo = self.find_by_path(path)?.is_some();
        Ok(is_photo || self.photo_with_companion(path)?.is_some())
    }

    /// Change the metadata of a photo, except for edits. Keywords are only added.
    pub fn change_metadata(
        &self,
        id: ImageId,
        metadata: &PhotoMetadata,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        self.set_metadata(id, metadata)?;
        tx.commit()?;
        Ok(())
    }

    /// Turn the photo `other` into the companion of `photo`, which gets the `metadata` and is in
    /// the folders of both. `edits` replaces its edits.
    pub fn combine_photos(
        &self,
        photo: ImageId,
        other: ImageId,
        metadata: &PhotoMetadata,
        edits: Option<&HistorySave>,
    ) -> Result<(), CatalogError> {
        let has_own_description =
            self.has_own_description(photo)? || self.has_own_description(other)?;
        let tx = self.write_transaction()?;
        let path = self.image(photo)?.path;
        let companion = self.image(other)?;
        self.set_metadata(photo, metadata)?;
        if has_own_description {
            self.mark_description_as_own(photo)?;
        }
        if let Some(edits) = edits {
            self.write_history(photo, edits)?;
        }
        FOLDERS.copy_links(self, other, photo)?;
        tx.execute("DELETE FROM images WHERE id = ?1", [other.to_string()])?;
        self.set_companion(
            &path,
            &Companion {
                path: companion.path,
                file_hash: companion.file_hash,
            },
        )?;
        tx.commit()?;
        Ok(())
    }

    /// Turn the companion of `photo` into the photo `other`, which starts with the `metadata` and
    /// is in the same folders.
    pub fn separate_photos(
        &self,
        photo: ImageId,
        other: &ImageRef,
        metadata: &PhotoMetadata,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let path = self.image(photo)?.path;
        let sql = "DELETE FROM companions WHERE photo_path = ?1";
        tx.execute(sql, [path.to_string_lossy()])?;
        self.insert_image(other)?;
        self.set_metadata(other.id, metadata)?;
        FOLDERS.copy_links(self, photo, other.id)?;
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageFormat;

    use super::*;

    fn photo(catalog: &Catalog, name: &str) -> ImageRef {
        let path = PathBuf::from(format!("/photos/{name}"));
        let hash = format!("hash of {name}");
        let image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, hash);
        catalog.insert_image(&image).unwrap();
        image
    }

    #[test]
    fn test_companions_follow_their_photo() {
        let catalog = Catalog::in_memory().unwrap();
        let raw = photo(&catalog, "a.cr3");
        let copy = catalog.create_variant(raw.id).unwrap();
        let companion = Companion {
            path: "/photos/a.jpg".into(),
            file_hash: "jpeg".into(),
        };
        catalog.set_companion(&raw.path, &companion).unwrap();
        assert_eq!(copy.companion, None);
        for id in [raw.id, copy.id] {
            let image = catalog.get_image(id).unwrap().0;
            assert_eq!(image.companion.as_ref(), Some(&companion.path));
        }
        assert!(catalog.has_file(&companion.path).unwrap());
        let owner = catalog.photo_with_companion_hash("jpeg").unwrap();
        assert_eq!(owner.unwrap().id, raw.id);

        let moved = Path::new("/moved/a.cr3");
        catalog.update_path(&raw.path, moved).unwrap();
        assert_eq!(catalog.companion_of(&raw.path).unwrap(), None);
        assert_eq!(catalog.companion_of(moved).unwrap().unwrap(), companion);

        // It stays as long as a virtual copy does.
        catalog.delete_images(&[raw.id]).unwrap();
        assert!(catalog.companion_of(moved).unwrap().is_some());
        catalog.delete_images(&[copy.id]).unwrap();
        assert!(!catalog.has_file(&companion.path).unwrap());
    }
}
