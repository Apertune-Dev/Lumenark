//! The Library module: its state, and what it does with photos.
//!
//! Photos are shown in the [`grid`], or large in the [`loupe`]. [`painting`] draws what is on them,
//! [`keyboard`] handles shortcuts, and [`removing`] removes photos and moves files to the trash.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use eframe::egui::{self, Rect};
use lumenark_catalog::Catalog;
use lumenark_core::{CameraProfile, FolderId, ImageId, PhotoFilter, PhotoOrder, Place, SortKey};
use lumenark_services::{Library, ServiceError, TrashFailure, TrashProblem};

use crate::app::{LumenarkApp, Module};
use crate::develop::focus_mode::show_panel;
use crate::import::file_drop::{self, DropPlaces};
use crate::library::capture_time_dialog::TimeDialog;
use crate::library::comments::CommentEditor;
use crate::library::description_editor::DescriptionEditor;
use crate::library::details::KeywordEditor;
use crate::library::feedback::GalleryFeedback;
use crate::library::merge_window::MergeKind;
use crate::library::pairs::PairQuestion;
use crate::library::project_settings::{PhotosElsewhere, ProjectSettingsDialog};
use crate::library::shared_projects::SharedProjects;
use crate::library::shot_details::ShotReader;
use crate::library::sidebar::{Node, NodeTree, paint_target};
use crate::library::undo::ImportToUndo;
use crate::library::view::removing::retain_pending_removals;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::settings::custom_fields::CustomFieldEditor;
use crate::settings::custom_templates::CustomTemplateEditor;
use crate::tasks::{TaskError, TaskResult};
use crate::thumbnail_textures::ThumbnailTextures;

mod grid;
mod keyboard;
mod loupe;
mod painting;
mod removing;
#[cfg(test)]
mod tests;

pub(crate) use painting::{
    FOOTER, GridLayout, REJECT_COLOR, label_color, paint_badge, paint_missing_codec,
    paint_missing_codec_export, paint_missing_codec_localized, paint_no_preview_text,
    paint_pair_badge, paint_texture, paint_video,
};

/// Width of a photo in the grid at first.
const CELL_WIDTH: f32 = 180.0;

/// The library is read on another thread.
struct Reading {
    /// The state of the catalog at the start, see [`Catalog::own_version`].
    version: u64,
    /// Whether the window has read something newer.
    is_replaced: bool,
}

/// The photos as they were sorted last.
struct Arranged {
    place: Place,
    filter: PhotoFilter,
    ids: Vec<ImageId>,
}

