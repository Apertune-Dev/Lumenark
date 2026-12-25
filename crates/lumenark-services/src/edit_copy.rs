//! Using the same edits for several photos of the library.

use lumenark_catalog::{Catalog, HistorySave};
use lumenark_core::{EditGraph, ImageId};

use crate::develop_preset::{CopiedAdjustments, DevelopPreset};
use crate::error::ServiceError;
use crate::history::History;
use crate::validation::{validate_develop_preset, validate_edit_graph};

/// What to do with the edits of photos.
#[derive(Debug, Clone, PartialEq)]
pub enum EditChange {
    /// Use copied adjustments or those of a preset. Everything else stays.
    Paste(Box<CopiedAdjustments>),
    /// Remove all edits. The camera profile stays, because it is how the photo is read.
    Reset,
}

impl EditChange {
    /// Change the edits of one photo.
    pub fn apply(&self, graph: &mut EditGraph) {
        match self {
            Self::Paste(copied) => copied.paste_to_graph(graph),
            Self::Reset => {
                *graph = EditGraph {
                    profile: graph.profile.clone(),
                    ..EditGraph::new(graph.image_id)
                };
            }
        }
    }
}

/// Copy the adjustments of a photo that is not open. `None` if it has none.
pub fn copy_edits(
    catalog: &Catalog,
    id: ImageId,
) -> Result<Option<CopiedAdjustments>, ServiceError> {
    let (_, graph) = catalog.get_image(id)?;
    Ok(CopiedAdjustments::from_graph(&graph))
}

/// Change the edits of a photo that is not open, as a step of its history. Returns whether they
/// are different now.
pub fn change_edits(
    catalog: &Catalog,
    id: ImageId,
    change: &EditChange,
) -> Result<bool, ServiceError> {
    change_edit_graph(catalog, id, |graph| {
        change.apply(graph);
        Ok(())
    })
}

/// Graph and catalog effects of one preset application.
#[derive(Debug, Clone, Copy)]
pub struct DevelopPresetOutcome {
    pub changed: bool,
    pub catalog_changed: bool,
}

/// Apply a develop preset only when the MCP-editable graph subset is valid:
/// base/look adjustments, layers, and masks. Repairs, lens, geometry, profiles,
/// and plugin effects are preserved but not validated here. Validation happens
/// before the history transaction, so a bad preset cannot leave edits or history.
pub fn apply_develop_preset(
    catalog: &Catalog,
    id: ImageId,
    preset: &DevelopPreset,
) -> Result<bool, ServiceError> {
    apply_develop_preset_detailed(catalog, id, preset).map(|outcome| outcome.changed)
}

/// Detailed variant that distinguishes graph edits from any catalog write.
pub fn apply_develop_preset_detailed(
    catalog: &Catalog,
    id: ImageId,
    preset: &DevelopPreset,
) -> Result<DevelopPresetOutcome, ServiceError> {
    validate_develop_preset(preset)?;
    let change = EditChange::Paste(Box::new(preset.to_copied()));
    let (commit, ()) = change_edit_graph_with_outcome(catalog, id, |graph| {
        change.apply(graph);
        validate_edit_graph(graph)
    })?;
    Ok(DevelopPresetOutcome {
        changed: commit.graph_changed,
        catalog_changed: commit.catalog_changed,
    })
}

