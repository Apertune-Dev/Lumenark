//! What the user can undo in the library.

use std::collections::{HashSet, VecDeque};

use lumenark_catalog::{Catalog, LibraryChange, PhotoValue};
use lumenark_core::{Description, DescriptionText, ImageId};

use crate::error::ServiceError;

const MAX_STEPS: usize = 100;

/// The stable identity of a library change that can be undone.
///
/// The application formats this descriptor in its active language. No translated or generated
/// display text crosses the service boundary or enters the stored history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LibraryStepKind {
    AddToFolder,
    RemoveFromFolder,
    CreateFolder,
    CreateSmartFolder,
    CreateProject,
    ProjectSettings,
    ChangeSmartFolder,
    MoveFolder,
    RenameFolder,
    DeleteFolder,
    AddKeyword,
    CreateKeyword,
    RemoveKeyword,
    RenameKeyword,
    MoveKeyword,
    MergeKeywords,
    DeleteKeyword,
    CustomField,
    MetadataTemplate,
    RemoveFromLibrary,
    ResolveSimilar,
    Rating,
    Label,
    Flag,
    Title,
    Caption,
    Creator,
    Copyright,
    Location,
    CreatorAndCopyright,
    CaptureTime,
    CaptureTimeOffset,
    ResetCaptureTime,
    Import,
}

impl LibraryStepKind {
    pub const ALL: [Self; 34] = [
        Self::AddToFolder,
        Self::RemoveFromFolder,
        Self::CreateFolder,
        Self::CreateSmartFolder,
        Self::CreateProject,
        Self::ProjectSettings,
        Self::ChangeSmartFolder,
        Self::MoveFolder,
        Self::RenameFolder,
        Self::DeleteFolder,
        Self::AddKeyword,
        Self::CreateKeyword,
        Self::RemoveKeyword,
        Self::RenameKeyword,
        Self::MoveKeyword,
        Self::MergeKeywords,
        Self::DeleteKeyword,
        Self::CustomField,
        Self::MetadataTemplate,
        Self::RemoveFromLibrary,
        Self::ResolveSimilar,
        Self::Rating,
        Self::Label,
        Self::Flag,
        Self::Title,
        Self::Caption,
        Self::Creator,
        Self::Copyright,
        Self::Location,
        Self::CreatorAndCopyright,
        Self::CaptureTime,
        Self::CaptureTimeOffset,
        Self::ResetCaptureTime,
        Self::Import,
    ];

    /// The stable select key used by the application’s message catalog.
    pub const fn key(self) -> &'static str {
        match self {
            Self::AddToFolder => "add-to-folder",
            Self::RemoveFromFolder => "remove-from-folder",
            Self::CreateFolder => "create-folder",
            Self::CreateSmartFolder => "create-smart-folder",
            Self::CreateProject => "create-project",
            Self::ProjectSettings => "project-settings",
            Self::ChangeSmartFolder => "change-smart-folder",
            Self::MoveFolder => "move-folder",
            Self::RenameFolder => "rename-folder",
            Self::DeleteFolder => "delete-folder",
            Self::AddKeyword => "add-keyword",
            Self::CreateKeyword => "create-keyword",
            Self::RemoveKeyword => "remove-keyword",
            Self::RenameKeyword => "rename-keyword",
            Self::MoveKeyword => "move-keyword",
            Self::MergeKeywords => "merge-keywords",
            Self::DeleteKeyword => "delete-keyword",
            Self::CustomField => "custom-field",
            Self::MetadataTemplate => "metadata-template",
            Self::RemoveFromLibrary => "remove-from-library",
            Self::ResolveSimilar => "resolve-similar",
            Self::Rating => "rating",
            Self::Label => "label",
            Self::Flag => "flag",
            Self::Title => "title",
            Self::Caption => "caption",
            Self::Creator => "creator",
            Self::Copyright => "copyright",
            Self::Location => "location",
            Self::CreatorAndCopyright => "creator-and-copyright",
            Self::CaptureTime => "capture-time",
            Self::CaptureTimeOffset => "capture-time-offset",
            Self::ResetCaptureTime => "reset-capture-time",
            Self::Import => "import",
        }
    }
}

/// Changes that are undone together.
#[derive(Debug, Clone, PartialEq)]
struct Step {
    kind: LibraryStepKind,
    changes: Vec<LibraryChange>,
}

/// The result of undoing or redoing a step.
#[derive(Debug, Clone, PartialEq)]
pub struct UndoneStep {
    /// What the step changed.
    pub kind: LibraryStepKind,
    /// Photos that are different now.
    pub changed: Vec<ImageId>,
    /// Whether folders or keywords themselves are different now.
    pub changes_nodes: bool,
    /// Whether other similar photos are kept now.
    pub changes_kept: bool,
    /// Photos that are in the library again.
    pub restored: Vec<ImageId>,
    /// Photos that are not in the library any more.
    pub removed: Vec<ImageId>,
}

/// The latest changes of the library, until the application closes.
#[derive(Debug, Default)]
pub(crate) struct Steps {
    done: VecDeque<Step>,
    undone: Vec<Step>,
}

