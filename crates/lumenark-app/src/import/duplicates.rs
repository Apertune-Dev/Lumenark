//! Comparing photos at the source with those that the library may have already, to choose which
//! ones to keep. It replaces the grid of the import view while it is open.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, Rect, Sense, Vec2, pos2, vec2};
use lumenark_catalog::Catalog;
use lumenark_core::{EditGraph, ImageId, ImageRef};
use lumenark_image::Renderer;
use lumenark_services::{
    DuplicateAction, ImageSession, ImportCandidate, LoadedPhoto, MatchKind, Shown, open_loaded,
};

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::backup_window::size_text;
use crate::develop::canvas::ImageCanvas;
use crate::develop::preview::PreviewTexture;
use crate::import::view::{
    ImportView, Item, PhotoList, import_presence, import_task_error, with_english_localizer,
};
use crate::library::view::{paint_badge, paint_no_preview, paint_texture};
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage};
use crate::tasks::TaskError;
use crate::theme;

/// Of the photos in the strip at the bottom.
pub(crate) const STRIP_CELL: Vec2 = vec2(104.0, 78.0);
/// Of the photos of the library, if there are several.
const VERSION_CELL: Vec2 = vec2(84.0, 63.0);
pub(crate) const GAP: f32 = 6.0;
/// Between the lines about a photo.
pub(crate) const FACTS_SPACING: f32 = 2.0;

/// What happens to a photo that the library may have already.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) enum Choice {
    Skip,
    Replace,
    KeepBoth,
}

impl Choice {
    pub const ALL: [Self; 3] = [Self::Skip, Self::Replace, Self::KeepBoth];

    /// Stable key used by the complete choice messages.
    pub(crate) fn key(self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::Replace => "replace",
            Self::KeepBoth => "keep-both",
        }
    }

    pub fn name(self, localization: &Localizer) -> String {
        let args = MessageArgs::new().with("choice", self.key());
        localization.format(MessageId::ImportChoiceName, &args)
    }

    fn description(self, localization: &Localizer) -> String {
        let args = MessageArgs::new().with("choice", self.key());
        localization.format(MessageId::ImportChoiceDescription, &args)
    }

    pub(crate) fn color(self) -> Color32 {
        match self {
            Self::Skip => Color32::WHITE,
            Self::Replace => Color32::from_rgb(255, 180, 90),
            Self::KeepBoth => Color32::from_rgb(130, 215, 140),
        }
    }
}

impl Item {
    /// Whether the library may have the photo, so that the user can decide.
    pub fn is_duplicate(&self) -> bool {
        !self.candidate.matches.is_empty()
    }

    fn is_same_content(&self) -> bool {
        self.kind() == Some(MatchKind::SameContent)
    }

    /// The best reason why the library may have the photo.
    fn kind(&self) -> Option<MatchKind> {
        let kinds = [
            MatchKind::SameContent,
            MatchKind::SameShot,
            MatchKind::SimilarLook,
        ];
        let matches = &self.candidate.matches;
        kinds
            .into_iter()
            .find(|kind| matches.iter().any(|photo| photo.kind == *kind))
    }

    pub fn choice(&self) -> Choice {
        match &self.resolution {
            _ if !self.is_selected => Choice::Skip,
            Some(DuplicateAction::Replace(_)) => Choice::Replace,
            Some(DuplicateAction::KeepBoth) => Choice::KeepBoth,
            // Like an import without a choice.
            None if self.is_same_content() => Choice::Skip,
            None => Choice::KeepBoth,
        }
    }

    /// Whether importing it does not add or replace a photo.
    pub fn is_skipped(&self) -> bool {
        let is_imported = self.candidate.is_imported == Some(true);
        self.choice() == Choice::Skip || (is_imported && self.resolution.is_none())
    }

    /// What to show on top of the photo.
    pub fn duplicate_badge(&self, localization: &Localizer) -> (String, Color32) {
        let choice = self.choice();
        let kind = match (&self.resolution, choice) {
            (Some(_), Choice::Replace) => "replaces",
            (Some(_), Choice::KeepBoth) => "keep-both",
            _ if self.is_same_content() => "in-library",
            _ if self.kind() == Some(MatchKind::SameShot) => "same-shot",
            _ => "similar-in-library",
        };
        let is_chosen = self.resolution.is_some();
        let color = if is_chosen {
            choice.color()
        } else {
            Color32::WHITE
        };
        let args = MessageArgs::new().with("kind", kind);
        (localization.format(MessageId::ImportBadge, &args), color)
    }
}

impl PhotoList {
    /// Positions of the photos that the library may have, without those that are not imported
    /// because of their format.
    pub fn duplicates(&self) -> Vec<usize> {
        let items = self.items.iter().enumerate();
        let duplicates = items.filter(|(_, item)| item.is_duplicate() && self.has_format(item));
        duplicates.map(|(index, _)| index).collect()
    }

    /// The photos of the library that the user keeps next to new ones.
    pub fn kept_with(
        &self,
        choices: &HashMap<PathBuf, DuplicateAction>,
    ) -> HashMap<PathBuf, Vec<PathBuf>> {
        let candidates = self.items.iter().map(|item| &item.candidate);
        let kept = candidates
            .filter(|photo| choices.get(&photo.path) == Some(&DuplicateAction::KeepBoth))
            .map(|photo| {
                let matches = photo.matches.iter().map(|found| found.photo.clone());
                (photo.path.clone(), matches.collect())
            });
        kept.collect()
    }

