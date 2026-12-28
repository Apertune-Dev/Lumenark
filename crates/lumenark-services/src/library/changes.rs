//! What a change does to the photos, folders, and keywords in memory, to undo it later.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use lumenark_catalog::{
    Catalog, CatalogError, LibraryChange, NodesChange, PhotoValue, TreeKind, TreeNode,
};
use lumenark_core::{FolderId, ImageId, ImageRef, KeywordId};

use super::{Library, LibraryStepKind, UndoneStep};
use crate::error::ServiceError;

impl Library {
    /// Read what a step changed. Reading everything takes long if the library is large.
    pub(super) fn read_changes(
        &mut self,
        catalog: &Catalog,
        step: Option<UndoneStep>,
    ) -> Result<Option<UndoneStep>, ServiceError> {
        let Some(step) = step else { return Ok(None) };
        if step.restored.is_empty() && step.removed.is_empty() {
            let mut is_sorted = true;
            for id in &step.changed {
                let image = catalog.image(*id)?;
                let known = self.image(*id);
                is_sorted &= known.is_none_or(|known| known.captured_at == image.captured_at);
                self.update(&[*id], |known| known.clone_from(&image));
            }
            if !is_sorted {
                self.sort();
            }
            if step.changes_nodes {
                self.folders = catalog.folders()?;
                self.keywords = catalog.keywords()?;
            }
            self.custom_fields.read_photos(catalog, &step.changed)?;
            self.contents = catalog.folder_contents()?;
            self.keyword_contents = catalog.keyword_contents()?;
        } else {
            self.reload(catalog)?;
        }
        Ok(Some(step))
    }

    /// Change folders themselves, which is a step.
    pub(super) fn change_folders<T>(
        &mut self,
        catalog: &Catalog,
        kind: LibraryStepKind,
        change: impl FnOnce() -> Result<T, CatalogError>,
    ) -> Result<T, ServiceError> {
        let before = catalog.tree_nodes(TreeKind::Folders)?;
        let result = change()?;
        self.folders = catalog.folders()?;
        let changes = node_changes(catalog, TreeKind::Folders, before)?;
        self.steps.record(catalog, kind, changes, false);
        Ok(result)
    }

    /// Change keywords themselves and which photos have them, which is a step.
    pub(super) fn change_keywords(
        &mut self,
        catalog: &Catalog,
        kind: LibraryStepKind,
        change: impl FnOnce() -> Result<(), CatalogError>,
    ) -> Result<(), ServiceError> {
        let before = catalog.tree_nodes(TreeKind::Keywords)?;
        let contents = catalog.keyword_contents()?;
        change()?;
        self.keywords = catalog.keywords()?;
        self.keyword_contents = catalog.keyword_contents()?;
        let (removed, added) = differences(&contents, &self.keyword_contents);
        // Undone from the last to the first: photos need their keywords.
        let mut changes = keyword_changes(removed, false);
        changes.extend(keyword_changes(added, true));
        changes.extend(node_changes(catalog, TreeKind::Keywords, before)?);
        self.steps.record(catalog, kind, changes, false);
        Ok(())
    }

    /// The change of one value of each photo that has another one.
    pub(super) fn value_changes(
        &self,
        ids: &[ImageId],
        value: impl Fn(&ImageRef) -> PhotoValue,
        after: &PhotoValue,
    ) -> Vec<LibraryChange> {
        let images = ids.iter().filter_map(|id| self.image(*id));
        images
            .map(|image| (image.id, value(image)))
            .filter(|(_, before)| before != after)
            .map(|(image, before)| LibraryChange::Value {
                image,
                before,
                after: after.clone(),
            })
            .collect()
    }
}

/// What is different since `before`, if anything.
pub(super) fn node_changes(
    catalog: &Catalog,
    kind: TreeKind,
    before: Vec<TreeNode>,
) -> Result<Vec<LibraryChange>, ServiceError> {
    let change = NodesChange::between(kind, before, catalog.tree_nodes(kind)?);
    Ok(change.map(LibraryChange::Nodes).into_iter().collect())
}

type Contents<Id> = HashMap<Id, HashSet<ImageId>>;

type PhotosByNode<Id> = Vec<(Id, Vec<ImageId>)>;

/// The photos that each node lost, and those it got.
pub(super) fn differences<Id: Copy + Eq + Hash>(
    before: &Contents<Id>,
    after: &Contents<Id>,
) -> (PhotosByNode<Id>, PhotosByNode<Id>) {
    let missing = |from: &Contents<Id>, other: &Contents<Id>| {
        let nodes = from.iter().map(|(id, images)| {
            let images: Vec<_> = images.iter().copied().collect();
            (*id, photos_without(other.get(id), &images))
        });
        nodes.collect()
    };
    (missing(before, after), missing(after, before))
}

/// Those of the photos that a node does not contain.
pub(super) fn photos_without(contents: Option<&HashSet<ImageId>>, ids: &[ImageId]) -> Vec<ImageId> {
    let is_new = |id: &&ImageId| contents.is_none_or(|contents| !contents.contains(id));
    ids.iter().filter(is_new).copied().collect()
}

/// Which of the photos each node contains.
pub(super) fn photos_in<Id: Copy + Eq + Hash>(
    contents: &HashMap<Id, HashSet<ImageId>>,
    nodes: &[Id],
    ids: &[ImageId],
) -> Vec<(Id, Vec<ImageId>)> {
    let nodes = nodes.iter().filter_map(|id| Some((*id, contents.get(id)?)));
    nodes
        .map(|(id, contents)| {
            let images = ids.iter().filter(|image| contents.contains(image));
            (id, images.copied().collect())
        })
        .collect()
}

pub(super) fn folder_changes(
    images: impl IntoIterator<Item = (FolderId, Vec<ImageId>)>,
    is_added: bool,
) -> Vec<LibraryChange> {
    let images = images.into_iter().filter(|(_, images)| !images.is_empty());
    images
        .map(|(folder, images)| LibraryChange::Folder {
            folder,
            images,
            is_added,
        })
        .collect()
}

pub(super) fn keyword_changes(
    images: impl IntoIterator<Item = (KeywordId, Vec<ImageId>)>,
    is_added: bool,
) -> Vec<LibraryChange> {
    let images = images.into_iter().filter(|(_, images)| !images.is_empty());
    images
        .map(|(keyword, images)| LibraryChange::Keyword {
            keyword,
            images,
            is_added,
        })
        .collect()
}

pub(super) fn remove<Id: Eq + Hash>(
    contents: &mut HashMap<Id, HashSet<ImageId>>,
    from: &[Id],
    images: &[ImageId],
) {
    for id in from {
        if let Some(contents) = contents.get_mut(id) {
            for image in images {
                contents.remove(image);
            }
        }
    }
}
