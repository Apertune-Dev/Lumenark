//! Keywords and their hierarchy.

use std::collections::HashSet;

use lumenark_catalog::{Catalog, TreeKind};
use lumenark_core::{ImageId, KeywordId};

use super::changes::{keyword_changes, node_changes, photos_in, photos_without, remove};
use super::{Library, LibraryStepKind};
use crate::error::ServiceError;

/// The final keyword and any hierarchy levels created by one path operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeywordPathOutcome {
    pub id: KeywordId,
    pub created_ids: Vec<KeywordId>,
    pub catalog_changed: bool,
}

impl Library {
    /// Add a keyword to photos. `path` can contain several names separated by `/`,
    /// starting at the top level. Keywords that do not exist are created.
    pub fn add_keyword_path(
        &mut self,
        catalog: &Catalog,
        path: &str,
        ids: &[ImageId],
    ) -> Result<KeywordId, ServiceError> {
        self.link_keyword_path(catalog, path, ids, &mut false)
    }

    /// Add a keyword path and report any hierarchy levels created by it.
    /// The existing [`Self::add_keyword_path`] API keeps its original signature.
    pub fn add_keyword_path_detailed(
        &mut self,
        catalog: &Catalog,
        path: &str,
        ids: &[ImageId],
    ) -> Result<KeywordPathOutcome, ServiceError> {
        let before = self
            .keywords
            .iter()
            .map(|keyword| keyword.id)
            .collect::<HashSet<_>>();
        let before_links = self.keyword_link_counts(ids);
        let id = self.add_keyword_path(catalog, path, ids)?;
        let created_ids = self
            .keywords
            .iter()
            .filter(|keyword| !before.contains(&keyword.id))
            .map(|keyword| keyword.id)
            .collect::<Vec<_>>();
        let catalog_changed =
            !created_ids.is_empty() || before_links != self.keyword_link_counts(ids);
        Ok(KeywordPathOutcome {
            id,
            created_ids,
            catalog_changed,
        })
    }

    fn keyword_link_counts(&self, ids: &[ImageId]) -> Vec<usize> {
        ids.iter()
            .map(|id| {
                self.keyword_contents
                    .values()
                    .filter(|images| images.contains(id))
                    .count()
            })
            .collect()
    }

    /// Add several keywords to photos, which are undone together. See
    /// [`Self::add_keyword_path`]. Returns how many were added, without those that failed.
    pub fn add_keyword_paths(
        &mut self,
        catalog: &Catalog,
        paths: &[&str],
        ids: &[ImageId],
    ) -> usize {
        let mut count = 0;
        let mut has_step = false;
        for path in paths {
            match self.link_keyword_path(catalog, path, ids, &mut has_step) {
                Ok(_) => count += 1,
                Err(e) => tracing::warn!(error = %e, path, "Failed to add a keyword"),
            }
        }
        count
    }

    /// `has_step` is whether this joins the last step, and `true` once there is one to join.
    fn link_keyword_path(
        &mut self,
        catalog: &Catalog,
        path: &str,
        ids: &[ImageId],
        has_step: &mut bool,
    ) -> Result<KeywordId, ServiceError> {
        let kind = LibraryStepKind::AddKeyword;
        let (id, is_new) = self.find_or_create_keyword(catalog, (None, path), kind, *has_step)?;
        *has_step |= is_new;
        *has_step |= self.link_keyword(catalog, id, ids, *has_step)?;
        Ok(id)
    }

    /// Get or create a keyword inside of another one.
    pub fn create_keyword(
        &mut self,
        catalog: &Catalog,
        parent: Option<KeywordId>,
        path: &str,
    ) -> Result<KeywordId, ServiceError> {
        let kind = LibraryStepKind::CreateKeyword;
        let (id, _) = self.find_or_create_keyword(catalog, (parent, path), kind, false)?;
        Ok(id)
    }

    /// Returns whether any keyword is new, too.
    fn find_or_create_keyword(
        &mut self,
        catalog: &Catalog,
        (parent, path): (Option<KeywordId>, &str),
        kind: LibraryStepKind,
        joins_last: bool,
    ) -> Result<(KeywordId, bool), ServiceError> {
        let before = catalog.tree_nodes(TreeKind::Keywords)?;
        let id = catalog.create_keyword(parent, path)?;
        self.keywords = catalog.keywords()?;
        let changes = node_changes(catalog, TreeKind::Keywords, before)?;
        let is_new = self.steps.record(catalog, kind, changes, joins_last);
        Ok((id, is_new))
    }

    pub fn add_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        self.link_keyword(catalog, id, ids, false)?;
        Ok(())
    }

    /// Returns whether any photo did not have the keyword.
    fn link_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        ids: &[ImageId],
        joins_last: bool,
    ) -> Result<bool, ServiceError> {
        let images = photos_without(self.keyword_contents.get(&id), ids);
        catalog.add_keyword(id, ids)?;
        self.keyword_contents.entry(id).or_default().extend(ids);
        let changes = keyword_changes([(id, images)], true);
        let is_step = self
            .steps
            .record(catalog, LibraryStepKind::AddKeyword, changes, joins_last);
        Ok(is_step)
    }

    /// Remove a keyword and all keywords inside of it from photos.
    pub fn remove_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        let keywords = self.with_inner_keywords(&[id]);
        let images = photos_in(&self.keyword_contents, &keywords, ids);
        catalog.remove_keywords(&keywords, ids)?;
        remove(&mut self.keyword_contents, &keywords, ids);
        let changes = keyword_changes(images, false);
        self.steps
            .record(catalog, LibraryStepKind::RemoveKeyword, changes, false);
        Ok(())
    }

    pub fn rename_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        name: &str,
    ) -> Result<(), ServiceError> {
        self.change_keywords(catalog, LibraryStepKind::RenameKeyword, || {
            catalog.rename_keyword(id, name)
        })
    }

    pub fn move_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        parent: Option<KeywordId>,
    ) -> Result<(), ServiceError> {
        self.change_keywords(catalog, LibraryStepKind::MoveKeyword, || {
            catalog.move_keyword(id, parent)
        })
    }

    /// Replace a keyword by another one on all photos.
    pub fn merge_keyword(
        &mut self,
        catalog: &Catalog,
        from: KeywordId,
        into: KeywordId,
    ) -> Result<(), ServiceError> {
        self.change_keywords(catalog, LibraryStepKind::MergeKeywords, || {
            catalog.merge_keyword(from, into)
        })
    }

    /// Delete a keyword and all keywords inside of it. The photos stay.
    pub fn delete_keyword(&mut self, catalog: &Catalog, id: KeywordId) -> Result<(), ServiceError> {
        self.change_keywords(catalog, LibraryStepKind::DeleteKeyword, || {
            catalog.delete_keyword(id)
        })
    }
}
