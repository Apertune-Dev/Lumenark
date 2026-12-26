//! What photos look like, to find similar ones.

use std::collections::HashMap;

use lumenark_core::PerceptualHash;
use rusqlite::params;

use crate::{Catalog, CatalogError};

impl Catalog {
    /// Store the perceptual hash of all photos with this content. `None` if they show too little for a
    /// hash. Does nothing if the library has no such photo any more.
    pub fn set_perceptual_hash(
        &self,
        file_hash: &str,
        hash: Option<PerceptualHash>,
    ) -> Result<(), CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "INSERT OR REPLACE INTO perceptual_hashes (file_hash, version, hash)
             SELECT ?1, ?2, ?3 WHERE EXISTS (SELECT 1 FROM images WHERE file_hash = ?1)",
        )?;
        let bytes = hash.map(PerceptualHash::to_bytes);
        statement.execute(params![file_hash, PerceptualHash::VERSION, bytes])?;
        Ok(())
    }

    /// All perceptual hashes, by the hash of the file. They have to be calculated for files that are
    /// not included. This also applies to hashes of another version.
    pub fn perceptual_hashes(
        &self,
    ) -> Result<HashMap<String, Option<PerceptualHash>>, CatalogError> {
        let sql = "SELECT file_hash, hash FROM perceptual_hashes WHERE version = ?1";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map([PerceptualHash::VERSION], |row| {
            Ok((row.get(0)?, row.get::<_, Option<Vec<u8>>>(1)?))
        })?;
        let mut hashes = HashMap::new();
        for row in rows {
            let (file_hash, bytes) = row?;
            let Some(bytes) = bytes else {
                hashes.insert(file_hash, None);
                continue;
            };
            // A damaged one is calculated again.
            if let Some(hash) = PerceptualHash::from_bytes(PerceptualHash::VERSION, &bytes) {
                hashes.insert(file_hash, Some(hash));
            }
        }
        Ok(hashes)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use lumenark_core::{ImageFormat, ImageRef};

    use super::*;

    fn photo(catalog: &Catalog, path: &str, file_hash: &str) -> ImageRef {
        let image = ImageRef::new(path.into(), 6, 4, ImageFormat::Jpeg, file_hash.into());
        catalog.insert_image(&image).unwrap();
        image
    }

    fn hash(row: usize) -> PerceptualHash {
        PerceptualHash::from_waves(|_, y| y == row)
    }

    fn files(catalog: &Catalog) -> Vec<String> {
        let mut files: Vec<_> = catalog.perceptual_hashes().unwrap().into_keys().collect();
        files.sort();
        files
    }

    #[test]
    fn test_hashes_are_stored_and_replaced() {
        let catalog = Catalog::in_memory().unwrap();
        photo(&catalog, "/a.jpg", "a");
        photo(&catalog, "/black.jpg", "black");
        photo(&catalog, "/new.jpg", "new");
        catalog.set_perceptual_hash("a", Some(hash(1))).unwrap();
        catalog.set_perceptual_hash("a", Some(hash(2))).unwrap();
        catalog.set_perceptual_hash("black", None).unwrap();
        // The photo was deleted while its hash was calculated.
        catalog
            .set_perceptual_hash("deleted", Some(hash(1)))
            .unwrap();

        let hashes = catalog.perceptual_hashes().unwrap();
        assert_eq!(hashes.len(), 2);
        assert_eq!(hashes["a"], Some(hash(2)));
        assert_eq!(hashes["black"], None);
    }

    #[test]
    fn test_other_versions_and_damaged_hashes_are_missing() {
        let catalog = Catalog::in_memory().unwrap();
        for name in ["old", "newer", "damaged"] {
            photo(&catalog, &format!("/{name}.jpg"), name);
            catalog.set_perceptual_hash(name, Some(hash(1))).unwrap();
        }
        let change = |sql: &str| catalog.conn.execute(sql, []).unwrap();
        change("UPDATE perceptual_hashes SET version = 0 WHERE file_hash = 'old'");
        change("UPDATE perceptual_hashes SET version = 200 WHERE file_hash = 'newer'");
        change("UPDATE perceptual_hashes SET hash = x'0102' WHERE file_hash = 'damaged'");
        assert!(files(&catalog).is_empty());

        catalog.set_perceptual_hash("old", Some(hash(1))).unwrap();
        assert_eq!(files(&catalog), ["old"]);
    }

    #[test]
    fn test_hashes_are_deleted_with_the_last_photo() {
        let catalog = Catalog::in_memory().unwrap();
        let original = photo(&catalog, "/a.jpg", "a");
        let copy = catalog.create_variant(original.id).unwrap();
        let same = photo(&catalog, "/same.jpg", "a");
        photo(&catalog, "/b.jpg", "b");
        for name in ["a", "b"] {
            catalog.set_perceptual_hash(name, Some(hash(1))).unwrap();
        }

        catalog.delete_images(&[original.id, same.id]).unwrap();
        assert_eq!(files(&catalog), ["a", "b"]);
        catalog.delete_images(&[copy.id]).unwrap();
        assert_eq!(files(&catalog), ["b"]);
        // Moving a file changes nothing.
        let moved = Path::new("/moved.jpg");
        catalog.update_path(Path::new("/b.jpg"), moved).unwrap();
        assert_eq!(files(&catalog), ["b"]);
    }

    #[test]
    fn test_replaced_files_need_a_new_hash() {
        let catalog = Catalog::in_memory().unwrap();
        let image = photo(&catalog, "/a.jpg", "a");
        catalog.create_variant(image.id).unwrap();
        catalog.set_perceptual_hash("a", Some(hash(1))).unwrap();
        let new = crate::NewFile {
            path: "/larger.jpg".into(),
            format: ImageFormat::Jpeg,
            file_hash: "larger".into(),
            size: [12, 8],
            captured_at: None,
            has_capture_time: false,
            capture_time_details: None,
            camera: Default::default(),
        };
        catalog.replace_file(&image.path, &new).unwrap();
        assert!(files(&catalog).is_empty());
    }
}