    /// Decide about a duplicate. `photo` is the file of the library to replace. Without it, that
    /// is the first one that can be replaced.
    pub fn choose(&mut self, index: usize, choice: Choice, photo: Option<&Path>) {
        let resolution = match choice {
            Choice::Skip => None,
            Choice::KeepBoth => Some(DuplicateAction::KeepBoth),
            Choice::Replace => {
                let matches = &self.items[index].candidate.matches;
                let mut matches = matches.iter().filter(|found| found.can_replace);
                let found = matches.find(|found| photo.is_none_or(|path| found.photo == path));
                let Some(found) = found else {
                    return;
                };
                Some(DuplicateAction::Replace(found.photo.clone()))
            }
        };
        if choice == Choice::Replace {
            // Only one file can take the place of a photo.
            for item in &mut self.items {
                if item.resolution == resolution {
                    (item.resolution, item.is_selected) = (None, false);
                }
            }
        }
        let item = &mut self.items[index];
        item.is_selected = choice != Choice::Skip;
        item.resolution = resolution;
        self.apply_filter();
    }

    /// Photos that are duplicates in the same way as this one, to decide about them together.
    fn similar(&self, index: usize) -> Vec<usize> {
        let kind = self.items[index].kind();
        // Whether photos only look similar must be decided for each one.
        if kind == Some(MatchKind::SimilarLook) {
            return vec![index];
        }
        let mut similar = self.duplicates();
        similar.retain(|other| self.items[*other].kind() == kind);
        similar
    }

    /// Decide about all photos like this one.
    fn choose_for_similar(&mut self, index: usize, choice: Choice) {
        let mut replaced = Vec::new();
        for other in self.similar(index) {
            if choice == Choice::Replace {
                let matches = &self.items[other].candidate.matches;
                let mut free = matches
                    .iter()
                    .filter(|found| found.can_replace && !replaced.contains(&found.photo));
                let Some(photo) = free.next().map(|found| found.photo.clone()) else {
                    continue;
                };
                self.choose(other, choice, Some(&photo));
                replaced.push(photo);
            } else {
                self.choose(other, choice, None);
            }
        }
    }
}

/// A photo of the library that can be compared, which can be a virtual copy.
struct Version {
    image: ImageRef,
    is_edited: bool,
    file_size: Option<u64>,
    can_replace: bool,
}

/// A file, and the entry of the library to open for it.
pub(crate) type Source = (PathBuf, Option<ImageId>);

/// One of the two large photos.
#[derive(Default)]
pub(crate) struct Side {
    pub canvas: ImageCanvas,
    session: Option<(Source, ImageSession)>,
    /// The edits that the photo was opened with.
    own_edits: Option<EditGraph>,
    running: Option<(Source, Background<Box<LoadedPhoto>>)>,
    /// Raw loading diagnostics stay raw; the status cache only owns their text.
    failed: Option<(Source, StatusMessage)>,
}

impl Side {
    pub fn new() -> Self {
        Self {
            canvas: ImageCanvas::full(),
            ..Self::default()
        }
    }

    /// Compatibility entry point for the not-yet-migrated Library review.
    pub fn load(
        &mut self,
        source: &Source,
        catalog: Option<&Catalog>,
        start: impl FnOnce(PathBuf) -> Background<Box<LoadedPhoto>>,
    ) {
        with_english_localizer(|localization| {
            self.load_localized(source, catalog, start, localization);
        });
    }

    /// Load a photo unless it is there. One after the other, because each needs much memory.
    pub fn load_localized(
        &mut self,
        source: &Source,
        catalog: Option<&Catalog>,
        start: impl FnOnce(PathBuf) -> Background<Box<LoadedPhoto>>,
        localization: &Localizer,
    ) {
        if let Some((of, work)) = &self.running
            && let Some(result) = work.result()
        {
            if of == source {
                let open = |photo: Box<LoadedPhoto>| -> Result<_, TaskError> {
                    Ok(open_loaded(catalog, *photo, source.1)?)
                };
                match result.and_then(open) {
                    Ok(session) => {
                        self.own_edits = Some(session.graph().clone());
                        self.session = Some((source.clone(), session));
                    }
                    Err(e) => {
                        self.failed = Some((
                            source.clone(),
                            import_task_error(
                                localization,
                                MessageId::TechnicalDetails,
                                e.as_ref(),
                            ),
                        ));
                    }
                }
            }
            self.running = None;
        }
        self.session.take_if(|(of, _)| of != source);
        self.failed.take_if(|(of, _)| of != source);
        if self.session.is_none() && self.failed.is_none() && self.running.is_none() {
            self.running = Some((source.clone(), start(source.0.clone())));
        }
    }

    /// Whether a photo is being read.
    pub fn is_loading(&self) -> bool {
        self.running.is_some()
    }

    pub fn session(&self) -> Option<&ImageSession> {
        self.session.as_ref().map(|(_, session)| session)
    }

    /// Show the photo with other edits, or with its own again. Returns whether it looks different
    /// now.
    fn show_edits(&mut self, edits: Option<&EditGraph>) -> bool {
        let Some((_, session)) = &mut self.session else {
            return false;
        };
        let Some(mut wanted) = edits.or(self.own_edits.as_ref()).cloned() else {
            return false;
        };
        wanted.image_id = session.image_ref().id;
        let is_changed = *session.graph() != wanted;
        if is_changed {
            *session.graph_mut() = wanted;
        }
        is_changed
    }
}

/// The photo that the user decides about, and what the library has.
pub(crate) struct Review {
    index: usize,
    versions: Vec<Version>,
    /// The version to compare with.
    version: usize,
    new_file_size: Option<u64>,
    new: Side,
    library: Side,
    /// Zoom and position of both photos.
    shared_view: (f32, Vec2),
    /// Whether the strip must show the photo.
    scrolls: bool,
}

impl Review {
    pub fn new(catalog: &Catalog, photos: &PhotoList, index: usize) -> Self {
        let mut review = Self {
            index,
            versions: Vec::new(),
            version: 0,
            new_file_size: None,
            new: Side::new(),
            library: Side::new(),
            shared_view: (1.0, Vec2::ZERO),
            scrolls: true,
        };
        review.show(catalog, photos, index);
        review
    }