/// State of the Library module.
pub(crate) struct LibraryView {
    pub library: Library,
    /// Whether the catalog has changed since `library` was read.
    pub is_outdated: bool,
    /// Set while the library is read on another thread.
    reading: Option<Reading>,
    pub place: Place,
    pub filter: PhotoFilter,
    /// What the user typed as first and last day.
    pub dates: [String; 2],
    /// The same as in the settings. Change it with [`Self::show_in_order`].
    order: PhotoOrder,
    arranged: Option<Arranged>,
    /// Photos in the grid.
    pub visible: Vec<ImageId>,
    /// The same without videos, for everything that shows one photo after another.
    pub photos: Vec<ImageId>,
    pub counts: Counts,
    /// All camera models in the library, for the filter.
    pub(crate) cameras: Vec<String>,
    /// All lenses in the library, for the filter.
    pub(crate) lenses: Vec<String>,
    pub folders: Rc<NodeTree>,
    pub keywords: Rc<NodeTree>,
    pub selection: PhotoSelection,
    /// Whether repairs were copied in Develop.
    pub(crate) can_paste_repairs: bool,
    pub(crate) can_paste_edits: bool,
    /// Names of the presets for edits.
    pub(crate) develop_presets: Vec<String>,
    /// Imported camera profiles, and the cameras that they are for.
    pub(crate) camera_profiles: Vec<(CameraProfile, Option<String>)>,
    /// Photos whose edits the user is asked about.
    pub(crate) photos_to_reset: Vec<ImageId>,
    /// Names of the layer templates.
    pub(crate) layer_templates: Vec<String>,
    /// Width of a photo in the grid.
    pub cell_width: f32,
    /// Photos next to each other, for moving with the arrow keys.
    columns: usize,
    /// Scroll to the last clicked photo.
    scroll_to_current: bool,
    pub thumbnails: ThumbnailTextures,
    /// Folders and keywords whose content is hidden.
    pub closed_nodes: HashSet<Node>,
    /// The folder or keyword being renamed, and its new name.
    pub renamed_node: Option<(Node, String)>,
    /// The folder or keyword that the user is asked about.
    pub node_to_delete: Option<Node>,
    /// The photos that the user is asked about.
    photos_to_remove: Vec<ImageId>,
    /// The import that the user is asked to undo.
    pub(crate) import_to_undo: Option<ImportToUndo>,
    /// Photos whose files the user is asked to move to the OS trash.
    photos_to_trash: Vec<ImageId>,
    /// Detailed failures from the last confirmed trash action.
    pub(crate) trash_failures: Vec<TrashFailure>,
    /// A library refresh failure after files were moved.
    trash_refresh_error: Option<TrashProblem>,
    /// Removed IDs to keep hidden while a failed reload is retried.
    removed_pending_reload: HashSet<ImageId>,
    /// Photos to read sidecars for if the user agrees.
    pub(crate) photos_to_reimport: Vec<ImageId>,
    pub(crate) pair_question: Option<PairQuestion>,
    pub(crate) time_dialog: Option<TimeDialog>,
    /// Photos without a file, as far as it is known.
    pub(crate) missing: HashSet<ImageId>,
    pub(crate) shows_only_missing: bool,
    /// Number of missing photos in the current place that match the filter.
    pub(crate) missing_count: usize,
    /// Shows only photos that are stored outside of the folder on disk of their project.
    pub(crate) elsewhere: Option<PhotosElsewhere>,
    pub(crate) feedback: GalleryFeedback,
    pub(crate) shared: SharedProjects,
    pub(crate) descriptions: DescriptionEditor,
    pub(crate) custom_field_editor: CustomFieldEditor,
    pub(crate) custom_template_editor: CustomTemplateEditor,
    /// The comment thread of one selected photo.
    pub(crate) comments: CommentEditor,
    /// The smart folder whose rule is shown in the filter bar.
    pub edited_rule: Option<FolderId>,
    /// The project whose settings dialog is open.
    pub project_settings_dialog: Option<ProjectSettingsDialog>,
    pub keyword_editor: KeywordEditor,
    pub(crate) shot_reader: ShotReader,
    /// Where files of other programs can be dropped, as it was shown last.
    pub(crate) drop_places: DropPlaces,
}

/// Numbers of photos, which are slow to calculate for every frame.
#[derive(Default)]
pub(crate) struct Counts {
    pub all: usize,
    pub unsorted: usize,
    pub nodes: HashMap<Node, usize>,
}

/// How the Library shows photos.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LibraryMode {
    Grid,
    Loupe,
    Compare,
}

/// Photos that are dragged from the grid.
pub(crate) struct DraggedPhotos(pub Vec<ImageId>);

/// Selected photos in the grid.
#[derive(Default)]
pub(crate) struct PhotoSelection {
    pub ids: HashSet<ImageId>,
    /// The photo that was clicked last.
    pub current: Option<ImageId>,
}

impl PhotoSelection {
    fn click(&mut self, visible: &[ImageId], id: ImageId, modifiers: egui::Modifiers) {
        let position = |id| visible.iter().position(|other| *other == id);
        if modifiers.shift
            && let (Some(from), Some(to)) = (self.current.and_then(position), position(id))
        {
            // The first photo stays, to change the range with another click.
            self.ids = visible[from.min(to)..=from.max(to)]
                .iter()
                .copied()
                .collect();
            return;
        }
        if modifiers.command {
            if !self.ids.remove(&id) {
                self.ids.insert(id);
            }
        } else {
            self.ids = HashSet::from([id]);
        }
        self.current = Some(id);
    }

    fn retain(&mut self, visible: &[ImageId]) {
        let visible: HashSet<_> = visible.iter().collect();
        self.ids.retain(|id| visible.contains(id));
        self.current = self.current.filter(|id| visible.contains(id));
    }
}

