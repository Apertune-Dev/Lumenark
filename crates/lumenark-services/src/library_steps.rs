//! What the user can undo in the library.

use std::collections::{HashSet, VecDeque};

use lumenark_catalog::{Catalog, LibraryChange, PhotoValue};
use lumenark_core::{Description, DescriptionText, ImageId};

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
        name: &'static str,
        changes: Vec<LibraryChange>,
        joins_last: bool,
    ) -> bool {
        if changes.is_empty() {
            return false;
        }
        self.undone.clear();
        if joins_last && let Some(last) = self.done.back_mut() {
            last.changes.extend(changes);
            return true;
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
        true
    }

    pub fn name_of_undo(&self) -> Option<&'static str> {
        self.done.back().map(|step| step.name)
    }

    pub fn name_of_redo(&self) -> Option<&'static str> {
        self.undone.last().map(|step| step.name)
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
                LibraryChange::Removed(ids) => Some(ids.as_slice()),
                _ => None,
            })
            .flatten()
            .copied()
            .collect();
        if !removed.is_empty()
            && let Err(e) = catalog.forget_removed(&removed)
        {
            tracing::warn!(error = %e, "Failed to forget removed photos");
        }
        self.done.clear();
        self.undone.clear();
    }

    /// Undo the last step. If it fails, nothing changes.
    pub fn undo(&mut self, catalog: &Catalog) -> Result<Option<UndoneStep>, ServiceError> {
        let Some(step) = self.done.back() else {
            return Ok(None);
        };
        let changed = catalog.undo(&step.changes)?;
        let result = UndoneStep {
            name: step.name,
            restored: removed_photos(step, &changed.images),
            changes_nodes: changed.has_nodes,
            changes_kept: changed.has_kept,
            removed: Vec::new(),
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
            name: step.name,
            restored: Vec::new(),
            removed: removed_photos(step, &changed.images),
            changes_nodes: changed.has_nodes,
            changes_kept: changed.has_kept,
            changed: changed.images,
        };
        self.done.extend(self.undone.pop());
        Ok(Some(result))
    }
}

/// Those of the changed photos that the step removed.
fn removed_photos(step: &Step, changed: &[ImageId]) -> Vec<ImageId> {
    let removals = step.changes.iter().filter_map(|change| match change {
        LibraryChange::Removed(ids) => Some(ids),
        _ => None,
    });
    let removed: HashSet<_> = removals.flatten().collect();
    let changed = changed.iter().filter(|id| removed.contains(id));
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