    /// Compare another photo.
    fn show(&mut self, catalog: &Catalog, photos: &PhotoList, index: usize) {
        let item = &photos.items[index];
        (self.index, self.scrolls) = (index, true);
        self.versions = versions(catalog, &item.candidate);
        self.new_file_size = file_size(&item.candidate.path);
        self.version = match &item.resolution {
            Some(DuplicateAction::Replace(photo)) => {
                let mut versions = self.versions.iter();
                versions.position(|version| version.image.path == *photo)
            }
            _ => None,
        }
        .unwrap_or(0);
        self.shared_view = (1.0, Vec2::ZERO);
        self.new.canvas.reset_view();
        self.library.canvas.reset_view();
    }

    /// Move one photo like the user moved the other one.
    fn synchronize(&mut self) {
        let sides = [&self.new, &self.library].map(|side| side.canvas.view());
        let changed = sides.into_iter().find(|view| *view != self.shared_view);
        if let Some(view) = changed {
            self.shared_view = view;
            self.new.canvas.set_view(view);
            self.library.canvas.set_view(view);
        }
    }

    fn chosen_version(&self) -> Option<&Version> {
        self.versions.get(self.version)
    }
}

pub(crate) fn file_size(path: &Path) -> Option<u64> {
    std::fs::metadata(path).ok().map(|data| data.len())
}

/// All photos that the library has of this one, with their virtual copies.
fn versions(catalog: &Catalog, candidate: &ImportCandidate) -> Vec<Version> {
    let mut versions = Vec::new();
    for found in &candidate.matches {
        let images = catalog.list_variants(&found.photo).unwrap_or_else(|e| {
            tracing::warn!(error = %e, "Failed to read a photo to compare");
            Vec::new()
        });
        let file_size = file_size(&found.photo);
        versions.extend(images.into_iter().map(|image| {
            Version {
                is_edited: catalog
                    .get_image(image.id)
                    .is_ok_and(|(_, graph)| !graph.is_unedited()),
                image,
                file_size,
                can_replace: found.can_replace,
            }
        }));
    }
    versions
}