/// Only a successful reload clears the dirty flag and pending-removal filter.
fn finish_reload(
    is_outdated: &mut bool,
    removed_pending_reload: &mut HashSet<ImageId>,
    result: Result<(), ServiceError>,
) -> Result<(), ServiceError> {
    *is_outdated = result.is_err();
    if result.is_ok() {
        removed_pending_reload.clear();
    }
    result
}

/// Something to do with the selected photos, chosen in a menu.
pub(crate) enum PhotoAction {
    Open,
    AddTo(Node),
    RemoveFrom(Node),
    AddToNewFolder,
    /// Add a keyword that may not exist yet.
    AddKeyword(String),
    AskToRemove,
    /// Move the original files and their companions to the OS trash.
    AskToTrash,
    /// Correct when the photos were taken.
    AskForTime,
    /// Write the edits and metadata to sidecars.
    SaveSidecars,
    /// Replace the metadata with that of the sidecar.
    AskToReimport,
    /// Make JPEG photos a part of their RAW photos.
    CombinePairs,
    SeparatePairs,
    /// Choose the new file of a missing photo.
    FindFile,
    /// Look for all missing files in a folder.
    SearchFolder,
    /// Make one photo from several.
    Merge(MergeKind),
    /// Export the selected photos to a folder.
    Export,
    /// Copy the adjustments of the current photo.
    CopyEdits,
    PasteEdits,
    /// Use the repairs that were copied in Develop.
    PasteRepairs,
    ApplyPreset(String),
    UseProfile(CameraProfile),
    AskToReset,
    /// Add the layers of a template.
    ApplyTemplate(String),
    /// Auto-tag the selected photos using the assigned AI provider.
    AutoTag,
}

impl PhotoAction {
    /// Whether it is not about how a photo looks.
    fn works_with_videos(&self) -> bool {
        !matches!(
            self,
            Self::Export
                | Self::Merge(_)
                | Self::CopyEdits
                | Self::PasteEdits
                | Self::PasteRepairs
                | Self::ApplyPreset(_)
                | Self::UseProfile(_)
                | Self::AskToReset
                | Self::ApplyTemplate(_)
                | Self::AutoTag
        )
    }
}

impl LibraryView {
    pub fn new(thumbnails: ThumbnailTextures) -> Self {
        Self {
            library: Library::default(),
            is_outdated: true,
            reading: None,
            place: Place::default(),
            filter: PhotoFilter::default(),
            dates: Default::default(),
            order: PhotoOrder::default(),
            arranged: None,
            visible: Vec::new(),
            photos: Vec::new(),
            counts: Counts::default(),
            cameras: Vec::new(),
            lenses: Vec::new(),
            folders: Rc::default(),
            keywords: Rc::default(),
            selection: PhotoSelection::default(),
            can_paste_repairs: false,
            can_paste_edits: false,
            develop_presets: Vec::new(),
            camera_profiles: Vec::new(),
            photos_to_reset: Vec::new(),
            layer_templates: Vec::new(),
            cell_width: CELL_WIDTH,
            columns: 1,
            scroll_to_current: false,
            thumbnails,
            closed_nodes: HashSet::new(),
            renamed_node: None,
            node_to_delete: None,
            photos_to_remove: Vec::new(),
            import_to_undo: None,
            photos_to_trash: Vec::new(),
            trash_failures: Vec::new(),
            trash_refresh_error: None,
            removed_pending_reload: HashSet::new(),
            photos_to_reimport: Vec::new(),
            pair_question: None,
            time_dialog: None,
            missing: HashSet::new(),
            shows_only_missing: false,
            missing_count: 0,
            elsewhere: None,
            feedback: GalleryFeedback::default(),
            shared: SharedProjects::default(),
            descriptions: DescriptionEditor::default(),
            custom_field_editor: CustomFieldEditor::default(),
            custom_template_editor: CustomTemplateEditor::default(),
            comments: CommentEditor::default(),
            edited_rule: None,
            project_settings_dialog: None,
            keyword_editor: KeywordEditor::default(),
            shot_reader: ShotReader::default(),
            drop_places: DropPlaces::default(),
        }
    }

