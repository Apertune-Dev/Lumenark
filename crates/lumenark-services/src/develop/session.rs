//! The editing session for one open image.

use std::sync::Arc;

use lumenark_catalog::Catalog;
use lumenark_core::{
    ADJUSTMENT_RANGE, Adjustments, CameraProfile, CreativeLook, DevelopCompatibilityReport,
    EditGraph, FocusInfo, Geometry, ImageRef, LayerId, LayerType, LensCorrection, LensProfile,
    MaskShape, MixerColor, Repair, WhiteBalance,
};
use lumenark_image::{
    GreySample, Histogram, HistogramTask, LensDatabase, LinearImage, Look, Metadata, Photo,
    Renderer, Shot,
};

use crate::develop::ai_denoise::Denoising;
use crate::develop::ai_sharpen::FoundSharpness;
use crate::develop::edge_brush::EdgeBrushes;
use crate::develop::history::{History, read_edits};
use crate::develop::mask_moves::MasksBefore;
use crate::error::ServiceError;

/// One open image: its catalog reference, edits, and unedited photo.
///
/// These always belong together. Replace the whole session to switch images.
pub struct ImageSession {
    pub(crate) image_ref: ImageRef,
    pub(crate) graph: EditGraph,
    /// Without noise if the edits ask for it and it is ready. Shared with exports that run in the
    /// background.
    pub(crate) photo: Arc<Photo>,
    /// Metadata of the file, for exports.
    pub(crate) metadata: Arc<Metadata>,
    /// The camera and lens that the photo was taken with.
    shot: Shot,
    /// The lens in the database, if it is known for sure.
    detected_lens: Option<String>,
    pub(super) history: History,
    /// Foreign-develop compatibility found while opening a new photo.
    develop_report: Option<DevelopCompatibilityReport>,
    /// Lets masks follow the lens correction.
    masks_before: MasksBefore,
    pub(crate) denoising: Denoising,
    pub(crate) sharpness: FoundSharpness,
    pub(crate) edge_brushes: EdgeBrushes,
}

/// What a preview shows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub geometry: Geometry,
    /// The layer whose mask is colored red.
    pub mask: Option<LayerId>,
    /// Leave out all edits except the geometry, the camera profile, and what the photo
    /// started with.
    pub is_unedited: bool,
}

/// One lens in the searchable list, owned so no database lock escapes the service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LensChoice {
    pub name: String,
    pub imported: bool,
}

/// Finds a subject, which can run on another thread.
pub struct SubjectSearch {
    photo: Arc<Photo>,
    area: [[f32; 2]; 2],
    lens: LensCorrection,
    repairs: Vec<Repair>,
}

impl SubjectSearch {
    pub(crate) fn new(photo: Arc<Photo>, area: [[f32; 2]; 2], graph: &EditGraph) -> Self {
        Self {
            photo,
            area,
            lens: graph.lens.clone(),
            repairs: graph.repairs.clone(),
        }
    }

    /// The mask of the subject. This is slow.
    pub fn run(self) -> Result<MaskShape, ServiceError> {
        let image = self
            .photo
            .find_subject(self.area, &self.lens, &self.repairs);
        Ok(MaskShape::Subject {
            area: self.area,
            image: image?.ok_or(ServiceError::NoSubject)?.into(),
        })
    }
}

impl ImageSession {
    pub(crate) fn new(
        image_ref: ImageRef,
        graph: EditGraph,
        photo: Photo,
        metadata: Metadata,
        detected_lens: Option<String>,
        history: History,
    ) -> Self {
        let photo = Arc::new(photo);
        Self {
            denoising: Denoising::new(Arc::clone(&photo)),
            sharpness: FoundSharpness::default(),
            shot: metadata.shot(),
            detected_lens,
            history,
            develop_report: None,
            image_ref,
            graph,
            photo,
            metadata: Arc::new(metadata),
            masks_before: MasksBefore::default(),
            edge_brushes: EdgeBrushes::default(),
        }
    }

    /// Metadata of the open image.
    pub fn image_ref(&self) -> &ImageRef {
        &self.image_ref
    }

    /// Current edits of the open image.
    pub fn graph(&self) -> &EditGraph {
        &self.graph
    }

    /// Foreign-develop compatibility found while opening a new photo.
    pub fn develop_report(&self) -> Option<&DevelopCompatibilityReport> {
        self.develop_report.as_ref()
    }

    pub(crate) fn set_develop_report(&mut self, report: Option<DevelopCompatibilityReport>) {
        self.develop_report = report;
    }