/// What the user can compare about a photo, as text. Unknown values are empty.
/// The first tuple item is a stable fact key, not a display label. The derived
/// default intentionally retains the old blank labels for an absent side.
#[derive(Default)]
pub(crate) struct Facts([(&'static str, String); 6]);

impl Facts {
    pub fn new(image: Option<&ImageRef>, path: &Path, size: Option<u64>, edits: String) -> Self {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let folder = path.parent().unwrap_or(path).display().to_string();
        let pixels = image.map(|image| format!("{} × {}", image.width, image.height));
        let time = image.and_then(|image| image.captured_at);
        let time = time.map(|time| time.format("%Y-%m-%d %H:%M:%S").to_string());
        Self([
            ("name", name.into_owned()),
            ("pixels", pixels.unwrap_or_default()),
            ("file-size", size.map(size_text).unwrap_or_default()),
            ("taken", time.unwrap_or_default()),
            ("folder", folder),
            ("edits", edits),
        ])
    }

    /// Compatibility entry point for the not-yet-migrated Library review.
    pub fn ui(&self, ui: &mut egui::Ui, id: &str, other: &Self) {
        with_english_localizer(|localization| self.ui_localized(ui, id, other, localization));
    }

    /// Render the values. Those that differ from the `other` photo stand out.
    pub fn ui_localized(
        &self,
        ui: &mut egui::Ui,
        id: &str,
        other: &Self,
        localization: &Localizer,
    ) {
        let grid = egui::Grid::new(id)
            .num_columns(2)
            .min_row_height(facts_row(ui))
            .spacing([12.0, FACTS_SPACING]);
        grid.show(ui, |ui| {
            for ((field, value), (_, other)) in self.0.iter().zip(&other.0) {
                if field.is_empty() {
                    ui.weak("");
                } else {
                    let args = MessageArgs::new().with("field", *field);
                    ui.weak(localization.format(MessageId::ImportFactsLabel, &args));
                }
                let is_different = !value.is_empty() && !other.is_empty() && value != other;
                let text = if value.is_empty() { "–" } else { value };
                let text = egui::RichText::new(text);
                let text = if is_different {
                    text.strong()
                } else {
                    text.color(ui.visuals().weak_text_color())
                };
                ui.add(egui::Label::new(text).truncate());
                ui.end_row();
            }
        });
    }
}

/// Height of a line about a photo.
pub(crate) fn facts_row(ui: &egui::Ui) -> f32 {
    ui.text_style_height(&egui::TextStyle::Body)
}

/// What the user did to a photo in the library.
pub(crate) fn edits_text(image: &ImageRef, is_edited: bool) -> String {
    with_english_localizer(|localization| edits_text_localized(image, is_edited, localization))
}

/// Format the edit summary with the active catalog.
pub(crate) fn edits_text_localized(
    image: &ImageRef,
    is_edited: bool,
    localization: &Localizer,
) -> String {
    let state = if is_edited { "edited" } else { "not-edited" };
    let rating = "★".repeat(image.rating.into());
    let args = MessageArgs::new()
        .with("state", state)
        .with("rating", rating.as_str())
        .with("rating-kind", import_presence(image.rating.into()))
        .with("variant", u64::from(image.variant))
        .with("variant-kind", import_presence(image.variant as usize));
    localization.format(MessageId::ImportEditsText, &args)
}

/// What to show instead of a photo that is not loaded. This is the original
/// Library-facing shape, retained until that view is migrated.
pub(crate) struct Placeholder<'a> {
    pub title: &'a str,
    pub texture: Option<&'a egui::TextureHandle>,
    /// Why only the small picture is there, unless it is loading or failed.
    pub note: &'a str,
}

/// Localized Import placeholder with a stable, separate egui scope identity.
pub(crate) struct LocalizedPlaceholder<'a> {
    pub id: &'a str,
    pub title: String,
    pub texture: Option<&'a egui::TextureHandle>,
    pub note: String,
}

/// Compatibility entry point for the not-yet-migrated Library review.
pub(crate) fn ui_compared_side(
    ui: &mut egui::Ui,
    area: Rect,
    side: &mut Side,
    preview: &mut PreviewTexture,
    renderer: &Arc<Renderer>,
    placeholder: &Placeholder,
) {
    with_english_localizer(|localization| {
        let localized = LocalizedPlaceholder {
            id: placeholder.title,
            title: placeholder.title.to_string(),
            texture: placeholder.texture,
            note: placeholder.note.to_string(),
        };
        ui_compared_side_localized(ui, area, side, preview, renderer, &localized, localization);
    });
}

/// Render one of two photos to compare with the active catalog.
pub(crate) fn ui_compared_side_localized(
    ui: &mut egui::Ui,
    area: Rect,
    side: &mut Side,
    preview: &mut PreviewTexture,
    renderer: &Arc<Renderer>,
    placeholder: &LocalizedPlaceholder,
    localization: &Localizer,
) {
    let ctx = ui.ctx().clone();
    let color = theme::canvas_text_color(&ctx);
    let title = placeholder.title.as_str();
    let builder = egui::UiBuilder::new()
        .id_salt(placeholder.id)
        .max_rect(area);
    ui.scope_builder(builder, |ui| {
        if let Some((_, session)) = &side.session {
            let geometry = session.graph().geometry;
            let shown = Shown {
                geometry,
                mask: None,
                is_unedited: false,
            };
            let size = geometry.output_size(session.photo_size());
            let mut result = Ok(());
            side.canvas.ui(ui, size, |view| {
                let frame;
                (frame, result) = preview.update(&ctx, renderer, session, view, shown);
                frame
            });
            if let Err(e) = result {
                tracing::warn!(error = %e, "Failed to show a photo to compare");
            }
            side.canvas.ui_zoom(ui, area, size);
            return;
        }
        let painter = ui.painter_at(area);
        painter.rect_filled(area, 0.0, theme::canvas_color(&ctx));
        match placeholder.texture {
            Some(texture) => paint_texture(&painter, texture, area, Color32::WHITE),
            None => paint_no_preview(&painter, area, color),
        }
        let note = match &mut side.failed {
            Some((_, error)) => {
                error.reload(localization);
                error.text().to_string()
            }
            None if side.running.is_some() => localization.text(MessageId::ImportLoading),
            None => placeholder.note.clone(),
        };
        let position = area.center_bottom() - vec2(0.0, 8.0);
        paint_badge(
            &painter,
            position,
            Align2::CENTER_BOTTOM,
            &note,
            Color32::WHITE,
        );
    });
    let corner = area.left_top() + vec2(8.0, 8.0);
    let painter = ui.painter_at(area);
    paint_badge(&painter, corner, Align2::LEFT_TOP, title, Color32::WHITE);
}

impl LumenarkApp {
    /// Render the comparison instead of the grid of the import view.
    pub(crate) fn ui_import_review(&mut self, ui: &mut egui::Ui) {
        let Some(mut view) = self.import.view.take() else {
            return;
        };
        if let Some(mut review) = view.review.take()
            && self.ui_review(ui, &mut view, &mut review)
        {
            view.review = Some(review);
        } else {
            self.preview_before.invalidate();
            self.compare_preview.invalidate();
        }
        self.import.view = Some(view);
    }

    /// Returns whether the comparison stays open.
    fn ui_review(&mut self, ui: &mut egui::Ui, view: &mut ImportView, review: &mut Review) -> bool {
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let duplicates = view.photos.duplicates();
        let Some(position) = duplicates.iter().position(|index| *index == review.index) else {
            return false;
        };
        let before = review.index;
        let mut next = None;
        let mut stays = true;
        egui::Panel::top("review_top").show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let help = localization.text(MessageId::ImportBackToAllPhotosHint);
                stays = !ui
                    .button(localization.text(MessageId::ImportAllPhotos))
                    .on_hover_text(help)
                    .clicked();
                ui.separator();
                for (name, help, target) in [
                    (
                        "⏴",
                        MessageId::ImportPreviousPhotoHint,
                        position.checked_sub(1),
                    ),
                    ("⏵", MessageId::ImportNextPhotoHint, Some(position + 1)),
                ] {
                    let target = target.and_then(|position| duplicates.get(position));
                    let button = ui.add_enabled(target.is_some(), egui::Button::new(name));
                    if button.on_hover_text(localization.text(help)).clicked() {
                        next = target.copied();
                    }
                }
                let args = MessageArgs::new()
                    .with("done", position + 1)
                    .with("total", duplicates.len());
                ui.label(localization.format(MessageId::ImportProgress, &args));
                ui.separator();
                let item = &view.photos.items[review.index];
                let explanation = match item {
                    item if item.kind() == Some(MatchKind::SimilarLook) => {
                        MessageId::ImportReviewSimilarLook
                    }
                    item if !item.is_same_content() => MessageId::ImportReviewSameShot,
                    _ if view.camera.is_some() => MessageId::ImportReviewCameraSame,
                    _ => MessageId::ImportReviewIdentical,
                };
                ui.strong(localization.text(explanation));
            });
            ui.add_space(4.0);
        });
        egui::Panel::bottom("review_bottom").show(ui, |ui| {
            ui.add_space(6.0);
            ui_choices(ui, &mut view.photos, review, localization);
            ui.add_space(6.0);
            let badge = |index: usize| {
                let choice = view.photos.items[index].choice();
                StripCell::new(
                    choice.name(localization),
                    choice.color(),
                    choice != Choice::Skip,
                )
            };
            let scrolls = std::mem::take(&mut review.scrolls);
            let (id, current) = ("review_photos", review.index);
            let (clicked, shown) =
                ui_strip(ui, id, &view.photos, &duplicates, current, scrolls, badge);
            view.request_thumbnails(&shown);
            next = clicked.or(next);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().show(ui, |ui| self.ui_versions(ui, view, review));

        if !ui.ctx().egui_wants_keyboard_input() {
            next = review_shortcuts(ui.ctx(), &mut view.photos, review, &duplicates).or(next);
        }
        if let Some(index) = next.filter(|index| *index != before)
            && let Some(catalog) = &self.catalog
        {
            review.show(catalog, &view.photos, index);
        }
        stays
    }

    /// Render the new photo next to one of the library.
    fn ui_versions(&mut self, ui: &mut egui::Ui, view: &mut ImportView, review: &mut Review) {
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        self.load_versions(ui.ctx(), view, review, localization);
        let ids: Vec<_> = review.versions.iter().map(|v| v.image.id).collect();
        self.request_thumbnails(ui.ctx(), &ids);

        let item = &view.photos.items[review.index];
        let replaces = item.choice() == Choice::Replace;
        let new_edits = localization.text(if replaces {
            MessageId::ImportEditsFromLibrary
        } else {
            MessageId::ImportEditsAsImported
        });
        let new_image = review.new.session().map(ImageSession::image_ref);
        let new_facts = Facts::new(
            new_image,
            &item.candidate.path,
            review.new_file_size,
            new_edits,
        );
        let library_facts = review.chosen_version().map(|version| {
            let (image, edits) = (
                &version.image,
                edits_text_localized(&version.image, version.is_edited, localization),
            );
            Facts::new(Some(image), &image.path, version.file_size, edits)
        });
        let library_facts = library_facts.unwrap_or_default();

        let area = ui.available_rect_before_wrap();
        let middle = area.center().x;
        let left = Rect::from_min_max(area.min, pos2(middle - GAP, area.bottom()));
        let right = Rect::from_min_max(pos2(middle + GAP, area.top()), area.max);
        let facts_height = 6.0 * (facts_row(ui) + FACTS_SPACING) + GAP;
        let versions_height = if review.versions.len() > 1 {
            VERSION_CELL.y + 18.0 + GAP
        } else {
            0.0
        };
        let photo_height = (area.height() - facts_height - versions_height).max(80.0);
        let photo = |side: Rect| Rect::from_min_size(side.min, vec2(side.width(), photo_height));
        // The values of both photos are next to each other.
        let facts = |side: Rect| {
            let top = photo(side).bottom() + versions_height + GAP;
            egui::UiBuilder::new().max_rect(side.with_min_y(top))
        };

        self.ui_side(ui, photo(left), review, item, true, localization);
        self.ui_side(ui, photo(right), review, item, false, localization);
        review.synchronize();

        ui.scope_builder(facts(left), |ui| {
            new_facts.ui_localized(ui, "new_facts", &library_facts, localization);
        });
        ui.scope_builder(facts(right), |ui| {
            library_facts.ui_localized(ui, "library_facts", &new_facts, localization);
        });
        if review.versions.len() > 1 {
            let row = right.with_min_y(photo(right).bottom() + GAP);
            let row = row.with_max_y(row.top() + versions_height);
            ui.scope_builder(egui::UiBuilder::new().max_rect(row), |ui| {
                self.ui_version_choice(ui, &mut view.photos, review, localization);
            });
        }
    }

    fn load_versions(
        &mut self,
        ctx: &egui::Context,
        view: &ImportView,
        review: &mut Review,
        localization: &Localizer,
    ) {
        let catalog = self.catalog.as_ref();
        let start = |path| Background::start(ctx, self.loading_work(path));
        if let Some(version) = review.versions.get(review.version) {
            let source = (version.image.path.clone(), Some(version.image.id));
            review
                .library
                .load_localized(&source, catalog, start, localization);
        }
        // Photos on a camera can only be read completely by importing them.
        if view.camera.is_some() {
            return;
        }
        let item = &view.photos.items[review.index];
        let source = (item.candidate.path.clone(), None);
        review
            .new
            .load_localized(&source, None, start, localization);
        // Replacing a photo keeps its edits, so the user sees what they will look like.
        let edits = review.library.session().map(ImageSession::graph);
        let edits = edits.filter(|_| item.choice() == Choice::Replace);
        if review.new.show_edits(edits) {
            self.preview_before.invalidate();
        }
    }

    fn ui_side(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        review: &mut Review,
        item: &Item,
        is_new: bool,
        localization: &Localizer,
    ) {
        let version = review.versions.get(review.version).map(|v| v.image.id);
        // Permanent legacy scope salts, independent of the localized title.
        let (side, preview, legacy_id, side_key) = if is_new {
            (
                &mut review.new,
                &mut self.preview_before,
                "New file",
                "new-file",
            )
        } else {
            (
                &mut review.library,
                &mut self.compare_preview,
                "In the library",
                "in-library",
            )
        };
        let texture = if is_new {
            item.texture.as_ref()
        } else {
            version.and_then(|id| self.library.thumbnails.get(id))
        };
        let args = MessageArgs::new().with("side", side_key);
        let placeholder = LocalizedPlaceholder {
            id: legacy_id,
            title: localization.format(MessageId::ImportReviewTitle, &args),
            texture,
            note: localization.text(MessageId::ImportOnlySmallPreview),
        };
        ui_compared_side_localized(
            ui,
            area,
            side,
            preview,
            &self.renderer,
            &placeholder,
            localization,
        );
    }

    /// Let the user choose one of several photos of the library.
    fn ui_version_choice(
        &self,
        ui: &mut egui::Ui,
        photos: &mut PhotoList,
        review: &mut Review,
        localization: &Localizer,
    ) {
        let mut clicked = None;
        egui::ScrollArea::horizontal()
            .id_salt("review_versions")
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    for (position, version) in review.versions.iter().enumerate() {
                        let image = &version.image;
                        let size = VERSION_CELL + vec2(0.0, 18.0);
                        let (rect, response) = ui.allocate_exact_size(size, Sense::click());
                        let is_shown = position == review.version;
                        let name = match image.variant {
                            0 => image.filename.clone(),
                            number => {
                                let args = MessageArgs::new().with("number", u64::from(number));
                                localization.format(MessageId::ImportCopyNumber, &args)
                            }
                        };
                        response.widget_info(|| {
                            let kind = egui::Role::RadioButton;
                            egui::WidgetInfo::selected(kind, true, is_shown, &name)
                        });
                        let photo = Rect::from_min_size(rect.min, VERSION_CELL);
                        let texture = self.library.thumbnails.get(image.id);
                        paint_cell(ui, photo, texture, is_shown, true);
                        let line = Rect::from_min_max(photo.left_bottom(), rect.max);
                        let mut line = ui.new_child(egui::UiBuilder::new().max_rect(line));
                        line.add(egui::Label::new(egui::RichText::new(name).small()).truncate());
                        let hint = format!(
                            "{}\n{}",
                            image.path.display(),
                            edits_text_localized(image, version.is_edited, localization)
                        );
                        if response.on_hover_text(hint).clicked() {
                            clicked = Some(position);
                        }
                    }
                });
            });
        let Some(position) = clicked else {
            return;
        };
        review.version = position;
        let version = &review.versions[position];
        if photos.items[review.index].choice() == Choice::Replace && version.can_replace {
            photos.choose(review.index, Choice::Replace, Some(&version.image.path));
        }
    }
}