    /// Show thumbnails in their first size, and all folders and keywords.
    pub fn reset_layout(&mut self) {
        self.cell_width = CELL_WIDTH;
        self.closed_nodes.clear();
    }

    /// Read everything again. A failed read stays outdated so a later frame can
    /// retry instead of treating the stale model as current.
    fn reload(&mut self, catalog: &Catalog) -> Result<(), ServiceError> {
        if let Some(reading) = &mut self.reading {
            reading.is_replaced = true;
        }
        let result = self.library.reload(catalog).map(|()| self.refresh());
        finish_reload(
            &mut self.is_outdated,
            &mut self.removed_pending_reload,
            result,
        )
    }

    /// Update what depends on the library, the place, or the filter.
    pub fn refresh(&mut self) {
        if !self.library.has_place(self.place) {
            self.place = Place::AllPhotos;
        }
        let folders = self.library.folder_counts().into_iter();
        let folders = folders.map(|(id, count)| (Node::Folder(id), count));
        let keywords = self.library.keyword_counts().into_iter();
        let keywords = keywords.map(|(id, count)| (Node::Keyword(id), count));
        self.counts = Counts {
            all: self.library.count(Place::AllPhotos),
            unsorted: self.library.count(Place::Unsorted),
            nodes: folders.chain(keywords).collect(),
        };
        self.cameras = self.library.cameras();
        self.lenses = self.library.lenses();
        self.folders = Rc::new(NodeTree::of_folders(&self.library));
        self.keywords = Rc::new(NodeTree::of_keywords(&self.library));
        self.keyword_editor.invalidate();
        self.descriptions.invalidate();
        self.custom_field_editor.invalidate();
        self.comments.invalidate();
        let edited = self.edited_rule.map(Place::Folder);
        if edited.is_some_and(|place| self.library.rule_of(place).is_none()) {
            self.edited_rule = None;
        }
        self.visible = self.arrange();
        retain_pending_removals(&mut self.visible, &self.removed_pending_reload);
        let missing = self.visible.iter().filter(|id| self.is_missing(**id));
        self.missing_count = missing.count();
        self.shows_only_missing &= !self.missing.is_empty();
        if self.shows_only_missing {
            self.visible.retain(|id| self.missing.contains(id));
        }
        self.retain_elsewhere();
        // Folders can be deleted, and photos can be added.
        self.shared.check();
        self.feedback.retain_filtered(&mut self.visible);
        self.selection.retain(&self.visible);
        self.photos = self.without_videos(self.visible.clone());
    }

    /// The photos of the place that match the filter, in the chosen order.
    ///
    /// A new rating or label does not move a photo, because users rate one photo after another, and
    /// the next one would be somewhere else each time.
    fn arrange(&mut self) -> Vec<ImageId> {
        let mut ids = (self.library).photos_in_order(self.place, &self.filter, self.order);
        let last = self.arranged.as_ref().filter(|last| {
            matches!(self.order.key, SortKey::Rating | SortKey::ColorLabel)
                && last.place == self.place
                && last.filter == self.filter
        });
        if let Some(last) = last {
            let positions = last.ids.iter().enumerate();
            let positions: HashMap<_, _> = positions.map(|(i, id)| (*id, i)).collect();
            if ids.iter().all(|id| positions.contains_key(id)) {
                ids.sort_by_key(|id| positions[id]);
                // The last ones stay known, for those that undo brings back.
                return ids;
            }
        }
        self.arranged = Some(Arranged {
            place: self.place,
            filter: self.filter.clone(),
            ids: ids.clone(),
        });
        ids
    }

    /// Sort the photos, also if this is their order already. The selected ones stay selected and can
    /// be seen.
    pub fn show_in_order(&mut self, order: PhotoOrder) {
        self.order = order;
        self.arranged = None;
        self.refresh();
        self.scroll_to_current = self.selection.current.is_some();
    }

    pub fn is_video(&self, id: ImageId) -> bool {
        (self.library.image(id)).is_some_and(|image| image.format.is_video())
    }

    /// Only the photos, for what does not work with videos.
    pub fn without_videos(&self, mut ids: Vec<ImageId>) -> Vec<ImageId> {
        ids.retain(|id| !self.is_video(*id));
        ids
    }

