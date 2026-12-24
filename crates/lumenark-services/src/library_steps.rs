//! What the user can undo in the library.

use std::collections::VecDeque;

use lumenark_catalog::{Catalog, LibraryChange, PhotoValue};
use lumenark_core::{Description, DescriptionText, FolderId, ImageId, KeywordId};

use crate::error::ServiceError;

const MAX_STEPS: usize = 100;

/// Changes that are undone together.
#[derive(Debug, Clone, PartialEq)]
struct Step {
    name: &'static str,
    changes: Vec<LibraryChange>,
}

/// The result of undoing or redoing a step.
#[derive(Debug, Clone, PartialEq)]
pub struct UndoneStep {
    /// What the step changed, for example "Rating".
    pub name: &'static str,
    /// Photos that are different now.
    pub changed: Vec<ImageId>,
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
    /// Add changes that were made just now. Without any, this is not a step.
    ///
    /// `joins_last` makes them a part of the last step.
    pub fn record(
        &mut self,
        catalog: &Catalog,
        name: &'static str,
        changes: Vec<LibraryChange>,
        joins_last: bool,
    ) {
        if changes.is_empty() {
            return;
        }
        self.undone.clear();
        if joins_last && let Some(last) = self.done.back_mut() {
            last.changes.extend(changes);
            return;
        }
        self.done.push_back(Step { name, changes });
        if self.done.len() > MAX_STEPS
            && let Some(step) = self.done.pop_front()
        {
            for change in step.changes {
                if let LibraryChange::Removed(ids) = change
                    && let Err(e) = catalog.forget_removed(&ids)
                {
                    // They only use space until the application closes.
                    tracing::warn!(error = %e, "Failed to forget removed photos");
                }
            }
        }
    }

    pub fn name_of_undo(&self) -> Option<&'static str> {
        self.done.back().map(|step| step.name)
    }

    pub fn name_of_redo(&self) -> Option<&'static str> {
        self.undone.last().map(|step| step.name)
    }

    /// Undo the last step. If it fails, nothing changes.
    pub fn undo(&mut self, catalog: &Catalog) -> Result<Option<UndoneStep>, ServiceError> {
        let Some(step) = self.done.back() else {
            return Ok(None);
        };
        let changed = catalog.undo(&step.changes)?;
        let result = UndoneStep {
            name: step.name,
            restored: removed_photos(step, &changed),
            removed: Vec::new(),
            changed,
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
            name: step.name,
            restored: Vec::new(),
            removed: removed_photos(step, &changed),
            changed,
        };
        self.done.extend(self.undone.pop());
        Ok(Some(result))
    }

    /// Forget folders and keywords that do not exist. A new one can get the same ID.
    pub fn retain(
        &mut self,
        has_folder: impl Fn(FolderId) -> bool,
        has_keyword: impl Fn(KeywordId) -> bool,
    ) {
        for step in self.done.iter_mut().chain(&mut self.undone) {
            step.changes.retain(|change| match change {
                LibraryChange::Folder { folder, .. } => has_folder(*folder),
                LibraryChange::Keyword { keyword, .. } => has_keyword(*keyword),
                LibraryChange::Value { .. } | LibraryChange::Removed(_) => true,
            });
        }
        self.done.retain(|step| !step.changes.is_empty());
        self.undone.retain(|step| !step.changes.is_empty());
    }
}

/// Those of the changed photos that the step removed.
fn removed_photos(step: &Step, changed: &[ImageId]) -> Vec<ImageId> {
    let is_removal = |change: &LibraryChange| matches!(change, LibraryChange::Removed(_));
    // No step contains both removed photos and other changes.
    if step.changes.iter().any(is_removal) {
        changed.to_vec()
    } else {
        Vec::new()
    }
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
