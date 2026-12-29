//! Finds masks in photos that are not open, and adds them as layers.

use std::sync::Arc;

use lumenark_catalog::Catalog;
use lumenark_core::{
    EditGraph, ImageRef, Layer, Mask, MaskCombine, MaskComponent, MaskShape, PersonPart,
    compute_file_hash,
};
use lumenark_image::{Renderer, decode_image_strict};

use crate::develop::commands::{DevelopCommandOutcome, NewLayer, add_layer_with_mask, make_layer};
use crate::develop::people::{Look, PeopleSearch};
use crate::develop::session::SubjectSearch;
use crate::develop::sky::SkySearch;
use crate::error::ServiceError;

/// What to select.
#[derive(Debug, Clone, PartialEq)]
pub enum WantedMask {
    /// What stands out inside of a box, from its top left to its bottom right corner. Both are fractions of the
    /// photo as its edits show it, so of the cropped and rotated one.
    Subject([[f32; 2]; 2]),
    Sky,
    /// Parts of everyone in the photo.
    People(Vec<PersonPart>),
}

/// Finds a mask without access to the catalog, so it can run on another thread.
pub struct MaskSearch {
    image: ImageRef,
    graph: EditGraph,
    wanted: WantedMask,
    layer: Layer,
}

/// A layer that only changes what was found in a photo.
pub struct FoundMask {
    image: ImageRef,
    look: Look,
    layer: Layer,
}

impl MaskSearch {
    /// The result becomes a layer like `new`, which has no mask of its own. Fails if the choices make no sense.
    pub fn new(
        image: ImageRef,
        graph: EditGraph,
        wanted: WantedMask,
        new: NewLayer,
    ) -> Result<Self, ServiceError> {
        let problem = match &wanted {
            WantedMask::Subject([from, to]) => {
                let is_inside = from.iter().chain(to).all(|side| (0.0..=1.0).contains(side));
                let is_box = from[0] < to[0] && from[1] < to[1];
                (!is_inside || !is_box).then_some(
                    "the area must go from its top left to its bottom right corner, with values from 0 to 1",
                )
            }
            WantedMask::People(parts) if parts.is_empty() => {
                Some("at least one part of people is required")
            }
            WantedMask::Sky | WantedMask::People(_) => None,
        };
        match problem {
            Some(problem) => Err(ServiceError::InvalidParameter(problem.into())),
            None => Ok(Self {
                image,
                graph,
                wanted,
                layer: make_layer(new)?,
            }),
        }
    }

    /// This is slow. Fails if the file is not the one of the catalog any more, or if nothing was found.
    pub fn run(self, renderer: &Renderer) -> Result<FoundMask, ServiceError> {
        let Self {
            image,
            graph,
            wanted,
            mut layer,
        } = self;
        if image.file_hash.is_empty() || compute_file_hash(&image.path)? != image.file_hash {
            return Err(ServiceError::DifferentFile(image.path));
        }
        let decoded = decode_image_strict(&image.path, &graph.profile)?;
        let photo = Arc::new(renderer.prepare(decoded.image, decoded.look));
        let shape = match wanted {
            WantedMask::Subject(area) => {
                let area = area_of_photo(area, &graph, photo.size());
                SubjectSearch::new(photo, area, &graph).run()?
            }
            WantedMask::Sky => SkySearch::new(photo, &graph).run()?,
            WantedMask::People(parts) => {
                let found = PeopleSearch::new(photo, &graph).run()?;
                let shape = found.mask(parts, Vec::new())?;
                if let MaskShape::People { image, .. } = &shape
                    && image.values().iter().all(|value| *value == 0)
                {
                    return Err(ServiceError::NoPeople);
                }
                shape
            }
        };
        layer.mask = Some(Mask::new(vec![MaskComponent {
            shape,
            combine: MaskCombine::Add,
        }]));
        Ok(FoundMask {
            image,
            look: Look::new(&graph),
            layer,
        })
    }
}

/// The same box in fractions of the photo without a crop and rotation.
fn area_of_photo(area: [[f32; 2]; 2], graph: &EditGraph, photo: [u32; 2]) -> [[f32; 2]; 2] {
    let [from, to] = area;
    let output = graph.geometry.output_size(photo);
    let frame = graph.geometry.frame(photo);
    // The photo can be rotated below the box.
    let corners = [from, [to[0], from[1]], to, [from[0], to[1]]].map(|corner| {
        let position = frame.to_photo([0, 1].map(|axis| corner[axis] * output[axis] as f32));
        [0, 1].map(|axis| position[axis] / photo[axis] as f32)
    });
    let limit = |start: f32, choose: fn(f32, f32) -> f32| {
        [0, 1].map(|axis| {
            let values = corners.iter().map(|corner| corner[axis].clamp(0.0, 1.0));
            values.fold(start, choose)
        })
    };
    [limit(1.0, f32::min), limit(0.0, f32::max)]
}