    /// The photo at some distance to `current`, or the first or last one. Leaves out videos.
    fn neighbor(&self, current: Option<ImageId>, distance: isize) -> Option<ImageId> {
        let position = |id| self.photos.iter().position(|other| *other == id);
        let position = current.and_then(position).unwrap_or(0);
        let last = self.photos.len().checked_sub(1)?;
        let next = position.saturating_add_signed(distance).min(last);
        self.photos.get(next).copied()
    }

    /// Selected photos in the order of the grid.
    pub fn selected(&self) -> Vec<ImageId> {
        let is_selected = |id: &&ImageId| self.selection.ids.contains(id);
        self.visible.iter().filter(is_selected).copied().collect()
    }

    /// Select only this photo and scroll to it.
    pub fn select_photo(&mut self, id: ImageId) {
        self.selection
            .click(&self.visible, id, egui::Modifiers::NONE);
        self.scroll_to_current = true;
    }

    /// Move the selection by a number of photos.
    fn move_selection(&mut self, distance: isize) {
        let current = self.selection.current;
        let position = self.visible.iter().position(|id| Some(*id) == current);
        let position = position.map_or(0, |position| {
            let last = self.visible.len().saturating_sub(1);
            position.saturating_add_signed(distance).min(last)
        });
        if let Some(&id) = self.visible.get(position) {
            self.select_photo(id);
        }
    }
}

impl LumenarkApp {
    /// Read the library if it is outdated.
    pub(crate) fn reload_library(&mut self) {
        if self.library.is_outdated
            && let Some(catalog) = &self.catalog
            && let Err(e) = self.library.reload(catalog)
        {
            self.show_service_error(MessageId::ErrorLibraryRead, &e);
        }
    }

    /// Show what others have added to the library, without waiting for a large catalog.
    pub(crate) fn read_library(&mut self, ctx: &egui::Context) {
        if self.module != Module::Library {
            // It is read when it is shown.
            self.library.is_outdated = true;
        }
        let Some(catalog) = &self.catalog else { return };
        if self.library.is_outdated || self.library.reading.is_some() {
            return;
        }
        self.library.reading = Some(Reading {
            version: catalog.own_version(),
            is_replaced: false,
        });
        let path = catalog.path().to_path_buf();
        let work = move || Library::load(&Catalog::open(&path)?).map(Box::new);
        self.tasks.run(ctx, work, TaskResult::LibraryRead);
    }

    /// Leaves out what the user changed in the meantime, because it would seem to be undone.
    pub(crate) fn finish_reading_library(&mut self, result: Result<Box<Library>, TaskError>) {
        let Some(reading) = self.library.reading.take() else {
            return;
        };
        let version = self.catalog.as_ref().map(Catalog::own_version);
        let is_current = !reading.is_replaced && version == Some(reading.version);
        match result {
            Ok(library) if is_current && !self.library.is_outdated => {
                self.library.library.replace(*library);
                self.library.refresh();
            }
            // Whoever adds something reads it again.
            Ok(_) => {}
            Err(e) => tracing::warn!(error = %e, "Failed to read the library"),
        }
    }

