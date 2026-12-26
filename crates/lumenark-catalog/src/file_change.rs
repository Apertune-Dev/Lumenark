//! Letting a photo use the file of another one, which can be undone.

use std::path::{Path, PathBuf};

use lumenark_core::{ImageId, ImageRef};
use rusqlite::types::Value;
use rusqlite::{OptionalExtension, params, params_from_iter};

use crate::error::CatalogError;
use crate::kept_photos::KeptGroup;
use crate::store::Catalog;
use crate::undo::{LibraryChange, REMOVED_TABLES};

/// What the catalog knows from the file of a photo. The path comes first.
const FILE_COLUMNS: [&str; 11] = [
    "path",
    "filename",
    "format",
    "file_hash",
    "width",
    "height",
    "captured_at",
    "has_capture_time",
    "capture_time_details",
    "camera",
    "focus",
];

/// A photo that uses another file. Contains everything that the catalog knows from both files.
#[derive(Debug, Clone, PartialEq)]
pub struct FileChange {
    pub image: ImageId,
    /// Values of [`FILE_COLUMNS`].
    before: Vec<Value>,
    after: Vec<Value>,
}

impl Catalog {
    /// Remove the photos `removed`, let others use the file of a similar photo, and remember which ones
    /// all stay, all or nothing.
    ///
    /// Each of `replaced` has the path of the photo that stays, and that of the file to use. The photo
    /// that stays keeps its virtual copies, its edits, and what the user said about it. The other one
    /// is removed. Files on disk do not change. Returns what [`Self::undo`] needs.
    pub fn resolve_similar(
        &self,
        replaced: &[(PathBuf, PathBuf)],
        removed: &[ImageId],
        kept: &[KeptGroup],
    ) -> Result<Vec<LibraryChange>, CatalogError> {
        let tx = self.write_transaction()?;
        self.conn.execute_batch(REMOVED_TABLES)?;
        let mut changes = Vec::new();
        for (photo, file) in replaced {
            self.use_file_of(photo, file, &mut changes)?;
        }
        if !removed.is_empty() {
            changes.push(self.remove_in_transaction(removed.to_vec())?);
        }
        // About the files that the photos have now.
        self.keep_groups(kept, &mut changes)?;
        tx.commit()?;
        Ok(changes)
    }

    fn remove_in_transaction(&self, ids: Vec<ImageId>) -> Result<LibraryChange, CatalogError> {
        for id in &ids {
            if !self.move_to_removed(*id)? {
                return Err(CatalogError::ImageNotFound(id.to_string()));
            }
        }
        Ok(LibraryChange::Removed(ids))
    }

    fn use_file_of(
        &self,
        photo: &Path,
        file: &Path,
        changes: &mut Vec<LibraryChange>,
    ) -> Result<(), CatalogError> {
        let not_found = |path: &Path| CatalogError::ImageNotFound(path.display().to_string());
        let photos = self.list_variants(photo)?;
        let others = self.list_variants(file)?;
        let other = others.first().ok_or_else(|| not_found(file))?;
        if photos.is_empty() || photo == file {
            return Err(not_found(photo));
        }
        let new = self.file_values(other.id)?.ok_or_else(|| not_found(file))?;
        let mut before = Vec::new();
        for image in &photos {
            let values = self.file_values(image.id)?;
            before.push(values.ok_or_else(|| not_found(photo))?);
        }

        // It is deleted with the other photo, although the content stays in the library.
        let sql = "SELECT version, hash FROM perceptual_hashes WHERE file_hash = ?1";
        let known = self.conn.query_row(sql, [&other.file_hash], |row| {
            Ok([row.get::<_, Value>(0)?, row.get(1)?])
        });
        let known = known.optional()?;
        // Two photos cannot have the same file.
        let ids = others.iter().map(|image| image.id).collect();
        changes.push(self.remove_in_transaction(ids)?);
        for (image, before) in photos.iter().zip(before) {
            // An estimated time must not replace a known one.
            let mut after = new.clone();
            if keeps_time(image, other) {
                after[6..9].clone_from_slice(&before[6..9]);
            }
            let change = FileChange {
                image: image.id,
                before,
                after,
            };
            self.apply_file_change(&change, false)?;
            changes.push(LibraryChange::File(Box::new(change)));
        }
        if let Some([version, hash]) = known {
            let sql = "INSERT OR REPLACE INTO perceptual_hashes (file_hash, version, hash)
                       VALUES (?1, ?2, ?3)";
            self.conn
                .execute(sql, params![other.file_hash, version, hash])?;
        }
        Ok(())
    }

    fn file_values(&self, id: ImageId) -> Result<Option<Vec<Value>>, CatalogError> {
        let sql = format!(
            "SELECT {} FROM images WHERE id = ?1",
            FILE_COLUMNS.join(", ")
        );
        let mut statement = self.conn.prepare_cached(&sql)?;
        let values = statement.query_row([id.to_string()], |row| {
            (0..FILE_COLUMNS.len())
                .map(|index| row.get(index))
                .collect()
        });
        Ok(values.optional()?)
    }

    /// Returns whether the photo still had the expected file. Otherwise, nothing changes. Needs a
    /// transaction.
    pub(crate) fn apply_file_change(
        &self,
        change: &FileChange,
        is_undo: bool,
    ) -> Result<bool, CatalogError> {
        let (from, to) = if is_undo {
            (&change.after, &change.before)
        } else {
            (&change.before, &change.after)
        };
        let columns = FILE_COLUMNS.map(|column| format!("{column} = ?"));
        let sql = format!(
            "UPDATE images SET {} WHERE id = ? AND path IS ?",
            columns.join(", ")
        );
        let id = Value::from(change.image.to_string());
        let values = to.iter().chain([&id, &from[0]]);
        let count = self.conn.execute(&sql, params_from_iter(values))?;
        // The sidecar of the other file is not from this photo.
        let sql = "UPDATE sidecars SET change = change + 1, is_known = 0 WHERE image_id = ?1";
        if count > 0 {
            self.conn.execute(sql, [change.image.to_string()])?;
        }
        Ok(count > 0)
    }
}