impl Steps {
    /// Add changes that were made just now. Without any, this is not a step, and it returns
    /// `false`.
    ///
    /// `joins_last` makes them a part of the last step.
    pub fn record(
        &mut self,
        catalog: &Catalog,
        kind: LibraryStepKind,
        changes: Vec<LibraryChange>,
        joins_last: bool,
    ) -> bool {
        if changes.is_empty() {
            return false;
        }
        // Photos of an import that was taken back cannot come back any more.
        let gone = self.undone.iter().flat_map(added_photos);
        forget(catalog, &gone.copied().collect::<Vec<_>>());
        self.undone.clear();
        if joins_last && let Some(last) = self.done.back_mut() {
            last.changes.extend(changes);
            return true;
        }
        self.done.push_back(Step { kind, changes });
        if self.done.len() > MAX_STEPS
            && let Some(step) = self.done.pop_front()
        {
            for change in step.changes {
                if let LibraryChange::Removed(ids) = change {
                    forget(catalog, &ids);
                }
            }
        }
        true
    }

    pub fn kind_of_undo(&self) -> Option<LibraryStepKind> {
        self.done.back().map(|step| step.kind)
    }

    pub fn kind_of_redo(&self) -> Option<LibraryStepKind> {
        self.undone.last().map(|step| step.kind)
    }

    /// Forget all steps after files were moved outside the catalog. In particular,
    /// an older removal must not restore a photo whose original is now missing.
    pub fn clear(&mut self, catalog: &Catalog) {
        let removed: Vec<ImageId> = self
            .done
            .iter()
            .chain(self.undone.iter())
            .flat_map(|step| step.changes.iter())
            .filter_map(|change| match change {
                LibraryChange::Removed(ids) | LibraryChange::Added(ids) => Some(ids.as_slice()),
                _ => None,
            })
            .flatten()
            .copied()
            .collect();
        forget(catalog, &removed);
        self.done.clear();
        self.undone.clear();
    }

    /// The photos that undoing would take out of the library again, if the last step is an import.
    pub fn import_to_undo(&self) -> Option<&[ImageId]> {
        self.done.back()?.changes.iter().find_map(|c| match c {
            LibraryChange::Added(ids) => Some(ids.as_slice()),
            _ => None,
        })
    }

    /// Let undoing the last import remove these photos as well.
    pub fn add_to_import(&mut self, ids: Vec<ImageId>) {
        let changes = self
            .done
            .back_mut()
            .into_iter()
            .flat_map(|s| &mut s.changes);
        for change in changes {
            if let LibraryChange::Added(added) = change {
                let known: HashSet<_> = added.iter().copied().collect();
                added.extend(ids.iter().filter(|id| !known.contains(id)));
            }
        }
    }

    /// Undo the last step. If it fails, nothing changes.
    pub fn undo(&mut self, catalog: &Catalog) -> Result<Option<UndoneStep>, ServiceError> {
        let Some(step) = self.done.back() else {
            return Ok(None);
        };
        let changed = catalog.undo(&step.changes)?;
        let result = UndoneStep {
            kind: step.kind,
            restored: photos_of(removed_photos(step), &changed.images),
            changes_nodes: changed.has_nodes,
            changes_kept: changed.has_kept,
            removed: photos_of(added_photos(step), &changed.images),
            changed: changed.images,
        };
        self.undone.extend(self.done.pop_back());
        Ok(Some(result))
    }

    /// Redo the step that was undone last. If it fails, nothing changes.
    pub fn redo(&mut self, catalog: &Catalog) -> Result<Option<UndoneStep>, ServiceError> {
        let Some(step) = self.undone.last() else {
            return Ok(None);
        };
        let changed = catalog.redo(&step.changes)?;
        let result = UndoneStep {
            kind: step.kind,
            restored: photos_of(added_photos(step), &changed.images),
            removed: photos_of(removed_photos(step), &changed.images),
            changes_nodes: changed.has_nodes,
            changes_kept: changed.has_kept,
            changed: changed.images,
        };
        self.done.extend(self.undone.pop());
        Ok(Some(result))
    }
}

/// What is kept about photos only uses space until the application closes.
fn forget(catalog: &Catalog, removed: &[ImageId]) {
    if !removed.is_empty()
        && let Err(e) = catalog.forget_removed(removed)
    {
        tracing::warn!(error = %e, "Failed to forget removed photos");
    }
}

fn removed_photos(step: &Step) -> impl Iterator<Item = &ImageId> {
    let removals = step.changes.iter().filter_map(|change| match change {
        LibraryChange::Removed(ids) => Some(ids),
        _ => None,
    });
    removals.flatten()
}

fn added_photos(step: &Step) -> impl Iterator<Item = &ImageId> {
    let imports = step.changes.iter().filter_map(|change| match change {
        LibraryChange::Added(ids) => Some(ids),
        _ => None,
    });
    imports.flatten()
}

/// Those of the changed photos that a part of the step is about.
fn photos_of<'a>(part: impl Iterator<Item = &'a ImageId>, changed: &[ImageId]) -> Vec<ImageId> {
    let part: HashSet<_> = part.collect();
    let changed = changed.iter().filter(|id| part.contains(id));
    changed.copied().collect()
}

/// The values that are different.
pub(crate) fn description_changes(
    image: ImageId,
    before: &Description,
    after: &Description,
) -> Vec<LibraryChange> {
    let values = |description: &Description| {
        let Description {
            title,
            caption,
            copyright,
            creator,
            location,
            location_is_removed,
        } = description.clone();
        [
            PhotoValue::Text(DescriptionText::Title, title),
            PhotoValue::Text(DescriptionText::Caption, caption),
            PhotoValue::Text(DescriptionText::Copyright, copyright),
            PhotoValue::Text(DescriptionText::Creator, creator),
            PhotoValue::Location {
                location,
                is_removed: location_is_removed,
            },
        ]
    };
    values(before)
        .into_iter()
        .zip(values(after))
        .filter(|(before, after)| before != after)
        .map(|(before, after)| LibraryChange::Value {
            image,
            before,
            after,
        })
        .collect()
}