    /// Mutable access to the edit graph for layer operations.
    ///
    /// Call [`finish_step`](Self::finish_step) and [`save`](Self::save) once the
    /// user is done, not for every change.
    pub fn graph_mut(&mut self) -> &mut EditGraph {
        &mut self.graph
    }

    /// Width and height of the result in pixels, after cropping and turning.
    pub fn size(&self) -> [u32; 2] {
        self.graph.geometry.output_size(self.photo_size())
    }

    /// Width and height of the whole photo in pixels.
    pub fn photo_size(&self) -> [u32; 2] {
        self.photo.size()
    }

    /// How many stops brighter than white the file can get on a screen with a high dynamic range.
    /// RAW photos have no fixed limit.
    pub fn brighter_stops(&self) -> Option<f32> {
        self.photo.brighter_stops()
    }

    /// Crop, straighten, turn, or flip the photo. A crop that reaches beyond the photo is
    /// reduced.
    pub fn set_geometry(&mut self, geometry: Geometry) {
        self.graph.geometry = geometry.fitted(self.photo_size());
    }

    /// The camera and lens that the photo was taken with, as far as the camera stored them.
    pub fn shot(&self) -> &Shot {
        &self.shot
    }

    /// This photo ready for the print pipeline, with all strokes.
    pub fn print_photo(&mut self) -> crate::print::PrintPhoto {
        self.finish_edge_search();
        crate::print::PrintPhoto {
            photo: Arc::clone(&self.photo),
            graph: self.graph.clone(),
            networks: self.networks(),
            texts: crate::print::PrintTexts::of(&self.image_ref),
        }
    }

    /// Where the camera focused.
    pub fn focus(&self) -> &FocusInfo {
        self.metadata.focus()
    }

    /// The name of the lens in the lens database. `None` if it is not known for sure.
    pub fn detected_lens(&self) -> Option<&str> {
        self.detected_lens.as_deref()
    }

    /// How to correct the lens, if the photo itself contains it.
    pub fn embedded_lens(&self) -> Option<&LensProfile> {
        self.metadata.lens_profile()
    }

    /// Correct the lens as the photo itself describes it. Returns `false` if it does
    /// not, or if this cannot be calculated.
    pub fn use_embedded_lens(&mut self) -> bool {
        let Some(profile) = self.embedded_lens().cloned() else {
            return false;
        };
        self.set_lens(LensCorrection {
            profile: Some(profile),
            ..self.graph.lens.clone()
        })
        .is_ok()
    }

    /// Match metadata again after importing profiles. This never changes the edits.
    pub fn refresh_lens_detection(&mut self) {
        let detected = {
            let database = LensDatabase::shared();
            database.find(&self.shot).map(|lens| lens.name.clone())
        };
        self.detected_lens = detected;
    }

    /// Correct what the lens did to the photo. Masks stay at the same part of the photo.
    /// Returns an error without changing the edits if either correction cannot be calculated.
    ///
    /// Call [`finish_step`](Self::finish_step) and [`save`](Self::save) once the
    /// user is done, not for every slider step.
    pub fn set_lens(&mut self, lens: LensCorrection) -> Result<(), ServiceError> {
        // Afterwards, the area has to move along with the strokes.
        self.finish_edge_search();
        let photo = self.photo_size();
        let graph = &mut self.graph;
        self.masks_before
            .follow(&mut graph.layers, &graph.lens, &lens, photo)?;
        graph.lens = lens;
        Ok(())
    }

    /// Use the measured properties of a lens in the database, or none.
    ///
    /// `focal_length` and `aperture` replace missing or wrong values of the camera.
    /// Returns `false` if there is no usable lens with this name or its values are not finite.
    pub fn set_lens_profile(
        &mut self,
        lens: Option<&str>,
        focal_length: Option<f32>,
        aperture: Option<f32>,
    ) -> bool {
        let mut correction = self.graph.lens.clone();
        let Some(name) = lens else {
            correction.profile = None;
            return self.set_lens(correction).is_ok();
        };
        let shot = Shot {
            focal_length: focal_length.or(self.shot.focal_length),
            aperture: aperture.or(self.shot.aperture),
            ..self.shot.clone()
        };
        let database = LensDatabase::shared();
        let Some(lens) = database.named(name, &shot) else {
            return false;
        };
        let Some(profile) = database.profile_checked(lens, &shot, self.photo_size()) else {
            return false;
        };
        correction.profile = Some(profile);
        self.set_lens(correction).is_ok()
    }