/// Whether the photo keeps its capture time when it uses the file of the other one.
fn keeps_time(image: &ImageRef, other: &ImageRef) -> bool {
    use lumenark_core::CaptureTimeProvenance::User;

    let details = image.capture_time_details.as_ref();
    let is_from_user = details.is_some_and(|details| details.provenance == User);
    is_from_user || (image.has_capture_time && !other.has_capture_time)
}

#[cfg(test)]
mod tests {
    use lumenark_core::{EditGraph, Flag, ImageFormat};

    use super::*;

    fn insert(catalog: &Catalog, path: &str, width: u32) -> ImageId {
        let mut image = ImageRef::new(path.into(), width, 40, ImageFormat::Jpeg, path.into());
        image.captured_at = "2024-05-01T10:00:00".parse().ok();
        image.has_capture_time = width != 30;
        catalog.insert_image(&image).unwrap();
        image.id
    }

    fn paths(catalog: &Catalog) -> Vec<(ImageId, String)> {
        let images = catalog.list_images().unwrap().into_iter();
        let mut paths: Vec<_> = images
            .map(|image| (image.id, image.path.display().to_string()))
            .collect();
        paths.sort_by_key(|(id, path)| (path.clone(), id.to_string()));
        paths
    }

    fn everything(catalog: &Catalog) -> Vec<String> {
        let images = catalog.list_images().unwrap();
        let mut images: Vec<_> = images.iter().map(|image| format!("{image:?}")).collect();
        images.sort();
        images
    }

    #[test]
    fn test_photo_uses_the_file_of_another_one() {
        let catalog = Catalog::in_memory().unwrap();
        let photo = insert(&catalog, "/small.jpg", 60);
        let other = insert(&catalog, "/large.jpg", 600);
        let removed = insert(&catalog, "/third.jpg", 60);
        let copy = catalog.create_variant(photo).unwrap().id;
        let other_copy = catalog.create_variant(other).unwrap().id;
        let mut graph = EditGraph::new(photo);
        graph.geometry.size = [0.5, 0.5];
        catalog.update_edit_graph(photo, &graph).unwrap();
        catalog.set_rating(&[photo], 4).unwrap();
        catalog.set_flag(&[other], Flag::Pick).unwrap();
        for file in ["/small.jpg", "/large.jpg"] {
            catalog.set_perceptual_hash(file, None).unwrap();
        }
        let before = everything(&catalog);

        let replaced = [("/small.jpg".into(), "/large.jpg".into())];
        let changes = catalog.resolve_similar(&replaced, &[removed], &[]).unwrap();
        let after = paths(&catalog);
        assert_eq!(after.len(), 2);
        for id in [photo, copy] {
            let image = catalog.image(id).unwrap();
            assert_eq!(image.path, Path::new("/large.jpg"));
            assert_eq!((image.width, image.filename.as_str()), (600, "large.jpg"));
            assert_eq!(image.file_hash, "/large.jpg");
        }
        assert_eq!(catalog.image(photo).unwrap().rating, 4);
        let hashes = catalog.perceptual_hashes().unwrap();
        assert_eq!(hashes.into_keys().collect::<Vec<_>>(), ["/large.jpg"]);
        assert_eq!(catalog.get_image(photo).unwrap().1, graph);

        let changed = catalog.undo(&changes).unwrap();
        assert_eq!(changed.images.len(), 5);
        assert_eq!(everything(&catalog), before);
        assert_eq!(catalog.image(other_copy).unwrap().variant, 1);
        assert_eq!(catalog.image(other).unwrap().flag, Flag::Pick);
        assert_eq!(catalog.redo(&changes).unwrap().images.len(), 5);
        assert_eq!(paths(&catalog), after);
    }

    #[test]
    fn test_nothing_changes_after_an_error() {
        let catalog = Catalog::in_memory().unwrap();
        insert(&catalog, "/a.jpg", 60);
        insert(&catalog, "/b.jpg", 60);
        let before = paths(&catalog);
        let ok = ("/a.jpg".into(), "/b.jpg".into());
        for wrong in [
            ("/a.jpg", "/missing.jpg"),
            ("/b.jpg", "/a.jpg"),
            ("/a.jpg", "/a.jpg"),
        ] {
            let replaced = [ok.clone(), (wrong.0.into(), wrong.1.into())];
            assert!(
                catalog.resolve_similar(&replaced, &[], &[]).is_err(),
                "{wrong:?}"
            );
            assert_eq!(paths(&catalog), before);
        }
        let result = catalog.resolve_similar(&[ok], &[ImageId::new()], &[]);
        assert!(matches!(result, Err(CatalogError::ImageNotFound(_))));
        assert_eq!(paths(&catalog), before);
    }

    #[test]
    fn test_estimated_time_does_not_replace_a_known_one() {
        let catalog = Catalog::in_memory().unwrap();
        let photo = insert(&catalog, "/a.jpg", 60);
        insert(&catalog, "/sent.jpg", 30);
        let replaced = [("/a.jpg".into(), "/sent.jpg".into())];
        catalog.resolve_similar(&replaced, &[], &[]).unwrap();
        let image = catalog.image(photo).unwrap();
        assert_eq!((image.width, image.has_capture_time), (30, true));
    }
}