/// Add the layer as one step of the history.
///
/// Fails without a change if the lens correction, repairs, or rotation changed since, because the mask does not fit
/// then.
pub fn add_found_mask(
    catalog: &Catalog,
    found: FoundMask,
) -> Result<DevelopCommandOutcome, ServiceError> {
    let FoundMask { image, look, layer } = found;
    if catalog.get_image(image.id)?.0.file_hash != image.file_hash {
        return Err(ServiceError::DifferentFile(image.path));
    }
    add_layer_with_mask(catalog, image.id, layer, |graph| {
        if Look::new(graph) == look {
            Ok(())
        } else {
            Err(ServiceError::InvalidParameter(
                "the lens correction, repairs, or rotation changed during the search, so search again"
                    .into(),
            ))
        }
    })
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};
    use lumenark_core::{Adjustments, ImageFormat, LayerType};

    use super::*;

    /// A red square on grey, in the library.
    fn photo(folder: &std::path::Path) -> (Catalog, ImageRef) {
        let path = folder.join("a.png");
        let picture = RgbImage::from_fn(400, 200, |x, y| {
            let is_subject = (100..180).contains(&x) && (60..140).contains(&y);
            Rgb(if is_subject { [220, 30, 30] } else { [120; 3] })
        });
        picture.save(&path).unwrap();
        let hash = compute_file_hash(&path).unwrap();
        let image = ImageRef::new(path, 400, 200, ImageFormat::Png, hash);
        let catalog = Catalog::in_memory().unwrap();
        catalog.insert_image(&image).unwrap();
        (catalog, image)
    }

    fn search(catalog: &Catalog, image: &ImageRef, wanted: WantedMask) -> MaskSearch {
        let (image, graph) = catalog.get_image(image.id).unwrap();
        MaskSearch::new(image, graph, wanted, darker()).unwrap()
    }

    const AREA: WantedMask = WantedMask::Subject([[0.2, 0.2], [0.5, 0.8]]);

    fn darker() -> NewLayer {
        NewLayer {
            adjustments: Adjustments::with_exposure(-1.0),
            ..NewLayer::default()
        }
    }

    #[test]
    fn test_subject_becomes_a_layer() {
        let dir = tempfile::tempdir().unwrap();
        let (catalog, image) = photo(dir.path());
        let found = search(&catalog, &image, AREA).run(&Renderer::cpu());
        let outcome = add_found_mask(&catalog, found.unwrap()).unwrap();
        let (_, graph) = catalog.get_image(image.id).unwrap();
        assert_eq!(Some(graph.layers[0].id), outcome.layer_id);
        assert!(matches!(
            graph.layers[0].layer_type,
            LayerType::Adjustments(_)
        ));
        let mask = graph.layers[0].mask.as_ref().unwrap();
        assert!(matches!(
            mask.components[0].shape,
            MaskShape::Subject { .. }
        ));
        assert_eq!(catalog.list_history(image.id).unwrap().len(), 2);
    }

    #[test]
    fn test_mask_does_not_fit_after_other_edits() {
        let dir = tempfile::tempdir().unwrap();
        let (catalog, image) = photo(dir.path());
        let find = || {
            let search = search(&catalog, &image, AREA);
            search.run(&Renderer::cpu()).unwrap()
        };
        let found = find();
        let mut graph = catalog.get_image(image.id).unwrap().1;
        graph.base.light.contrast = 20.0;
        catalog.update_edit_graph(image.id, &graph).unwrap();
        // Another contrast does not move anything.
        assert!(add_found_mask(&catalog, found).is_ok());

        let found = find();
        let mut graph = catalog.get_image(image.id).unwrap().1;
        graph.geometry.turn(true);
        catalog.update_edit_graph(image.id, &graph).unwrap();
        let result = add_found_mask(&catalog, found);
        assert!(matches!(result, Err(ServiceError::InvalidParameter(_))));
        assert_eq!(catalog.get_image(image.id).unwrap().1, graph);
    }

    #[test]
    fn test_the_area_follows_the_rotation() {
        let mut graph = EditGraph::new(lumenark_core::ImageId::new());
        let area = [[0.0, 0.0], [0.5, 0.25]];
        assert_eq!(area_of_photo(area, &graph, [400, 200]), area);
        graph.geometry.turn(true);
        // The left side of the photo is the top now.
        let [from, to] = area_of_photo(area, &graph, [400, 200]);
        for (found, expected) in from.iter().chain(&to).zip([0.0, 0.5, 0.25, 1.0]) {
            assert!((found - expected).abs() < 1e-3, "{from:?} {to:?}");
        }
    }

    #[test]
    fn test_nothing_is_found_or_wanted() {
        let dir = tempfile::tempdir().unwrap();
        let (catalog, image) = photo(dir.path());
        let people = WantedMask::People(vec![PersonPart::Person]);
        let result = search(&catalog, &image, people).run(&Renderer::cpu());
        assert!(matches!(result, Err(ServiceError::NoPeople)));

        let (image, graph) = catalog.get_image(image.id).unwrap();
        for wanted in [
            WantedMask::People(Vec::new()),
            WantedMask::Subject([[0.5, 0.0], [0.5, 1.0]]),
            WantedMask::Subject([[0.0, 0.0], [1.5, 1.0]]),
            WantedMask::Subject([[f32::NAN, 0.0], [1.0, 1.0]]),
        ] {
            assert!(MaskSearch::new(image.clone(), graph.clone(), wanted, darker()).is_err());
        }

        let bad = NewLayer {
            opacity: 2.0,
            ..darker()
        };
        assert!(MaskSearch::new(image.clone(), graph, WantedMask::Sky, bad).is_err());

        std::fs::write(&image.path, "other").unwrap();
        let result = search(&catalog, &image, AREA).run(&Renderer::cpu());
        assert!(matches!(result, Err(ServiceError::DifferentFile(_))));
    }
}