    /// The profiles that this photo can use without an imported file. Empty if it is no RAW
    /// photo.
    pub fn camera_profiles(&self) -> Vec<CameraProfile> {
        let Some(look) = self.photo.look() else {
            return Vec::new();
        };
        let embedded = look
            .has_embedded_profile()
            .then_some(CameraProfile::Embedded);
        CameraProfile::BUILT_IN
            .into_iter()
            .chain(embedded)
            .collect()
    }

    /// Whether imported camera profiles work for this photo.
    pub fn can_use_profiles(&self) -> bool {
        self.photo.look().is_some_and(Look::can_use_profiles)
    }

    /// Read the colors of a RAW photo in another way.
    pub fn set_camera_profile(&mut self, profile: CameraProfile) {
        self.graph.profile = profile;
    }

    /// Put a style on top of all other edits, or remove it.
    ///
    /// Call [`finish_step`](Self::finish_step) and [`save`](Self::save) once the
    /// user is done, not for every slider step.
    pub fn set_look(&mut self, look: Option<CreativeLook>) {
        self.graph.look = look;
    }

    /// Names of lenses that contain all words of `query`, the most likely ones first.
    pub fn search_lenses(&self, query: &str) -> Vec<LensChoice> {
        let database = LensDatabase::shared();
        database
            .search(query, &self.shot)
            .into_iter()
            .map(|lens| LensChoice {
                name: lens.name.clone(),
                imported: lens.is_imported(),
            })
            .collect()
    }

    /// Prepare to find a subject in an area, given as its top left and bottom right corner
    /// in fractions of the photo.
    pub fn subject_search(&self, area: [[f32; 2]; 2]) -> SubjectSearch {
        SubjectSearch::new(Arc::clone(&self.photo), area, &self.graph)
    }

    /// Brightness of the photo without adjustments at a position given as fractions of its
    /// size, for setting up luminance range masks.
    pub fn luminance_at(&self, position: [f32; 2]) -> Result<f32, ServiceError> {
        Ok(self.photo.luminance_at(position, &self.graph)?)
    }

    /// The color to select with a color range mask at a position given as fractions of the size.
    pub fn range_color_at(&self, position: [f32; 2]) -> Result<[f32; 3], ServiceError> {
        Ok(self.photo.range_color_at(position, &self.graph)?)
    }

    /// Render the whole image at full resolution with all edits applied.
    pub fn render_full(&self, renderer: &Renderer) -> Result<LinearImage, ServiceError> {
        Ok(renderer.render_full(&self.photo, &self.graph)?)
    }

    /// The finished histogram, or the task again if it is not ready.
    pub fn finish_histogram(
        &self,
        renderer: &Renderer,
        task: HistogramTask,
    ) -> Result<Result<Histogram, HistogramTask>, ServiceError> {
        Ok(renderer.finish_histogram(&self.photo, &self.graph, task)?)
    }

    /// Set the adjustments of the whole image.
    ///
    /// Call [`finish_step`](Self::finish_step) and [`save`](Self::save) once the
    /// user is done, not for every slider step.
    pub fn set_adjustments(&mut self, adjustments: Adjustments) {
        self.graph.base = adjustments;
    }

    /// The color at a position, given as fractions of the size, with the white balance of a layer
    /// or only that of the background, and what would make it grey.
    pub fn grey_sample(
        &self,
        position: [f32; 2],
        layer: Option<LayerId>,
    ) -> Result<GreySample, ServiceError> {
        let mut shown = self.graph.base.white_balance;
        let layer = layer.and_then(|id| self.graph.layer(id));
        if let Some(LayerType::Adjustments(adjustments)) = layer.map(|layer| &layer.layer_type) {
            shown.temperature += adjustments.white_balance.temperature;
            shown.tint += adjustments.white_balance.tint;
        }
        Ok(self.photo.grey_sample(position, &self.graph, shown)?)
    }

    /// Set the white balance so that the color at a position, given as fractions of the size,
    /// becomes grey. Nothing changes if that place says nothing about the light.
    ///
    /// A layer with adjustments gets what is missing after the white balance of the background.
    /// Otherwise, the background changes.
    pub fn pick_white_balance(
        &mut self,
        position: [f32; 2],
        layer: Option<LayerId>,
    ) -> Result<GreySample, ServiceError> {
        let sample = self.grey_sample(position, layer)?;
        let Ok(wanted) = sample.white_balance else {
            return Ok(sample);
        };
        let base = self.graph.base.white_balance;
        let layer = layer.and_then(|id| self.graph.layer_mut(id));
        if let Some(LayerType::Adjustments(adjustments)) = layer.map(|layer| &mut layer.layer_type)
        {
            let rest = |wanted: f32, base: f32| {
                (wanted - base).clamp(*ADJUSTMENT_RANGE.start(), *ADJUSTMENT_RANGE.end())
            };
            adjustments.white_balance = WhiteBalance {
                temperature: rest(wanted.temperature, base.temperature),
                tint: rest(wanted.tint, base.tint),
            };
        } else {
            self.graph.base.white_balance = wanted;
        }
        Ok(sample)
    }