    /// Render the whole Library module, except for the toolbar and the status bar.
    pub(crate) fn ui_library(&mut self, ui: &mut egui::Ui) {
        self.library.drop_places.clear();
        self.reload_library();
        if self.import.is_choosing() {
            return self.ui_import_view(ui);
        }

        if self.similar.review.is_some() {
            self.ui_similar_review(ui);
            self.ui_trash_report(ui.ctx());
            return;
        }

        let area = ui.max_rect();
        let is_shown = !self.is_focused();
        let panel = egui::Panel::left("library_folders")
            .default_size(220.0)
            .size_range(160.0..=400.0);
        show_panel(ui, panel, is_shown, |ui| self.ui_sidebar(ui));
        let panel = egui::Panel::right("library_details")
            .default_size(240.0)
            .size_range(200.0..=400.0);
        show_panel(ui, panel, is_shown, |ui| {
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| self.ui_details(ui));
        });
        show_panel(ui, egui::Panel::top("library_filter"), is_shown, |ui| {
            ui.add_space(4.0);
            self.ui_filter(ui);
            ui.add_space(4.0);
        });
        self.ui_tether_panel(ui);
        if self.is_focused() {
            self.ui_focus_mode(ui);
        } else if self.tether.is_live() {
            egui::CentralPanel::default().show(ui, |ui| self.ui_live_view(ui));
        } else if self.compare_active {
            egui::CentralPanel::default().show(ui, |ui| self.ui_library_compare(ui));
        } else if self.loupe_active {
            egui::CentralPanel::default().show(ui, |ui| self.ui_library_loupe(ui));
        } else {
            egui::CentralPanel::default().show(ui, |ui| self.ui_grid(ui));
        }
        self.ui_hovering_files(ui, area);
        self.ui_delete_node(ui.ctx());
        self.ui_remove_photos(ui.ctx());
        self.ui_undo_import(ui.ctx());
        self.ui_trash_photos(ui.ctx());
        self.ui_trash_report(ui.ctx());
    }

    /// Show that files of another program can be dropped here, unless a row of the sidebar does.
    fn ui_hovering_files(&self, ui: &egui::Ui, area: Rect) {
        if file_drop::is_hovering(ui.ctx()) {
            let pos = ui.ctx().pointer_latest_pos();
            if pos.is_none_or(|pos| self.library.drop_places.at(pos).is_none()) {
                paint_target(ui, area);
            }
        }
    }

    /// Change the library and the catalog, and update what is shown.
    pub(crate) fn change_library<T>(
        &mut self,
        change: impl FnOnce(&mut Library, &Catalog) -> Result<T, ServiceError>,
    ) -> Option<T> {
        let catalog = self.catalog.as_ref()?;
        let result = change(&mut self.library.library, catalog);
        self.library.refresh();
        match result {
            Ok(value) => Some(value),
            Err(e) => {
                self.show_service_error(MessageId::ErrorLibraryChange, &e);
                None
            }
        }
    }

    /// Open a photo to edit it, or play a video in another program.
    pub(crate) fn open_or_play(&mut self, ctx: &egui::Context, id: ImageId) {
        let image = self.library.library.image(id);
        let Some(image) = image.filter(|image| image.format.is_video()) else {
            return self.open_from_library(ctx, id);
        };
        if self.library.shared.is_awaited(id) {
            return self.show_needs_original();
        }
        let path = image.path.clone();
        // Owned, so the arguments do not borrow the library across the call.
        let filename = image.filename.clone();
        let args = MessageArgs::new().with("filename", filename.as_str());
        self.show_message(MessageId::StatusOpeningVideo, &args);
        self.tasks.run(
            ctx,
            move || lumenark_services::play_video(&path),
            TaskResult::VideoOpened,
        );
    }

    /// Open a photo of the library. Does nothing for videos.
    pub(crate) fn open_from_library(&mut self, ctx: &egui::Context, id: ImageId) {
        let image = self.library.library.image(id);
        let Some(image) = image.filter(|image| !image.format.is_video()) else {
            return;
        };
        let path = image.path.clone();
        if self.library.shared.is_awaited(id) {
            return self.show_preview_of_awaited(ctx, id);
        }
        self.open(ctx, path, Some(id));
    }

    /// Forget what is shown of photos that use another file now.
    pub(crate) fn reload_changed_files(&mut self, ids: &[ImageId]) {
        if ids.is_empty() {
            return;
        }
        self.invalidate_pending_loads();
        self.close_removed_photo(ids);
        self.second_window.latest.reload(ids);
        for id in ids {
            self.library.thumbnails.invalidate(*id);
        }
        self.missing_files.check();
    }

    pub(crate) fn apply_photo_action(&mut self, ctx: &egui::Context, action: PhotoAction) {
        let mut ids = self.library.selected();
        if !action.works_with_videos() {
            ids = self.library.without_videos(ids);
            if ids.is_empty() {
                return self.show_message(MessageId::LibraryNotForVideos, &MessageArgs::new());
            }
            ids = self.library.with_originals(ids);
            if ids.is_empty() {
                return self.show_needs_original();
            }
        }
        match action {
            PhotoAction::Open => {
                let current = self.library.selection.current;
                let current = current.filter(|id| ids.contains(id));
                if let Some(id) = current.or(ids.first().copied()) {
                    self.open_or_play(ctx, id);
                }
            }
            PhotoAction::AddTo(node) => self.add_to_node(node, &ids),
            PhotoAction::RemoveFrom(node) => {
                let result = self.change_library(|library, catalog| match node {
                    Node::Folder(id) => library.remove_from_folder(catalog, id, &ids),
                    Node::Keyword(id) => library.remove_keyword(catalog, id, &ids),
                });
                if result.is_some() {
                    let id = match node {
                        Node::Folder(_) => MessageId::StatusRemovedFromFolder,
                        Node::Keyword(_) => MessageId::StatusKeywordRemoved,
                    };
                    let args = MessageArgs::new().with("count", ids.len());
                    self.show_message(id, &args);
                }
            }
            PhotoAction::AddKeyword(path) => {
                self.change_library(|library, catalog| {
                    library.add_keyword_path(catalog, &path, &ids)
                });
            }
            PhotoAction::AskToRemove => self.library.photos_to_remove = ids,
            PhotoAction::AskToTrash => {
                self.library.trash_failures.clear();
                self.library.trash_refresh_error = None;
                self.library.photos_to_trash = ids;
            }
            PhotoAction::AskForTime => self.ask_for_time(ids),
            PhotoAction::SaveSidecars => self.save_sidecars(ctx, ids),
            PhotoAction::AskToReimport => self.ask_to_reimport(ids),
            PhotoAction::CombinePairs => self.combine_pairs(ctx, &ids),
            PhotoAction::SeparatePairs => self.separate_pairs(&ids),
            PhotoAction::FindFile => {
                if let Some(id) = ids.first() {
                    self.find_file(ctx, *id);
                }
            }
            PhotoAction::SearchFolder => self.search_folder(ctx),
            PhotoAction::AddToNewFolder => {
                let id = self.change_library(|library, catalog| {
                    library.add_to_new_folder(catalog, "New folder", &ids)
                });
                if let Some(id) = id {
                    self.library.start_renaming(Node::Folder(id));
                }
            }
            PhotoAction::CopyEdits => self.copy_adjustments(ctx),
            PhotoAction::PasteEdits => self.paste_adjustments_to(ctx, &ids),
            PhotoAction::ApplyPreset(name) => self.apply_preset_to(ctx, &name, &ids),
            PhotoAction::UseProfile(profile) => self.use_profile_for(ctx, profile, &ids),
            PhotoAction::AskToReset => self.library.photos_to_reset = ids,
            PhotoAction::PasteRepairs => self.paste_repairs_to(ctx, &ids),
            PhotoAction::ApplyTemplate(name) => self.apply_template_to(ctx, &name, &ids),
            PhotoAction::Merge(kind) => self.ask_to_merge(kind, &ids),
            PhotoAction::Export => self.export_from_library(ids),
            PhotoAction::AutoTag => {
                self.start_auto_tag(ctx, &ids);
            }
        }
    }
}

/// A photo count in the active catalog.
pub(crate) fn photo_count_localized(localization: &Localizer, count: usize) -> String {
    let args = MessageArgs::new().with("count", count);
    localization.format(MessageId::StatusPhotoCount, &args)
}

/// Like [`photo_count_localized`], if `videos` of the files are not photos.
pub(crate) fn file_count_localized(
    localization: &Localizer,
    count: usize,
    videos: usize,
) -> String {
    match (count - videos, videos) {
        (photos, 0) => photo_count_localized(localization, photos),
        (0, videos) => {
            let args = MessageArgs::new().with("count", videos);
            localization.format(MessageId::StatusVideoCount, &args)
        }
        (photos, videos) => {
            let args = MessageArgs::new()
                .with("photos", photos)
                .with("videos", videos);
            localization.format(MessageId::StatusPhotoAndVideoCount, &args)
        }
    }
}

/// Legacy English photo count retained for any out-of-area compatibility
/// caller; migrated AI and audit-log views use the active catalog instead.
#[allow(dead_code)]
pub(crate) fn photo_count(count: usize) -> String {
    format!("{count} photo{}", if count == 1 { "" } else { "s" })
}