/// Render a large button with a name and a description.
pub(crate) fn ui_choice<S: AsRef<str>>(
    ui: &mut egui::Ui,
    width: f32,
    [name, description]: [S; 2],
    is_chosen: bool,
    is_enabled: bool,
) -> egui::Response {
    let mut text = egui::text::LayoutJob {
        halign: egui::Align::Center,
        ..Default::default()
    };
    let visuals = ui.visuals();
    let on_highlight = visuals.selection.stroke.color;
    let colors = [visuals.strong_text_color(), visuals.text_color()];
    let [color, small_color] = if is_chosen { [on_highlight; 2] } else { colors };
    let title = egui::TextFormat::simple(egui::FontId::proportional(15.0), color);
    text.append(name.as_ref(), 0.0, title);
    let small = egui::TextFormat::simple(egui::FontId::proportional(11.5), small_color);
    text.append(&format!("\n{}", description.as_ref()), 0.0, small);
    let button = egui::Button::new(text)
        .selected(is_chosen)
        .min_size(vec2(width, 44.0));
    ui.add_enabled_ui(is_enabled, |ui| ui.add_sized([width, 44.0], button))
        .inner
}

/// Render the three choices and a button to use one for all similar photos.
fn ui_choices(
    ui: &mut egui::Ui,
    photos: &mut PhotoList,
    review: &Review,
    localization: &Localizer,
) {
    let chosen = photos.items[review.index].choice();
    let version = review.chosen_version();
    let can_replace = version.is_some_and(|version| version.can_replace);
    let width = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
    ui.horizontal(|ui| {
        for (number, choice) in (1_usize..).zip(Choice::ALL) {
            let is_enabled = choice != Choice::Replace || can_replace;
            let texts = [choice.name(localization), choice.description(localization)];
            let hint_args = MessageArgs::new()
                .with("choice", choice.key())
                .with("number", number);
            let response = ui_choice(ui, width, texts, choice == chosen, is_enabled)
                .on_hover_text(localization.format(MessageId::ImportChoiceShortcutHint, &hint_args))
                .on_disabled_hover_text(localization.text(MessageId::ImportChoiceDisabledHint));
            if response.clicked() {
                let photo = version.map(|version| version.image.path.as_path());
                photos.choose(review.index, choice, photo);
            }
        }
    });
    let chosen = photos.items[review.index].choice();
    let similar = photos.similar(review.index);
    ui.horizontal(|ui| {
        let kind = if photos.items[review.index].is_same_content() {
            "identical"
        } else {
            "matching"
        };
        let is_done = (similar.iter()).all(|index| photos.items[*index].choice() == chosen);
        let args = MessageArgs::new()
            .with("choice", chosen.key())
            .with("kind", kind)
            .with("count", similar.len());
        let text = localization.format(MessageId::ImportUseChoiceForAll, &args);
        if similar.len() > 1 && ui.add_enabled(!is_done, egui::Button::new(text)).clicked() {
            photos.choose_for_similar(review.index, chosen);
        }
        ui.weak(counts_text(photos, localization));
    });
}

