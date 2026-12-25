//! Using the same edits for several photos of the library.

use lumenark_catalog::{Catalog, HistorySave};
use lumenark_core::{EditGraph, ImageId};

use crate::develop_preset::CopiedAdjustments;
use crate::error::ServiceError;
use crate::history::History;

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
    let (_, mut graph) = catalog.get_image(id)?;
    let mut history = History::load_from(catalog, id, &graph)?;
    change.apply(&mut graph);
    if !history.finish_step(&graph) {
        return Ok(false);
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
    Ok(true)
}

#[cfg(test)]
mod tests {
    use lumenark_core::{CameraProfile, ImageFormat, ImageRef, Layer};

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
}