    /// The color to choose in the mixer of a layer, or of the background, to change what is
    /// at a position. `None` if the photo is grey there.
    ///
    /// The position is given as fractions of the size. Other layers are not considered.
    pub fn mixer_color_at(
        &self,
        position: [f32; 2],
        layer: Option<LayerId>,
    ) -> Result<Option<MixerColor>, ServiceError> {
        let (photo, graph) = (&self.photo, &self.graph);
        Ok(
            match layer.and_then(|id| graph.layer(id)).map(|l| &l.layer_type) {
                Some(LayerType::Adjustments(adjustments)) => {
                    photo.mixer_color_at(position, graph, Some(&graph.base), adjustments)?
                }
                Some(LayerType::Group { .. } | LayerType::Effect(_)) => None,
                None => photo.mixer_color_at(position, graph, None, &graph.base)?,
            },
        )
    }

    /// Combine all changes since the last call into one step that can be undone.
    ///
    /// Does nothing if there were none.
    pub fn finish_step(&mut self) {
        self.history.finish_step(&self.graph);
    }

    /// Go back by one step. Returns whether there was one.
    pub fn undo(&mut self) -> bool {
        self.finish_step();
        let Some(graph) = self.history.undo() else {
            return false;
        };
        self.graph = graph;
        true
    }

    /// Repeat the step that was undone last. Returns whether there was one.
    pub fn redo(&mut self) -> bool {
        self.finish_step();
        let Some(graph) = self.history.redo() else {
            return false;
        };
        self.graph = graph;
        true
    }

    pub fn can_undo(&self) -> bool {
        self.history.can_undo(&self.graph)
    }

    pub fn can_redo(&self) -> bool {
        self.history.can_redo(&self.graph)
    }

    /// The history of the open image, for the UI.
    pub fn history(&self) -> &History {
        &self.history
    }

    /// Revert to the state at `position`, appended as a new step. Returns
    /// whether the state changed.
    pub fn revert_to(&mut self, position: i64) -> bool {
        self.finish_step();
        let Some(graph) = self.history.revert_to(position) else {
            return false;
        };
        self.graph = graph;
        true
    }

    /// Name the current state as a snapshot.
    pub fn create_snapshot(&mut self, name: &str) {
        self.history.create_snapshot(name, &self.graph);
    }

    /// Save the edits and the history to the catalog, in one transaction.
    pub fn save(&mut self, catalog: &Catalog) -> Result<(), ServiceError> {
        self.finish_edge_search();
        self.history.save(catalog, self.image_ref.id, &self.graph)
    }

    /// Save after another program edited the photo. The user goes on with their own edits, and
    /// the others stay in the history.
    pub fn save_after_others(&mut self, catalog: &Catalog) -> Result<(), ServiceError> {
        self.finish_edge_search();
        let id = self.image_ref.id;
        self.history
            .continue_after_others(catalog, id, &self.graph)?;
        self.save(catalog)
    }

    /// Show edits that another program made. Returns whether there are any. Edits that are not
    /// saved yet must be saved first.
    pub fn read_others(&mut self, catalog: &Catalog) -> Result<bool, ServiceError> {
        let id = self.image_ref.id;
        let (image, graph, history) = read_edits(catalog, id)?;
        let is_same = graph == self.graph && self.history.is_up_to_date(catalog, id)?;
        self.image_ref = image;
        if !is_same {
            self.skip_edge_search();
            self.graph = graph;
            self.history = history;
        }
        Ok(!is_same)
    }

    /// Who made the current edits, if that was somebody else in a shared project.
    pub fn author(&self) -> Option<&str> {
        let current = self.history.current_position();
        let entry = self.history.log().iter().find(|e| e.position == current);
        entry?.author.as_deref()
    }

    /// Who else edited the photo last.
    pub fn last_other_author(&self) -> Option<&str> {
        let mut log = self.history.log().iter().rev();
        log.find_map(|entry| entry.author.as_deref())
    }

    /// Replace the edit graph, used when switching between virtual copies.
    ///
    /// Also updates the image reference so saves go to the correct variant, and
    /// the history, which belongs to the other copy.
    pub fn replace_graph(&mut self, image_ref: ImageRef, graph: EditGraph, history: History) {
        self.skip_edge_search();
        self.history = history;
        self.image_ref = image_ref;
        self.graph = graph;
    }
}