/// How many duplicates have which choice.
fn counts_text(photos: &PhotoList, localization: &Localizer) -> String {
    let duplicates = photos.duplicates();
    let counts = Choice::ALL.map(|choice| {
        let has_choice = |index: &&usize| photos.items[**index].choice() == choice;
        duplicates.iter().filter(has_choice).count()
    });
    let args = MessageArgs::new()
        .with("skip", counts[0])
        .with("replace", counts[1])
        .with("keep-both", counts[2])
        .with("skip-kind", import_presence(counts[0]))
        .with("replace-kind", import_presence(counts[1]))
        .with("keep-both-kind", import_presence(counts[2]));
    localization.format(MessageId::ImportDuplicateCounts, &args)
}

/// What the strip says about a photo.
pub(crate) struct StripCell {
    text: String,
    color: Color32,
    is_bright: bool,
}

impl StripCell {
    pub fn new(text: String, color: Color32, is_bright: bool) -> Self {
        Self {
            text,
            color,
            is_bright,
        }
    }
}

/// Render photos in a row. Returns the one that was clicked, and those that are visible. `scrolls`
/// moves the current one into view.
pub(crate) fn ui_strip(
    ui: &mut egui::Ui,
    id: &str,
    photos: &PhotoList,
    indexes: &[usize],
    current: usize,
    scrolls: bool,
    badge: impl Fn(usize) -> StripCell,
) -> (Option<usize>, Vec<usize>) {
    let step = STRIP_CELL.x + GAP;
    let (mut clicked, mut shown) = (None, vec![current]);
    egui::ScrollArea::horizontal()
        .id_salt(id)
        .auto_shrink([false, true])
        .show_viewport(ui, |ui, viewport| {
            ui.set_width(indexes.len() as f32 * step);
            ui.set_height(STRIP_CELL.y);
            let origin = ui.max_rect().min;
            let first = (viewport.left() / step).max(0.0) as usize;
            let last = ((viewport.right() / step).ceil() as usize).min(indexes.len());
            let cell = |position: usize| {
                let start = origin + vec2(position as f32 * step, 0.0);
                Rect::from_min_size(start, STRIP_CELL)
            };
            if scrolls && let Some(position) = indexes.iter().position(|index| *index == current) {
                ui.scroll_to_rect(cell(position), Some(egui::Align::Center));
            }
            for (position, &index) in indexes.iter().enumerate().take(last).skip(first) {
                shown.push(index);
                let item = &photos.items[index];
                let rect = cell(position);
                let response = ui.interact(rect, ui.scope_id().with(index), Sense::click());
                let name = item.candidate.name();
                let badge = badge(index);
                response.widget_info(|| {
                    let kind = egui::Role::RadioButton;
                    egui::WidgetInfo::selected(kind, true, index == current, &name)
                });
                let texture = item.texture.as_ref();
                paint_cell(ui, rect, texture, index == current, badge.is_bright);
                let corner = rect.left_bottom() + vec2(4.0, -4.0);
                let (align, color) = (Align2::LEFT_BOTTOM, badge.color);
                paint_badge(&ui.painter_at(rect), corner, align, &badge.text, color);
                if response.on_hover_text(name).clicked() {
                    clicked = Some(index);
                }
            }
        });
    (clicked, shown)
}

