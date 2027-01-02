//! Using the same edits for several photos of the library.

use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::{AiDenoise, CameraProfile, EditGraph, Enlargement, ImageId};

use crate::develop::history::History;
use crate::develop::preset::{CopiedAdjustments, DevelopPreset};
use crate::develop::validation::{validate_develop_preset, validate_edit_graph};
use crate::error::ServiceError;

/// What can be copied from one photo to others.
#[derive(Debug, Clone, PartialEq)]
pub struct CopiedEdits {
    pub adjustments: Option<CopiedAdjustments>,
    /// Only for photos that can use it, see [`ProfileCheck`](crate::ProfileCheck).
    pub profile: Option<CameraProfile>,
    /// Removal of noise by a network.
    pub denoise: Option<AiDenoise>,
    /// More pixels from a network.
    pub enlargement: Option<Enlargement>,
}

impl CopiedEdits {
    /// Copy what was edited. `None` if there is nothing. Like other values that were not
    /// changed, the standard profile is not copied.
    pub fn from_graph(graph: &EditGraph) -> Option<Self> {
        let profile = Some(graph.profile.clone());
        let copied = Self {
            adjustments: CopiedAdjustments::from_graph(graph),
            profile: profile.filter(|profile| *profile != CameraProfile::Standard),
            denoise: graph.ai_denoise,
            enlargement: graph.enlargement,
        };
        (copied.count() > 0).then_some(copied)
    }

    /// Nothing but a camera profile.
    pub fn only_profile(profile: CameraProfile) -> Self {
        Self {
            adjustments: None,
            profile: Some(profile),
            denoise: None,
            enlargement: None,
        }
    }

    /// How many different things this contains.
    pub fn count(&self) -> usize {
        let adjustments = self.adjustments.as_ref();
        adjustments.map_or(0, CopiedAdjustments::count)
            + usize::from(self.profile.is_some())
            + usize::from(self.denoise.is_some())
            + usize::from(self.enlargement.is_some())
    }

    fn paste_to_graph(&self, graph: &mut EditGraph) {
        if let Some(adjustments) = &self.adjustments {
            adjustments.paste_to_graph(graph);
        }
        if let Some(profile) = &self.profile {
            graph.profile.clone_from(profile);
        }
        if self.denoise.is_some() {
            graph.ai_denoise = self.denoise;
        }
        if self.enlargement.is_some() {
            graph.enlargement = self.enlargement;
        }
    }
}

impl From<CopiedAdjustments> for CopiedEdits {
    fn from(adjustments: CopiedAdjustments) -> Self {
        Self {
            adjustments: Some(adjustments),
            profile: None,
            denoise: None,
            enlargement: None,
        }
    }
}

/// What to do with the edits of photos.
#[derive(Debug, Clone, PartialEq)]
pub enum EditChange {
    /// Use copied edits or those of a preset. Everything else stays.
    Paste(Box<CopiedEdits>),
    /// Remove all edits. The camera profile stays, and a RAW photo gets the sharpening back
    /// that it started with.
    Reset,
}

impl EditChange {
    /// The camera profile that photos would get.
    pub fn profile(&self) -> Option<&CameraProfile> {
        match self {
            Self::Paste(copied) => copied.profile.as_ref(),
            Self::Reset => None,
        }
    }

    /// The same for photos that cannot use the camera profile.
    pub fn without_profile(&self) -> Self {
        let mut change = self.clone();
        if let Self::Paste(copied) = &mut change {
            copied.profile = None;
        }
        change
    }

    /// Change the edits of one photo.
    pub fn apply(&self, graph: &mut EditGraph) {
        match self {
            Self::Paste(copied) => copied.paste_to_graph(graph),
            Self::Reset => *graph = graph.reset(),
        }
    }
}

/// Copy the edits of a photo that is not open. `None` if there are none.
pub fn copy_edits(catalog: &Catalog, id: ImageId) -> Result<Option<CopiedEdits>, ServiceError> {
    let (_, graph) = catalog.get_image(id)?;
    Ok(CopiedEdits::from_graph(&graph))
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
    let change = EditChange::Paste(Box::new(preset.to_copied().into()));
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
/// The closure runs before the history transaction. If another program edits the photo
/// meanwhile, nothing is saved and it fails with [`CatalogError::EditedElsewhere`]. It
/// returns `false` when the graph did not change.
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
    if catalog.get_image(id)?.1 != original {
        // The change is based on the earlier edits, but the history can belong to the later ones.
        return Err(CatalogError::EditedElsewhere.into());
    }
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
    history.save(catalog, id, &graph)?;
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
    use lumenark_core::{CreativeLook, ImageFormat, ImageRef, Layer, LookStyle};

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
        let copied = CopiedEdits::from_graph(&graph).unwrap();
        let paste = EditChange::Paste(Box::new(copied.clone()));
        assert!(change_edits(&catalog, target, &paste).unwrap());
        // Pasting the same again is not a step.
        assert!(!change_edits(&catalog, target, &paste).unwrap());
        let (_, graph) = catalog.get_image(target).unwrap();
        assert_eq!(graph.base.light.exposure, 1.0);
        assert_eq!(graph.layers, edited.layers);
        let flat = CopiedEdits {
            profile: Some(CameraProfile::Flat),
            ..copied
        };
        assert_eq!(copy_edits(&catalog, target).unwrap(), Some(flat));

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
    fn test_copy_profile() {
        let mut graph = EditGraph::new(ImageId::new());
        graph.profile = CameraProfile::Neutral;
        let copied = CopiedEdits::from_graph(&graph).unwrap();
        assert_eq!(copied, CopiedEdits::only_profile(CameraProfile::Neutral));
        assert_eq!(copied.count(), 1);

        graph.base.light.exposure = 1.0;
        let copied = CopiedEdits::from_graph(&graph).unwrap();
        assert_eq!(copied.count(), 2);
        let change = EditChange::Paste(Box::new(copied));
        assert_eq!(change.profile(), Some(&CameraProfile::Neutral));
        let mut target = EditGraph::new(graph.image_id);
        change.without_profile().apply(&mut target);
        assert_eq!(target.profile, CameraProfile::Standard);
        assert_eq!(target.base, graph.base);
        change.apply(&mut target);
        assert_eq!(target, graph);

        // Photos keep their profile if the copied photo had the standard one.
        graph.profile = CameraProfile::Standard;
        let copied = CopiedEdits::from_graph(&graph).unwrap();
        EditChange::Paste(Box::new(copied)).apply(&mut target);
        assert_eq!(target.profile, CameraProfile::Neutral);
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
