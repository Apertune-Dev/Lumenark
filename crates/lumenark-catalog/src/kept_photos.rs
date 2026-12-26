//! Photos that the user keeps although they look similar, so that nobody asks about them again.
//!
//! A decision is about the contents of files, like perceptual hashes. It is therefore still known after
//! a photo was removed and comes back, and no longer applies once a photo has another file.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

use lumenark_core::{ImageId, ImageRef};
use rusqlite::params;

use crate::error::CatalogError;
use crate::store::Catalog;
use crate::undo::LibraryChange;

/// Photos that all stay.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeptGroup {
    pub photos: Vec<ImageId>,
    /// Similar photos of earlier decisions. Those that were kept together with one of `photos` belong to
    /// this decision as well. Otherwise, a new photo of a burst would need one for each of the others.
    pub earlier: Vec<ImageId>,
}

/// A decision with this content.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeptContent {
    pub decision: i64,
    /// How many files with this content the decision was about.
    pub files: u32,
}

/// All decisions, by the hash of the file.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct KeptPhotos(HashMap<String, Vec<KeptContent>>);

impl KeptPhotos {
    /// The decisions with this content, sorted by their number. Two contents that share one stay both.
    pub fn of(&self, file_hash: &str) -> &[KeptContent] {
        self.0.get(file_hash).map_or(&[], Vec::as_slice)
    }

    /// Whether one decision is about all these contents, with at least as many files of each.
    fn contain(&self, contents: &BTreeMap<String, u32>) -> bool {
        let mut decisions: Option<HashSet<i64>> = None;
        for (hash, files) in contents {
            let of = self.of(hash).iter().filter(|kept| kept.files >= *files);
            let of = of.map(|kept| kept.decision);
            decisions = Some(match decisions {
                None => of.collect(),
                Some(decisions) => of.filter(|id| decisions.contains(id)).collect(),
            });
        }
        decisions.is_some_and(|decisions| !decisions.is_empty())
    }
}

/// A decision that was stored. Contains what is needed to store it again.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptDecision {
    id: i64,
    contents: BTreeMap<String, u32>,
}

impl Catalog {
    pub fn kept_photos(&self) -> Result<KeptPhotos, CatalogError> {
        let sql = "SELECT file_hash, decision_id, files FROM kept_files
                   ORDER BY file_hash, decision_id";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map([], |row| {
            let (decision, files) = (row.get(1)?, row.get(2)?);
            Ok((row.get(0)?, KeptContent { decision, files }))
        })?;
        let mut kept = HashMap::<_, Vec<_>>::new();
        for row in rows {
            let (hash, content) = row?;
            kept.entry(hash).or_default().push(content);
        }
        Ok(KeptPhotos(kept))
    }

    /// Remember that the photo with the file `photo` stays next to each of `others`. This says nothing
    /// about the others among themselves. Files that are not in the library are left out.
    pub fn keep_with(&self, photo: &Path, others: &[PathBuf]) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let Some(photo) = self.find_by_path(photo)? else {
            return Ok(());
        };
        let mut same = vec![photo.clone()];
        for other in others {
            let Some(other) = self.find_by_path(other)? else {
                continue;
            };
            if other.file_hash == photo.file_hash {
                same.push(other);
            } else {
                self.store_decision(contents_of(&[photo.clone(), other]))?;
            }
        }
        self.store_decision(contents_of(&same))?;
        tx.commit()?;
        Ok(())
    }

    /// Remember decisions unless they are known already. Needs a transaction.
    pub(crate) fn keep_groups(
        &self,
        groups: &[KeptGroup],
        changes: &mut Vec<LibraryChange>,
    ) -> Result<(), CatalogError> {
        if groups.is_empty() {
            return Ok(());
        }
        let known = self.kept_photos()?;
        for group in groups {
            let images = |ids: &[ImageId]| {
                let images = ids.iter().map(|id| self.image(*id));
                images.collect::<Result<Vec<_>, _>>()
            };
            let mut photos = images(&group.photos)?;
            let decisions: HashSet<_> = photos
                .iter()
                .flat_map(|photo| known.of(&photo.file_hash))
                .map(|kept| kept.decision)
                .collect();
            let mut earlier = images(&group.earlier)?;
            earlier.retain(|photo| {
                let mut of = known.of(&photo.file_hash).iter();
                of.any(|kept| decisions.contains(&kept.decision))
            });
            photos.extend(earlier);
            let contents = contents_of(&photos);
            if !known.contain(&contents)
                && let Some(decision) = self.store_decision(contents)?
            {
                changes.push(LibraryChange::Kept(decision));
            }
        }
        Ok(())
    }

    /// `None` if it is about a single file.
    fn store_decision(
        &self,
        contents: BTreeMap<String, u32>,
    ) -> Result<Option<KeptDecision>, CatalogError> {
        if contents.values().sum::<u32>() < 2 {
            return Ok(None);
        }
        let sql = "INSERT INTO kept_decisions DEFAULT VALUES";
        self.conn.execute(sql, [])?;
        let id = self.conn.last_insert_rowid();
        let decision = KeptDecision { id, contents };
        self.store_contents(&decision)?;
        Ok(Some(decision))
    }

    fn store_contents(&self, decision: &KeptDecision) -> Result<(), CatalogError> {
        let sql = "INSERT INTO kept_files (decision_id, file_hash, files) VALUES (?1, ?2, ?3)";
        let mut statement = self.conn.prepare_cached(sql)?;
        for (hash, files) in &decision.contents {
            statement.execute(params![decision.id, hash, files])?;
        }
        Ok(())
    }

    /// Forget a decision, or store it again. Needs a transaction.
    pub(crate) fn apply_kept(
        &self,
        decision: &KeptDecision,
        is_undo: bool,
    ) -> Result<(), CatalogError> {
        let sql = if is_undo {
            "DELETE FROM kept_decisions WHERE id = ?1"
        } else {
            "INSERT OR IGNORE INTO kept_decisions (id) VALUES (?1)"
        };
        if self.conn.execute(sql, [decision.id])? > 0 && !is_undo {
            self.store_contents(decision)?;
        }
        Ok(())
    }
}