/// Paint a small photo with a border.
pub(crate) fn paint_cell(
    ui: &egui::Ui,
    rect: Rect,
    texture: Option<&egui::TextureHandle>,
    is_current: bool,
    is_bright: bool,
) {
    let painter = ui.painter_at(rect.expand(1.0));
    let visuals = ui.visuals();
    painter.rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
    if let Some(texture) = texture {
        let tint = if is_bright {
            Color32::WHITE
        } else {
            Color32::from_gray(130)
        };
        paint_texture(&painter, texture, rect.shrink(3.0), tint);
    }
    if is_current {
        let stroke = egui::Stroke::new(2.0, visuals.selection.bg_fill);
        painter.rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Inside);
    }
}

/// Returns the photo to go to.
fn review_shortcuts(
    ctx: &egui::Context,
    photos: &mut PhotoList,
    review: &Review,
    duplicates: &[usize],
) -> Option<usize> {
    use egui::Key;

    let pressed = |key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
    for (key, choice) in [Key::Num1, Key::Num2, Key::Num3]
        .into_iter()
        .zip(Choice::ALL)
    {
        if pressed(key) {
            let version = review.chosen_version();
            let photo = version.map(|version| version.image.path.as_path());
            photos.choose(review.index, choice, photo);
        }
    }
    let position = duplicates.iter().position(|index| *index == review.index)?;
    let target = if pressed(Key::ArrowLeft) {
        position.checked_sub(1)?
    } else if pressed(Key::ArrowRight) {
        position + 1
    } else {
        return None;
    };
    duplicates.get(target).copied()
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageFormat;
    use lumenark_services::{LibraryMatch, MatchKind};

    use super::*;
    use MatchKind::{SameContent, SameShot, SimilarLook};

    /// Photos at the source, each with the photos of the library that may be the same.
    fn list(photos: &[(&str, &[&str], MatchKind)]) -> PhotoList {
        let candidates = photos.iter().map(|&(name, matches, kind)| {
            let matches = matches.iter().map(|photo| LibraryMatch {
                photo: photo.into(),
                kind,
                can_replace: true,
            });
            ImportCandidate {
                path: name.into(),
                companion: None,
                format: ImageFormat::Jpeg,
                is_imported: Some(kind == SameContent),
                matches: matches.collect(),
            }
        });
        PhotoList::new(candidates.collect(), true)
    }

    fn choices(list: &PhotoList) -> Vec<Choice> {
        list.items.iter().map(Item::choice).collect()
    }

    #[test]
    fn test_choices_for_duplicates() {
        use Choice::{KeepBoth, Replace, Skip};

        let mut list = list(&[
            ("same", &["x"], SameContent),
            ("similar", &["x", "y"], SameShot),
            ("new", &[], SameShot),
        ]);
        assert_eq!(list.duplicates(), [0, 1]);
        // Nobody loses a photo without a choice.
        assert_eq!(choices(&list)[..2], [Skip, KeepBoth]);
        assert_eq!(list.items[1].resolution, None);

        // A hidden photo is shown again if the user wants to import it.
        assert_eq!(list.selected().count(), 2);
        list.choose(0, KeepBoth, None);
        assert_eq!(list.selected().count(), 3);
        assert_eq!(
            list.items[0].duplicate_badge(&Localizer::bootstrap()).0,
            "Keep both"
        );
        list.choose(0, Skip, None);
        assert_eq!(list.selected().count(), 2);
        assert_eq!(
            list.items[0].duplicate_badge(&Localizer::bootstrap()).0,
            "In library"
        );

        // Only one file can replace a photo.
        list.choose(0, Replace, None);
        list.choose(1, Replace, Some(Path::new("y")));
        assert_eq!(choices(&list)[..2], [Replace, Replace]);
        list.choose(1, Replace, Some(Path::new("x")));
        assert_eq!(choices(&list)[..2], [Skip, Replace]);

        list.items[0].candidate.matches[0].can_replace = false;
        list.choose(0, Replace, None);
        assert_eq!(choices(&list)[..2], [Skip, Replace]);
    }

    #[test]
    fn test_choice_for_all_similar_photos() {
        use Choice::{KeepBoth, Replace, Skip};

        let mut list = list(&[
            ("a", &["x"], SameContent),
            ("b", &["x"], SameContent),
            ("c", &["x", "z"], SameContent),
            ("d", &["w"], SameShot),
        ]);
        list.choose_for_similar(0, Replace);
        assert_eq!(choices(&list), [Replace, Skip, Replace, KeepBoth]);
        let photo = DuplicateAction::Replace("z".into());
        assert_eq!(list.items[2].resolution, Some(photo));
        assert_eq!(
            counts_text(&list, &Localizer::bootstrap()),
            "Skip: 1 · Replace: 2 · Keep both: 1"
        );
        list.choose_for_similar(0, KeepBoth);
        list.choose_for_similar(3, Skip);
        assert_eq!(choices(&list), [KeepBoth, KeepBoth, KeepBoth, Skip]);
    }

    /// The user decides about each photo that only looks similar.
    #[test]
    fn test_similar_looks_have_no_common_choice() {
        let mut list = list(&[("a", &["x"], SimilarLook), ("b", &["y"], SimilarLook)]);
        assert_eq!(choices(&list), [Choice::KeepBoth; 2]);
        assert_eq!(
            list.items[0].duplicate_badge(&Localizer::bootstrap()).0,
            "Similar in library"
        );
        assert_eq!(list.similar(0), [0]);
        list.choose_for_similar(0, Choice::Skip);
        assert_eq!(choices(&list), [Choice::Skip, Choice::KeepBoth]);
    }

    #[test]
    fn review_messages_preserve_selects_plurals_and_optional_sections() {
        let localization = Localizer::bootstrap();
        let hint = MessageArgs::new()
            .with("choice", "replace")
            .with("number", 2_usize);
        assert_eq!(
            localization.format(MessageId::ImportChoiceShortcutHint, &hint),
            "The previous file is not deleted. Virtual copies use the new file as well. Key 2"
        );
        let bulk = MessageArgs::new()
            .with("choice", "replace")
            .with("kind", "identical")
            .with("count", 2_usize);
        assert_eq!(
            localization.format(MessageId::ImportUseChoiceForAll, &bulk),
            "Use “Replace” for all 2 identical photos"
        );

        let plain_edits = MessageArgs::new()
            .with("state", "not-edited")
            .with("rating", "")
            .with("rating-kind", "zero")
            .with("variant", 0_u64)
            .with("variant-kind", "zero");
        assert_eq!(
            localization.format(MessageId::ImportEditsText, &plain_edits),
            "Not edited"
        );
        let detailed_edits = MessageArgs::new()
            .with("state", "edited")
            .with("rating", "★★")
            .with("rating-kind", "nonzero")
            .with("variant", 2_u64)
            .with("variant-kind", "nonzero");
        assert_eq!(
            localization.format(MessageId::ImportEditsText, &detailed_edits),
            "Edited, ★★, virtual copy 2"
        );

        let duplicate_counts = |skip: usize, replace: usize, keep_both: usize| {
            let args = MessageArgs::new()
                .with("skip", skip)
                .with("replace", replace)
                .with("keep-both", keep_both)
                .with("skip-kind", import_presence(skip))
                .with("replace-kind", import_presence(replace))
                .with("keep-both-kind", import_presence(keep_both));
            localization.format(MessageId::ImportDuplicateCounts, &args)
        };
        assert_eq!(duplicate_counts(0, 0, 0), "");
        assert_eq!(duplicate_counts(0, 2, 0), "Replace: 2");
        assert_eq!(duplicate_counts(1, 0, 2), "Skip: 1 · Keep both: 2");

        let new_counts = MessageArgs::new()
            .with("skip", 0_usize)
            .with("keep-both", 2_usize)
            .with("undecided", 1_usize)
            .with("skip-kind", "zero")
            .with("keep-both-kind", "nonzero")
            .with("undecided-kind", "nonzero");
        assert_eq!(
            localization.format(MessageId::ImportNewCounts, &new_counts),
            "Keep both: 2 · Undecided: 1"
        );

        for skip in [0, 2] {
            for replace in [0, 3] {
                for keep_both in [0, 4] {
                    let expected = [
                        (skip, "Skip"),
                        (replace, "Replace"),
                        (keep_both, "Keep both"),
                    ]
                    .into_iter()
                    .filter(|(count, _)| *count > 0)
                    .map(|(count, name)| format!("{name}: {count}"))
                    .collect::<Vec<_>>()
                    .join(" · ");
                    assert_eq!(duplicate_counts(skip, replace, keep_both), expected);
                }
            }
        }

        let new_count_text = |skip: usize, keep_both: usize, undecided: usize| {
            let args = MessageArgs::new()
                .with("skip", skip)
                .with("keep-both", keep_both)
                .with("undecided", undecided)
                .with("skip-kind", import_presence(skip))
                .with("keep-both-kind", import_presence(keep_both))
                .with("undecided-kind", import_presence(undecided));
            localization.format(MessageId::ImportNewCounts, &args)
        };
        for skip in [0, 2] {
            for keep_both in [0, 3] {
                for undecided in [0, 4] {
                    let expected = [
                        (skip, "Skip"),
                        (keep_both, "Keep both"),
                        (undecided, "Undecided"),
                    ]
                    .into_iter()
                    .filter(|(count, _)| *count > 0)
                    .map(|(count, name)| format!("{name}: {count}"))
                    .collect::<Vec<_>>()
                    .join(" · ");
                    assert_eq!(new_count_text(skip, keep_both, undecided), expected);
                }
            }
        }
    }
}