/// Apply a validated change to a closed catalog graph and save it through history.
///
/// The closure runs before the history transaction. Callers must enforce exclusive
/// catalog ownership or add an optimistic concurrency check before using this for
/// concurrent writers. It returns `false` when the graph did not change.
pub fn change_edit_graph(
    catalog: &Catalog,
    id: ImageId,
    change: impl FnOnce(&mut EditGraph) -> Result<(), ServiceError>,
) -> Result<bool, ServiceError> {
    change_edit_graph_with_outcome(catalog, id, change).map(|(commit, ())| commit.graph_changed)
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct EditCommit {
    pub graph_changed: bool,
    pub catalog_changed: bool,
}

/// Variant that returns the closure's outcome with the commit result.
pub(crate) fn change_edit_graph_with_outcome<R>(
    catalog: &Catalog,
    id: ImageId,
    change: impl FnOnce(&mut EditGraph) -> Result<R, ServiceError>,
) -> Result<(EditCommit, R), ServiceError> {
    let (_, original) = catalog.get_image(id)?;
    let mut graph = original.clone();
    // Validation in `change` must finish before ensure_history can insert a
    // baseline. Pass the original, not the edited graph, for that baseline.
    let outcome = change(&mut graph)?;
    let history_was_missing = catalog.list_history(id)?.is_empty();
    let mut history = History::load_from(catalog, id, &original)?;
    let graph_changed = history.finish_step(&graph);
    if !graph_changed {
        return Ok((
            EditCommit {
                graph_changed,
                catalog_changed: history_was_missing,
            },
            outcome,
        ));
    }
    let (new_entries, renamed) = history.pending_save();
    catalog.save_history(
        id,
        &HistorySave {
            graph: &graph,
            position: history.current_position(),
            new_entries: &new_entries,
            renamed: &renamed,
        },
    )?;
    Ok((
        EditCommit {
            graph_changed,
            catalog_changed: true,
        },
        outcome,
    ))
}

#[cfg(test)]
mod tests {
    use lumenark_core::{CameraProfile, CreativeLook, ImageFormat, ImageRef, Layer, LookStyle};

    use super::*;

    #[test]
    fn test_change_edits() {
        let catalog = Catalog::in_memory().unwrap();
        let image = |name: &str| ImageRef::new(name.into(), 4, 4, ImageFormat::Jpeg, name.into());
        let (source, target) = (image("a.jpg"), image("b.jpg"));
        let mut edited = EditGraph::new(target.id);
        edited.profile = CameraProfile::Flat;
        edited.add_layer(Layer::adjustments("Sky", Default::default()));
        catalog.insert_image(&source).unwrap();
        catalog.insert_image_with_graph(&target, &edited).unwrap();
        let (source, target) = (source.id, target.id);
        assert_eq!(copy_edits(&catalog, source).unwrap(), None);

        let mut graph = EditGraph::new(source);
        graph.base.light.exposure = 1.0;
        let copied = CopiedAdjustments::from_graph(&graph).unwrap();
        let paste = EditChange::Paste(Box::new(copied.clone()));
        assert!(change_edits(&catalog, target, &paste).unwrap());
        // Pasting the same again is not a step.
        assert!(!change_edits(&catalog, target, &paste).unwrap());
        let (_, graph) = catalog.get_image(target).unwrap();
        assert_eq!(graph.base.light.exposure, 1.0);
        assert_eq!(graph.layers, edited.layers);
        assert_eq!(copy_edits(&catalog, target).unwrap(), Some(copied));

        assert!(change_edits(&catalog, target, &EditChange::Reset).unwrap());
        let (_, reset) = catalog.get_image(target).unwrap();
        let mut expected = EditGraph::new(target);
        expected.profile = CameraProfile::Flat;
        assert_eq!(reset, expected);

        // Both can be undone in Develop.
        let mut history = History::load_from(&catalog, target, &reset).unwrap();
        assert_eq!(history.undo(), Some(graph));
        assert_eq!(history.undo(), Some(edited));
    }

    #[test]
    fn invalid_preset_does_not_save_edits_or_history() {
        let catalog = Catalog::in_memory().unwrap();
        let image = ImageRef::new(
            "/photos/target.jpg".into(),
            4,
            4,
            ImageFormat::Jpeg,
            String::new(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        let before = catalog.get_image(id).unwrap().1;
        let mut source = EditGraph::new(ImageId::new());
        source.base.light.contrast = 101.0;
        let preset = DevelopPreset::from_graph("Invalid".into(), &source).unwrap();

        assert!(apply_develop_preset(&catalog, id, &preset).is_err());
        assert_eq!(catalog.get_image(id).unwrap().1, before);
        assert_eq!(catalog.list_history(id).unwrap().len(), 1);
    }

    #[test]
    fn invalid_command_does_not_create_missing_history() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("history.lumcat");
        let catalog = Catalog::create(&path).unwrap();
        let image = ImageRef::new(
            "/photos/target.jpg".into(),
            4,
            4,
            ImageFormat::Jpeg,
            String::new(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        let before = catalog.get_image(id).unwrap().1;
        let connection = rusqlite::Connection::open(&path).unwrap();
        connection
            .execute(
                "DELETE FROM history_entries WHERE image_id = ?1",
                rusqlite::params![id.to_string()],
            )
            .unwrap();
        drop(connection);
        assert!(catalog.list_history(id).unwrap().is_empty());

        let invalid = change_edit_graph(&catalog, id, |graph| {
            graph.base.light.contrast = 101.0;
            validate_edit_graph(graph)
        });
        assert!(invalid.is_err());
        assert!(catalog.list_history(id).unwrap().is_empty());
        assert_eq!(catalog.get_image(id).unwrap().1, before);

        let changed = change_edit_graph(&catalog, id, |graph| {
            graph.base.light.exposure = 1.0;
            validate_edit_graph(graph)
        })
        .unwrap();
        assert!(changed);
        let history = catalog.list_history(id).unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].graph, before);
        assert_eq!(history[1].graph.base.light.exposure, 1.0);
    }

    #[test]
    fn invalid_look_preset_does_not_save_edits_or_history() {
        let catalog = Catalog::in_memory().unwrap();
        let image = ImageRef::new(
            "/photos/target.jpg".into(),
            4,
            4,
            ImageFormat::Jpeg,
            String::new(),
        );
        let id = image.id;
        catalog.insert_image(&image).unwrap();
        let before = catalog.get_image(id).unwrap().1;
        let mut source = EditGraph::new(ImageId::new());
        source.look = Some(CreativeLook {
            name: "Invalid look".into(),
            amount: 101.0,
            style: LookStyle::Adjustments(Box::default()),
        });
        let preset = DevelopPreset::from_graph("Invalid look".into(), &source).unwrap();

        assert!(apply_develop_preset(&catalog, id, &preset).is_err());
        assert_eq!(catalog.get_image(id).unwrap().1, before);
        assert_eq!(catalog.list_history(id).unwrap().len(), 1);
    }
}