/// The number of files with each content. Virtual copies use the same file, and nothing is known about
/// files without a hash.
fn contents_of(photos: &[ImageRef]) -> BTreeMap<String, u32> {
    let mut paths = HashSet::new();
    let mut contents = BTreeMap::new();
    for photo in photos {
        if !photo.file_hash.is_empty() && paths.insert(&photo.path) {
            *contents.entry(photo.file_hash.clone()).or_default() += 1;
        }
    }
    contents
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageFormat;

    use super::*;

    fn photo(catalog: &Catalog, path: &str, file_hash: &str) -> ImageId {
        let image = ImageRef::new(path.into(), 6, 4, ImageFormat::Jpeg, file_hash.into());
        catalog.insert_image(&image).unwrap();
        image.id
    }

    /// Whether one decision is about both contents.
    fn are_kept(catalog: &Catalog, a: &str, b: &str) -> bool {
        let contents = [a, b].map(|hash| (hash.to_owned(), 1));
        let kept = catalog.kept_photos().unwrap();
        kept.contain(&contents.into_iter().collect())
    }

    fn keep(catalog: &Catalog, photos: &[ImageId], earlier: &[ImageId]) -> Vec<LibraryChange> {
        let group = KeptGroup {
            photos: photos.to_vec(),
            earlier: earlier.to_vec(),
        };
        catalog.resolve_similar(&[], &[], &[group]).unwrap()
    }

    #[test]
    fn test_kept_photos_are_remembered() {
        let catalog = Catalog::in_memory().unwrap();
        let [a, b, c] = ["a", "b", "c"].map(|name| photo(&catalog, name, name));
        let copy = catalog.create_variant(a).unwrap().id;

        assert!(keep(&catalog, &[a, copy], &[]).is_empty(), "the same file");
        assert_eq!(keep(&catalog, &[a, b], &[]).len(), 1);
        assert!(are_kept(&catalog, "a", "b") && !are_kept(&catalog, "a", "c"));
        assert!(keep(&catalog, &[b, a], &[]).is_empty(), "known already");

        // The photo is still known when it comes back.
        catalog.delete_images(&[b]).unwrap();
        assert!(are_kept(&catalog, "a", "b"));
        let unknown = KeptGroup {
            photos: vec![a, b, c],
            earlier: Vec::new(),
        };
        assert!(catalog.resolve_similar(&[], &[], &[unknown]).is_err());
        assert!(!are_kept(&catalog, "a", "c"));
    }

    #[test]
    fn test_earlier_decisions_are_continued() {
        let catalog = Catalog::in_memory().unwrap();
        let [a, b, new, c, d] = ["a", "b", "new", "c", "d"].map(|name| photo(&catalog, name, name));
        keep(&catalog, &[a, b], &[]);
        keep(&catalog, &[c, d], &[]);

        keep(&catalog, &[new, a], &[b, c, d]);
        assert!(are_kept(&catalog, "new", "b"));
        // Nobody compared these with one of the kept photos.
        assert!(!are_kept(&catalog, "new", "c") && !are_kept(&catalog, "a", "d"));
    }

    #[test]
    fn test_identical_files() {
        let catalog = Catalog::in_memory().unwrap();
        let photos = ["1", "2"].map(|path| photo(&catalog, path, "same"));
        let files = || catalog.kept_photos().unwrap().of("same")[0].files;
        assert_eq!(keep(&catalog, &photos, &[]).len(), 1);
        assert_eq!(files(), 2);
        // Another file is a new question.
        let third = photo(&catalog, "3", "same");
        let changes = keep(&catalog, &[photos[0], photos[1], third], &[]);
        assert_eq!(changes.len(), 1);

        let unknown = ["4", "5"].map(|path| photo(&catalog, path, ""));
        assert!(keep(&catalog, &unknown, &[]).is_empty());
    }

    #[test]
    fn test_undo_and_redo() {
        let catalog = Catalog::in_memory().unwrap();
        let [a, b, c] = ["a", "b", "c"].map(|name| photo(&catalog, name, name));
        let group = KeptGroup {
            photos: vec![a, b],
            earlier: Vec::new(),
        };
        let changes = catalog.resolve_similar(&[], &[c], &[group]).unwrap();
        assert_eq!(catalog.undo(&changes).unwrap().images, [c]);
        assert_eq!(catalog.kept_photos().unwrap(), KeptPhotos::default());

        // An import stores a decision before the user goes forward again.
        catalog.keep_with(Path::new("b"), &["c".into()]).unwrap();
        catalog.redo(&changes).unwrap();
        assert!(are_kept(&catalog, "a", "b") && are_kept(&catalog, "b", "c"));
        assert!(!are_kept(&catalog, "a", "c"));
    }

    #[test]
    fn test_keep_an_imported_photo() {
        let catalog = Catalog::in_memory().unwrap();
        for (path, hash) in [("new", "n"), ("1", "a"), ("2", "b"), ("3", "n"), ("4", "n")] {
            photo(&catalog, path, hash);
        }
        let others = ["1", "2", "3", "4", "missing"].map(PathBuf::from);
        catalog.keep_with(Path::new("new"), &others).unwrap();
        assert!(are_kept(&catalog, "n", "a") && are_kept(&catalog, "n", "b"));
        assert!(!are_kept(&catalog, "a", "b"));
        let kept = catalog.kept_photos().unwrap();
        assert_eq!(kept.of("n").iter().map(|kept| kept.files).max(), Some(3));
        catalog.keep_with(Path::new("missing"), &others).unwrap();
        assert_eq!(catalog.kept_photos().unwrap(), kept);
    }

    /// The decision was about what the photo showed before.
    #[test]
    fn test_other_file_is_a_new_question() {
        let catalog = Catalog::in_memory().unwrap();
        let [a, b, _larger] = ["a", "b", "larger"].map(|name| photo(&catalog, name, name));
        keep(&catalog, &[a, b], &[]);
        let group = KeptGroup {
            photos: vec![b],
            earlier: vec![a],
        };
        let replaced = [("b".into(), "larger".into())];
        let changes = catalog.resolve_similar(&replaced, &[], &[group]).unwrap();
        assert!(!are_kept(&catalog, "a", "larger"));
        catalog.undo(&changes).unwrap();
        assert!(are_kept(&catalog, "a", "b"));
    }
}
