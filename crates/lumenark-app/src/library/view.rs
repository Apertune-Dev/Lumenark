//! The Library module: its state and the photo grid.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, FontId, Rect, Sense, Vec2, pos2, vec2};
use lumenark_catalog::Catalog;
use lumenark_core::{CameraProfile, ColorLabel, Flag, FolderId, ImageId, PhotoFilter, Place};
use lumenark_services::{Library, ServiceError, SystemTrash, TrashFailure, TrashReport};

use crate::app::LumenarkApp;
use crate::develop::focus_mode::show_panel;
use crate::library::capture_time_dialog::TimeDialog;
use crate::library::description_editor::DescriptionEditor;
use crate::library::details::KeywordEditor;
use crate::library::pairs::PairQuestion;
use crate::library::sidebar::{Node, NodeTree, ui_confirm, ui_confirm_with, ui_drag_label};
use crate::screens::map::ScreenMap;
use crate::tasks::TaskResult;
use crate::theme;
use crate::thumbnail_textures::ThumbnailTextures;

/// Space between photos in the grid.
const GAP: f32 = 8.0;
/// Height of the line below a photo.
pub(crate) const FOOTER: f32 = 24.0;
pub(crate) const REJECT_COLOR: Color32 = Color32::from_rgb(225, 75, 75);

/// State of the Library module.
pub(crate) struct LibraryView {
    pub library: Library,
    /// Whether the catalog has changed since `library` was read.
    pub is_outdated: bool,
    pub place: Place,
    pub filter: PhotoFilter,
    /// What the user typed as first and last day.
    pub dates: [String; 2],
    /// Photos in the grid.
    pub visible: Vec<ImageId>,
    /// The same without videos, for everything that shows one photo after another.
    pub photos: Vec<ImageId>,
    pub counts: Counts,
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
    /// Photos whose files the user is asked to move to the OS trash.
    photos_to_trash: Vec<ImageId>,
    /// Detailed failures from the last confirmed trash action.
    pub(crate) trash_failures: Vec<TrashFailure>,
    /// A library refresh failure after files were moved.
    trash_refresh_error: Option<String>,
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
    pub(crate) descriptions: DescriptionEditor,
    /// The smart folder whose rule is shown in the filter bar.
    pub edited_rule: Option<FolderId>,
    /// The project whose settings dialog is open.
    pub project_settings_dialog: Option<ProjectSettingsDialog>,
    pub keyword_editor: KeywordEditor,
}

/// Numbers of photos, which are slow to calculate for every frame.
#[derive(Default)]
pub(crate) struct Counts {
    pub all: usize,
    pub unsorted: usize,
    pub nodes: HashMap<Node, usize>,
}

/// Where the photos of a grid are.
pub(crate) struct GridLayout {
    pub columns: usize,
    count: usize,
    cell: Vec2,
}

impl GridLayout {
    pub fn new(width: f32, cell_width: f32, count: usize) -> Self {
        Self {
            columns: ((width + GAP) / (cell_width + GAP)).max(1.0) as usize,
            count,
            cell: vec2(cell_width, cell_width * 0.75 + FOOTER),
        }
    }

    pub fn height(&self) -> f32 {
        self.count.div_ceil(self.columns) as f32 * (self.cell.y + GAP)
    }

    pub fn rect(&self, origin: egui::Pos2, index: usize) -> Rect {
        let (row, column) = (index / self.columns, index % self.columns);
        let position = vec2(column as f32, row as f32) * (self.cell + Vec2::splat(GAP));
        Rect::from_min_size(origin + position, self.cell)
    }

    /// The photos in the visible rows.
    pub fn shown(&self, viewport: Rect) -> std::ops::Range<usize> {
        let row = |y: f32| (y / (self.cell.y + GAP)).max(0.0);
        let first = row(viewport.top()) as usize * self.columns;
        let last = row(viewport.bottom()).ceil() as usize * self.columns;
        first..last.min(self.count)
    }
}

/// Paint a photo as large as it fits.
pub(crate) fn paint_texture(
    painter: &egui::Painter,
    texture: &egui::TextureHandle,
    area: Rect,
    tint: Color32,
) {
    let size = texture.resolution_vec2();
    let scale = (area.width() / size.x).min(area.height() / size.y);
    let photo = Rect::from_center_size(area.center(), size * scale);
    let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    painter.image(texture.id(), photo, whole, tint);
}

pub(crate) fn paint_no_preview(painter: &egui::Painter, area: Rect, color: Color32) {
    let font = FontId::proportional(12.0);
    painter.text(
        area.center(),
        Align2::CENTER_CENTER,
        "No preview",
        font,
        color,
    );
}

/// Paint the sign for playing on top of the picture of a video, or instead of it.
pub(crate) fn paint_video(painter: &egui::Painter, area: Rect, color: Color32) {
    let center = area.center();
    let radius = (area.width().min(area.height()) * 0.2).clamp(6.0, 26.0);
    let stroke = egui::Stroke::new((radius / 12.0).max(1.0), color);
    painter.circle(center, radius, Color32::from_black_alpha(130), stroke);
    let corner = |x, y| center + vec2(x, y) * radius;
    // Its middle is a third of the way from the left, so it looks centered.
    let sign = vec![corner(-0.3, -0.5), corner(0.6, 0.0), corner(-0.3, 0.5)];
    painter.add(egui::Shape::convex_polygon(sign, color, egui::Stroke::NONE));
}

/// Paint a short text on top of a photo.
pub(crate) fn paint_badge(
    painter: &egui::Painter,
    position: egui::Pos2,
    align: Align2,
    text: &str,
    color: Color32,
) -> Rect {
    let galley = painter.layout_no_wrap(text.into(), FontId::proportional(12.0), color);
    let badge = align.anchor_size(position, galley.size() + vec2(8.0, 4.0));
    painter.rect_filled(badge, 3.0, Color32::from_black_alpha(190));
    painter.galley(badge.min + vec2(4.0, 2.0), galley, color);
    badge
}

/// Show on top of a photo that it is a RAW and a JPEG file.
pub(crate) fn paint_pair_badge(painter: &egui::Painter, area: Rect) {
    let (corner, align) = (area.left_bottom(), Align2::LEFT_BOTTOM);
    paint_badge(painter, corner, align, "RAW+JPEG", Color32::WHITE);
}

/// Of the bar below the loupe and the compared photos.
const BAR_HEIGHT: f32 = 36.0;
const NOT_FOR_VIDEOS: &str = "This works only with photos. Double-click a video to play it";
const BACK: &str = "Back to the grid (Esc)";

/// How the Library shows photos.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum LibraryMode {
    Grid,
    Loupe,
    Compare,
}

/// Photos that are dragged from the grid.
pub(crate) struct DraggedPhotos(pub Vec<ImageId>);

/// Editable state of the project settings dialog. Empty strings mean "not set".
/// Kept in the view so that edits survive between frames.
pub(crate) struct ProjectSettingsDialog {
    pub folder_id: FolderId,
    pub develop_preset: String,
    pub export_preset: String,
    /// Whether a watermark is configured (false = none).
    pub watermark_enabled: bool,
    pub watermark: lumenark_core::WatermarkConfig,
}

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

/// Keep removed IDs hidden when a stale in-memory model rebuilds the grid.
fn retain_pending_removals(visible: &mut Vec<ImageId>, pending: &HashSet<ImageId>) {
    if !pending.is_empty() {
        visible.retain(|id| !pending.contains(id));
    }
}

/// Remove deleted catalog rows even when the post-delete library reload failed
/// and the in-memory model could not be refreshed.
fn remove_from_grid(
    visible: &mut Vec<ImageId>,
    selection: &mut PhotoSelection,
    removed: &[ImageId],
) {
    visible.retain(|id| !removed.contains(id));
    selection.retain(visible);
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
            place: Place::default(),
            filter: PhotoFilter::default(),
            dates: Default::default(),
            visible: Vec::new(),
            photos: Vec::new(),
            counts: Counts::default(),
            folders: Rc::default(),
            keywords: Rc::default(),
            selection: PhotoSelection::default(),
            can_paste_repairs: false,
            can_paste_edits: false,
            develop_presets: Vec::new(),
            camera_profiles: Vec::new(),
            photos_to_reset: Vec::new(),
            layer_templates: Vec::new(),
            cell_width: 180.0,
            columns: 1,
            scroll_to_current: false,
            thumbnails,
            closed_nodes: HashSet::new(),
            renamed_node: None,
            node_to_delete: None,
            photos_to_remove: Vec::new(),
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
            descriptions: DescriptionEditor::default(),
            edited_rule: None,
            project_settings_dialog: None,
            keyword_editor: KeywordEditor::default(),
        }
    }

    /// Read everything again. A failed read stays outdated so a later frame can
    /// retry instead of treating the stale model as current.
    fn reload(&mut self, catalog: &Catalog) -> Result<(), ServiceError> {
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
        self.folders = Rc::new(NodeTree::of_folders(&self.library));
        self.keywords = Rc::new(NodeTree::of_keywords(&self.library));
        self.keyword_editor.invalidate();
        self.descriptions.invalidate();
        let edited = self.edited_rule.map(Place::Folder);
        if edited.is_some_and(|place| self.library.rule_of(place).is_none()) {
            self.edited_rule = None;
        }
        self.visible = self.library.photos(self.place, &self.filter);
        retain_pending_removals(&mut self.visible, &self.removed_pending_reload);
        let missing = self.visible.iter().filter(|id| self.is_missing(**id));
        self.missing_count = missing.count();
        self.shows_only_missing &= !self.missing.is_empty();
        if self.shows_only_missing {
            self.visible.retain(|id| self.missing.contains(id));
        }
        self.selection.retain(&self.visible);
        self.photos = self.without_videos(self.visible.clone());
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
            self.show_error("Failed to read the library", &e);
        }
    }

    /// Render the whole Library module, except for the toolbar and the status bar.
    pub(crate) fn ui_library(&mut self, ui: &mut egui::Ui) {
        self.reload_library();
        if self.import.is_choosing() {
            return self.ui_import_view(ui);
        }

        if self.similar.review.is_some() {
            self.ui_similar_review(ui);
            self.ui_trash_report(ui.ctx());
            return;
        }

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
        self.ui_delete_node(ui.ctx());
        self.ui_remove_photos(ui.ctx());
        self.ui_trash_photos(ui.ctx());
        self.ui_trash_report(ui.ctx());
    }

    /// Render the compare view: two photos side by side with synchronized zoom.
    fn ui_library_compare(&mut self, ui: &mut egui::Ui) {
        // Load the selected photo as the reference (left side) if needed.
        if self.session.is_none()
            && let Some(id) = self.library.selection.current
        {
            self.open_from_library(ui.ctx(), id);
        }

        // Load the candidate (right side) if needed.
        if self.compare_session.is_none()
            && let Some(id) = self.compare_photo_id
        {
            self.compare_open(ui.ctx(), id);
        }

        let area = ui.available_rect_before_wrap();
        let photo_area = egui::Rect::from_min_max(
            area.min,
            egui::pos2(area.right(), area.bottom() - BAR_HEIGHT),
        );
        let half_width = photo_area.width() / 2.0;
        let left_area = egui::Rect::from_min_max(
            photo_area.min,
            egui::pos2(photo_area.left() + half_width, photo_area.bottom()),
        );
        let right_area = egui::Rect::from_min_max(
            egui::pos2(photo_area.left() + half_width, photo_area.top()),
            photo_area.max,
        );

        // Render left side (reference).
        self.ui_compare_side(ui, left_area, true);

        // Render right side (candidate).
        self.ui_compare_side(ui, right_area, false);

        // Synchronize zoom between the two canvases.
        self.sync_compare_views();

        // Divider line between the two photos.
        ui.painter().line_segment(
            [
                egui::pos2(photo_area.left() + half_width, photo_area.top()),
                egui::pos2(photo_area.left() + half_width, photo_area.bottom()),
            ],
            egui::Stroke::new(1.0, ui.visuals().weak_text_color()),
        );

        // Bottom navigation bar.
        self.ui_compare_bar(ui, area);
    }

    /// Render one side of the compare view.
    ///
    /// `is_left` selects the reference (main session) or candidate (compare session).
    fn ui_compare_side(&mut self, ui: &mut egui::Ui, area: egui::Rect, is_left: bool) {
        use lumenark_services::Shown;

        let (geometry, _) = self.shown_geometry();
        let shown = Shown {
            geometry,
            mask: None,
            is_unedited: false,
        };
        let ctx = ui.ctx().clone();
        let renderer = Arc::clone(&self.renderer);
        let mut result = Ok(());
        // Each side reacts to the pointer on its own.
        let builder = egui::UiBuilder::new().id_salt(is_left).max_rect(area);

        if is_left {
            let Some(session) = self.session.as_ref() else {
                self.ui_compare_placeholder(ui, area, "No reference photo");
                return;
            };
            let photo_size = session.photo_size();
            let image_size = geometry.output_size(photo_size);
            let preview = &mut self.preview;
            let canvas = &mut self.canvas;
            ui.scope_builder(builder, |ui| {
                let _clicked = canvas.ui(ui, image_size, |view| {
                    let frame;
                    (frame, result) = preview.update(&ctx, &renderer, session, view, shown);
                    frame
                });
            });
        } else {
            let Some(session) = self.compare_session.as_ref() else {
                self.ui_compare_placeholder(ui, area, "Loading…");
                return;
            };
            let photo_size = session.photo_size();
            let image_size = geometry.output_size(photo_size);
            let preview = &mut self.compare_preview;
            let canvas = &mut self.compare_canvas;
            ui.scope_builder(builder, |ui| {
                let _clicked = canvas.ui(ui, image_size, |view| {
                    let frame;
                    (frame, result) = preview.update(&ctx, &renderer, session, view, shown);
                    frame
                });
            });
        }
        if let Err(e) = result {
            self.show_error("Failed to update compare preview", &*e);
        }

        // Label at the top.
        let label = if is_left { "Reference" } else { "Candidate" };
        ui.painter().text(
            egui::pos2(area.left() + 8.0, area.top() + 8.0),
            egui::Align2::LEFT_TOP,
            label,
            egui::FontId::proportional(12.0),
            theme::canvas_text_color(ui.ctx()),
        );
    }

    /// Render a placeholder for an empty compare side.
    fn ui_compare_placeholder(&self, ui: &mut egui::Ui, area: egui::Rect, text: &str) {
        ui.painter()
            .rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
        ui.scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
            ui.vertical_centered(|ui| {
                ui.add_space(area.height() * 0.4);
                ui.colored_label(theme::canvas_text_color(ui.ctx()), text);
            });
        });
    }

    /// Show the same part of both photos.
    ///
    /// Detects which canvas was zoomed or moved since the last frame, and copies it to the other.
    fn sync_compare_views(&mut self) {
        if self.canvas.view() != self.compare_last_left_view {
            self.compare_canvas.set_view(self.canvas.view());
        } else if self.compare_canvas.view() != self.compare_last_right_view {
            self.canvas.set_view(self.compare_canvas.view());
        }
        self.compare_last_left_view = self.canvas.view();
        self.compare_last_right_view = self.compare_canvas.view();
    }

    /// Render the bottom navigation bar for the compare view.
    fn ui_compare_bar(&mut self, ui: &mut egui::Ui, area: egui::Rect) {
        let bar = egui::Rect::from_min_max(
            egui::pos2(area.left(), area.bottom() - BAR_HEIGHT),
            area.right_bottom(),
        );
        ui.painter()
            .rect_filled(bar, 0.0, ui.visuals().window_fill().gamma_multiply(0.85));

        ui.scope_builder(egui::UiBuilder::new().max_rect(bar.shrink(4.0)), |ui| {
            ui.horizontal(|ui| {
                if ui.button("Grid").on_hover_text(BACK).clicked() {
                    self.show_library_as(ui.ctx(), LibraryMode::Grid);
                }
                ui.separator();
                for (name, help, distance) in [
                    ("⏴", "Previous candidate (left arrow key)", -1),
                    ("⏵", "Next candidate (right arrow key)", 1),
                ] {
                    if ui.button(name).on_hover_text(help).clicked() {
                        self.compare_step(ui.ctx(), distance);
                    }
                }
                ui.separator();

                // Position indicator for the candidate.
                if let Some(current) = self.compare_photo_id
                    && let Some(pos) = self.library.photos.iter().position(|id| *id == current)
                {
                    ui.weak(format!("{} of {}", pos + 1, self.library.photos.len()));
                }

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let candidate = self.compare_photo_id;
                    let image = candidate.and_then(|id| self.library.library.image(id));
                    if let Some(image) = image.cloned() {
                        self.ui_photo_marks(ui, &image);
                        ui.separator();
                        ui.add(egui::Label::new(format!("Right: {}", image.filename)).truncate());
                    }
                });
            });
        });
    }

    /// Move the candidate photo in compare view.
    fn compare_step(&mut self, ctx: &egui::Context, direction: isize) {
        if let Some(id) = self.library.neighbor(self.compare_photo_id, direction) {
            self.compare_open(ctx, id);
        }
    }

    /// Render the loupe view: a single photo shown large for culling.
    fn ui_library_loupe(&mut self, ui: &mut egui::Ui) {
        use lumenark_services::Shown;

        // Load the selected photo if none is loaded.
        if self.session.is_none()
            && let Some(id) = self.library.selection.current
        {
            self.open_from_library(ui.ctx(), id);
        }

        let Some(session) = &self.session else {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.4);
                ui.label("No photo selected");
                ui.add_space(8.0);
                if ui.button("Back to grid").clicked() {
                    self.loupe_active = false;
                }
            });
            return;
        };

        let (geometry, _) = self.shown_geometry();
        let shown = Shown {
            geometry,
            mask: None,
            is_unedited: false,
        };

        let whole = ui.available_rect_before_wrap();
        // The zoom buttons would cover the bar below otherwise.
        let area = whole.with_max_y(whole.bottom() - BAR_HEIGHT);
        if self.ui_opening_photo(ui, area) {
            self.ui_loupe_bar(ui, whole, None);
            return;
        }
        let photo_size = session.photo_size();
        let image_size = geometry.output_size(photo_size);
        let ctx = ui.ctx().clone();
        let mut result = Ok(());

        let mut has_preview = true;
        let clicked = ui
            .scope_builder(egui::UiBuilder::new().max_rect(area), |ui| {
                self.canvas.ui(ui, image_size, |view| {
                    let frame;
                    (frame, result) =
                        self.preview
                            .update(&ctx, &self.renderer, session, view, shown);
                    has_preview = frame.is_some() || result.is_err();
                    frame
                })
            })
            .inner;
        if let Err(e) = result {
            self.show_error("Failed to update preview", &*e);
        }

        let drawn = self.canvas.image_rect(area, image_size);
        if !has_preview {
            self.paint_until_preview(ui, area, drawn);
        }
        let map = ScreenMap::new(drawn, &geometry, photo_size);
        self.paint_focus_points(ui, area, &map);

        // Navigation bar at the bottom.
        self.ui_loupe_bar(ui, whole, clicked);
        self.canvas.ui_zoom(ui, area, image_size);
    }

    /// Render the navigation bar at the bottom of the loupe view.
    fn ui_loupe_bar(&mut self, ui: &mut egui::Ui, area: egui::Rect, clicked: Option<egui::Pos2>) {
        // Clicking the photo advances to the next one.
        if clicked.is_some() {
            self.loupe_step(ui.ctx(), 1);
        }

        let bar = egui::Rect::from_min_max(
            egui::pos2(area.left(), area.bottom() - BAR_HEIGHT),
            area.right_bottom(),
        );
        ui.painter()
            .rect_filled(bar, 0.0, ui.visuals().window_fill().gamma_multiply(0.85));

        ui.scope_builder(egui::UiBuilder::new().max_rect(bar.shrink(4.0)), |ui| {
            ui.horizontal(|ui| {
                if ui.button("Grid").on_hover_text(BACK).clicked() {
                    self.show_library_as(ui.ctx(), LibraryMode::Grid);
                }
                ui.separator();
                for (name, help, distance) in [
                    ("⏴", "Previous photo (left arrow key)", -1),
                    ("⏵", "Next photo (right arrow key)", 1),
                ] {
                    if ui.button(name).on_hover_text(help).clicked() {
                        self.loupe_step(ui.ctx(), distance);
                    }
                }
                ui.separator();

                // Position indicator.
                if let Some(current) = self.library.selection.current
                    && let Some(pos) = self.library.photos.iter().position(|id| *id == current)
                {
                    ui.weak(format!("{} of {}", pos + 1, self.library.photos.len()));
                }
                ui.separator();
                self.ui_focus_points_button(ui, true);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let current = self.library.selection.current;
                    let image = current.and_then(|id| self.library.library.image(id));
                    if let Some(image) = image.cloned() {
                        self.ui_photo_marks(ui, &image);
                    }
                });
            });
        });
    }

    /// Move to the next or previous photo in loupe view.
    fn loupe_step(&mut self, ctx: &egui::Context, direction: isize) {
        let current = self.library.selection.current;
        if let Some(id) = self.library.neighbor(current, direction) {
            self.library.select_photo(id);
            self.open_from_library(ctx, id);
        }
    }

    /// Show the photos of the Library in another way. Does nothing without a selected photo,
    /// except for the grid.
    pub(crate) fn show_library_as(&mut self, ctx: &egui::Context, mode: LibraryMode) {
        let is_shown = match mode {
            LibraryMode::Grid => !self.loupe_active && !self.compare_active,
            LibraryMode::Loupe => self.loupe_active,
            LibraryMode::Compare => self.compare_active,
        };
        let current = self.library.selection.current;
        if is_shown || (current.is_none() && mode != LibraryMode::Grid) {
            return;
        }
        if mode != LibraryMode::Grid && current.is_some_and(|id| self.library.is_video(id)) {
            self.show_status(NOT_FOR_VIDEOS);
            return;
        }
        self.loupe_active = false;
        self.compare_active = false;
        self.compare_session = None;
        self.compare_photo_id = None;
        self.compare_loading = false;
        match (mode, current) {
            (LibraryMode::Loupe, Some(id)) => {
                self.loupe_active = true;
                self.open_from_library(ctx, id);
            }
            (LibraryMode::Compare, Some(id)) => self.start_comparing(ctx, id),
            _ => {}
        }
    }

    /// The selected photo becomes the reference (left) and the next photo becomes the candidate
    /// (right).
    fn start_comparing(&mut self, ctx: &egui::Context, reference_id: ImageId) {
        self.compare_active = true;

        // Load the reference photo into the main session.
        self.open_from_library(ctx, reference_id);

        // Load the next photo as the candidate.
        if let Some(candidate_id) = self.library.neighbor(Some(reference_id), 1)
            && candidate_id != reference_id
        {
            self.compare_open(ctx, candidate_id);
        }

        // Reset zoom sync state.
        self.compare_last_left_view = self.canvas.view();
        self.compare_last_right_view = self.compare_canvas.view();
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
                self.show_error("Failed to change the library", &e);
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
        let path = image.path.clone();
        self.show_status(format!("Opening {} in the video player…", image.filename));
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
        self.open(ctx, path, Some(id));
    }

    pub(crate) fn handle_library_shortcuts(&mut self, ctx: &egui::Context) {
        use crate::shortcuts::ShortcutAction;

        let shortcuts = self.settings.shortcuts.clone();
        let none = egui::Modifiers::NONE;
        let pressed = |modifiers, key| ctx.input_mut(|i| i.consume_key(modifiers, key));

        if let Some(view) = &mut self.import.view {
            // Escape closes the list of a combo box first.
            if !egui::Popup::is_any_open(ctx) && pressed(none, egui::Key::Escape) {
                // The comparison closes first, which goes back to all photos.
                if view.review.take().is_none() && view.new_review.take().is_none() {
                    self.import.view = None;
                }
            } else if shortcuts.consume(ShortcutAction::SelectAll, ctx) {
                view.photos.select_visible(true);
            }
            return;
        }

        if self.similar.review.is_some() {
            self.handle_similar_shortcuts(ctx);
            return;
        }

        self.handle_undo_shortcuts(ctx);

        for (mode, action) in [
            (LibraryMode::Grid, ShortcutAction::ShowGrid),
            (LibraryMode::Loupe, ShortcutAction::ShowLoupe),
            (LibraryMode::Compare, ShortcutAction::ComparePhotos),
        ] {
            if shortcuts.consume(action, ctx) {
                self.show_library_as(ctx, mode);
                return;
            }
        }
        if shortcuts.consume(ShortcutAction::CopyAdjustments, ctx) {
            self.copy_adjustments(ctx);
        } else if shortcuts.consume(ShortcutAction::PasteAdjustments, ctx) {
            let ids = self.library.without_videos(self.library.selected());
            if !ids.is_empty() {
                self.paste_adjustments_to(ctx, &ids);
            }
        }

        // Compare view has its own navigation.
        if self.compare_active {
            if pressed(none, egui::Key::Escape) {
                self.show_library_as(ctx, LibraryMode::Grid);
                return;
            }
            if pressed(none, egui::Key::ArrowLeft) {
                self.compare_step(ctx, -1);
                return;
            }
            if pressed(none, egui::Key::ArrowRight) {
                self.compare_step(ctx, 1);
                return;
            }
            // Pick/reject flags work on the candidate.
            if let Some(id) = self.compare_photo_id {
                self.handle_mark_shortcuts(ctx, &[id]);
            }
            return;
        }

        // Loupe view has its own navigation.
        if self.loupe_active {
            if pressed(none, egui::Key::Escape) {
                self.loupe_active = false;
                return;
            }
            if pressed(none, egui::Key::ArrowLeft) {
                self.loupe_step(ctx, -1);
                return;
            }
            if pressed(none, egui::Key::ArrowRight) {
                self.loupe_step(ctx, 1);
                return;
            }
            // Pick/reject flags work in loupe mode.
            if let Some(id) = self.library.selection.current {
                self.handle_mark_shortcuts(ctx, &[id]);
            }
            return;
        }

        if shortcuts.consume(ShortcutAction::SelectAll, ctx) {
            self.library.selection.ids = self.library.visible.iter().copied().collect();
        }
        // Grid navigation with arrow keys (not customizable — spatial navigation).
        let columns = self.library.columns as isize;
        for (key, distance) in [
            (egui::Key::ArrowLeft, -1),
            (egui::Key::ArrowRight, 1),
            (egui::Key::ArrowUp, -columns),
            (egui::Key::ArrowDown, columns),
        ] {
            if pressed(none, key) {
                self.library.move_selection(distance);
            }
        }

        let ids = self.library.selected();
        if ids.is_empty() {
            return;
        }
        self.handle_mark_shortcuts(ctx, &ids);
        if shortcuts.consume(ShortcutAction::Delete, ctx) {
            self.library.photos_to_remove.clone_from(&ids);
        }
        if shortcuts.consume(ShortcutAction::OpenPhoto, ctx)
            && let Some(id) = self.library.selection.current.or(ids.first().copied())
        {
            self.open_or_play(ctx, id);
        }
    }

    /// Rate photos with number keys, and flag them.
    pub(crate) fn handle_mark_shortcuts(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        use crate::shortcuts::ShortcutAction;

        let shortcuts = self.settings.shortcuts.clone();

        for (rating, action) in [
            (0, ShortcutAction::Rating0),
            (1, ShortcutAction::Rating1),
            (2, ShortcutAction::Rating2),
            (3, ShortcutAction::Rating3),
            (4, ShortcutAction::Rating4),
            (5, ShortcutAction::Rating5),
        ] {
            if shortcuts.consume(action, ctx) {
                self.change_library(|library, catalog| library.set_rating(catalog, ids, rating));
            }
        }
        for (action, label) in [
            (ShortcutAction::LabelRed, ColorLabel::Red),
            (ShortcutAction::LabelOrange, ColorLabel::Orange),
            (ShortcutAction::LabelYellow, ColorLabel::Yellow),
            (ShortcutAction::LabelGreen, ColorLabel::Green),
            (ShortcutAction::LabelBlue, ColorLabel::Blue),
            (ShortcutAction::LabelPurple, ColorLabel::Purple),
            (ShortcutAction::LabelMagenta, ColorLabel::Magenta),
        ] {
            if shortcuts.consume(action, ctx) {
                // The same key again removes the label.
                let has_label = |id: &ImageId| {
                    let image = self.library.library.image(*id);
                    image.is_some_and(|image| image.label == Some(label))
                };
                let label = (!ids.iter().all(has_label)).then_some(label);
                self.change_library(|library, catalog| library.set_label(catalog, ids, label));
            }
        }
        for (action, flag) in [
            (ShortcutAction::FlagPick, Flag::Pick),
            (ShortcutAction::FlagReject, Flag::Reject),
            (ShortcutAction::FlagNone, Flag::None),
        ] {
            if shortcuts.consume(action, ctx) {
                self.change_library(|library, catalog| library.set_flag(catalog, ids, flag));
            }
        }
    }

    /// Render the photos.
    fn ui_grid(&mut self, ui: &mut egui::Ui) {
        if self.library.visible.is_empty() {
            self.ui_empty_grid(ui);
            return;
        }
        let mut action = None;
        let view = &mut self.library;
        let layout = GridLayout::new(ui.available_width(), view.cell_width, view.visible.len());
        view.columns = layout.columns;

        let mut shown = Vec::new();
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show_viewport(ui, |ui, viewport| {
                ui.set_height(layout.height());
                ui.set_width(ui.available_width());
                let origin = ui.max_rect().min;
                if std::mem::take(&mut view.scroll_to_current)
                    && let current = view.selection.current
                    && let Some(index) = view.visible.iter().position(|id| Some(*id) == current)
                {
                    ui.scroll_to_rect(layout.rect(origin, index), None);
                }
                for index in layout.shown(viewport) {
                    shown.push(view.visible[index]);
                    view.ui_photo(ui, index, layout.rect(origin, index), &mut action);
                }
            });
        self.request_thumbnails(ui.ctx(), &shown);
        ui_dragged_photos(ui.ctx());
        if let Some(action) = action {
            self.apply_photo_action(ui.ctx(), action);
        }
    }

    /// Ask before removing photos from the library.
    fn ui_remove_photos(&mut self, ctx: &egui::Context) {
        let count = self.library.photos_to_remove.len();
        if count == 0 {
            return;
        }
        let title = format!("Remove {} from the library?", photo_count(count));
        let text = "Their edits, ratings, and keywords are deleted. You can undo this until you \
                    close Lumenark. The files stay on disk. To hide photos only here, remove them from the \
                    folder instead.";
        let Some(is_confirmed) = ui_confirm(ctx, &title, text, "Remove from the library") else {
            return;
        };
        let ids = std::mem::take(&mut self.library.photos_to_remove);
        if !is_confirmed {
            return;
        }
        // They can come back.
        if let Err(e) = self.save_edits() {
            return self.show_error("Failed to save the edits", &e);
        }
        let result = self.change_library(|library, catalog| library.remove_photos(catalog, &ids));
        if result.is_some() {
            self.forget_removed_photos(&ids);
            self.show_status(format!("Removed {} from the library", photo_count(count)));
        }
    }

    /// Ask before moving photo files to the operating system trash.
    fn ui_trash_photos(&mut self, ctx: &egui::Context) {
        let count = self.library.photos_to_trash.len();
        if count == 0 {
            return;
        }
        let title = format!("Move {} to the trash?", photo_count(count));
        let answer = ui_confirm_with(
            ctx,
            &title,
            trash_confirmation_text(),
            "Move to trash",
            |ui| {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    "⚠ Files leave their current folders. This is separate from catalog-only removal",
                );
            },
        );
        let Some(is_confirmed) = answer else {
            return;
        };
        let ids = std::mem::take(&mut self.library.photos_to_trash);
        if !is_confirmed {
            return;
        }
        if !self.may_trash_files() {
            return;
        }
        if let Err(e) = self.save_edits() {
            return self.show_error("Files were not moved because saving the edits failed", &e);
        }
        let result = self.change_library(|library, catalog| {
            library.move_photos_to_trash(catalog, &ids, &SystemTrash)
        });
        if let Some(report) = result {
            self.finish_trash(report);
        }
    }

    /// Whether nothing else uses files of photos. Tells the user if something does.
    pub(crate) fn may_trash_files(&mut self) -> bool {
        let photo_work = self.is_loading
            || self.next_photos.is_running()
            || self.compare_loading
            || self.similar.is_running()
            || self.library.thumbnails.is_running();
        let is_busy = self.import.is_running()
            || self.watch.is_running()
            || self.export_state.is_running()
            || self.sidecars.is_running()
            || photo_work;
        if is_busy {
            self.show_error(
                "Files were not moved",
                &std::io::Error::other(
                    "Wait for imports, watched folders, exports, sidecar writing, and photo loads to finish, then try again",
                ),
            );
        }
        !is_busy
    }

    /// Apply the app-side cleanup and present the result of a trash action.
    pub(crate) fn finish_trash(&mut self, mut report: TrashReport) {
        let removed = std::mem::take(&mut report.removed);
        let moved_files = report.moved_files;
        let failed = report.failed.len();
        self.library.trash_failures = report.failed;
        self.library.trash_refresh_error = report.refresh_error.take();
        if moved_files > 0 {
            self.missing_files.check();
        }
        if !removed.is_empty() {
            self.invalidate_pending_loads();
            self.forget_removed_photos(&removed);
        }
        let summary = trash_status_text(removed.len(), failed, moved_files);
        let refresh_error = self.library.trash_refresh_error.clone();
        if failed > 0 || refresh_error.is_some() {
            let reason = refresh_error
                .or_else(|| {
                    self.library
                        .trash_failures
                        .first()
                        .map(|failure| failure.reason.clone())
                })
                .unwrap_or_else(|| "See the report".to_string());
            self.show_error(&summary, &std::io::Error::other(reason));
        } else {
            self.show_status(summary);
        }
    }

    /// Show every failed unit and any files that were already moved.
    fn ui_trash_report(&mut self, ctx: &egui::Context) {
        if self.library.trash_failures.is_empty() && self.library.trash_refresh_error.is_none() {
            return;
        }
        let failures = std::mem::take(&mut self.library.trash_failures);
        let refresh_error = self.library.trash_refresh_error.take();
        let mut close = false;
        let modal = egui::Modal::new(egui::Id::unique("trash failure report")).show(ctx, |ui| {
            ui.set_width(560.0);
            ui.heading("⚠ Trash action needs attention");
            ui.label(
                "Failed photos remain in the library. Already-moved files are in the OS trash \
                 and cannot be rolled back by Lumenark",
            );
            if let Some(error) = &refresh_error {
                ui.colored_label(ui.visuals().error_fg_color, error);
            }
            egui::ScrollArea::vertical()
                .max_height(360.0)
                .show(ui, |ui| {
                    for failure in &failures {
                        ui.group(|ui| {
                            ui.label(trash_failure_text(failure));
                        });
                    }
                });
            if ui.button("Close").clicked() {
                close = true;
            }
        });
        if close || modal.should_close() {
            return;
        }
        self.library.trash_failures = failures;
        self.library.trash_refresh_error = refresh_error;
    }

    /// Forget what is shown of photos that use another file now.
    pub(crate) fn reload_changed_files(&mut self, ids: &[ImageId]) {
        if ids.is_empty() {
            return;
        }
        self.invalidate_pending_loads();
        self.close_removed_photo(ids);
        for id in ids {
            self.library.thumbnails.invalidate(*id);
        }
        self.missing_files.check();
    }

    /// Close photos that are not in the library any more.
    pub(crate) fn forget_removed_photos(&mut self, ids: &[ImageId]) {
        if self.library.trash_refresh_error.is_some() {
            self.library
                .removed_pending_reload
                .extend(ids.iter().copied());
        }
        remove_from_grid(&mut self.library.visible, &mut self.library.selection, ids);
        self.library.photos.retain(|id| !ids.contains(id));
        self.close_removed_photo(ids);
        if self.compare_photo_id.is_some_and(|id| ids.contains(&id)) {
            self.compare_active = false;
            self.compare_session = None;
            self.compare_photo_id = None;
            self.compare_loading = false;
        }
        self.loupe_active &= self.session.is_some();
        self.library.thumbnails.remove(ids);
        self.refresh_catalog_info();
    }

    fn ui_empty_grid(&mut self, ui: &mut egui::Ui) {
        ui.vertical_centered(|ui| {
            ui.add_space(ui.available_height() * 0.35);
            if self.catalog.is_none() {
                ui.label("The library is not available. You can still open single photos.");
                ui.add_space(8.0);
                if ui.button("Open photo…").clicked() {
                    self.open_with_dialog(ui.ctx());
                }
            } else if self.library.filter.is_active() || self.library.shows_only_missing {
                ui.label("No photo matches the filter.");
            } else if self.library.counts.all > 0 {
                ui.label("No photos here. Drag some onto a folder to add them.");
            } else {
                ui.heading("Your library is empty");
                ui.add_space(8.0);
                if ui.button("Import photos…").clicked() {
                    self.open_import_view(ui.ctx(), None);
                }
            }
        });
    }

    pub(crate) fn apply_photo_action(&mut self, ctx: &egui::Context, action: PhotoAction) {
        let mut ids = self.library.selected();
        if !action.works_with_videos() {
            ids = self.library.without_videos(ids);
            if ids.is_empty() {
                return self.show_status(NOT_FOR_VIDEOS);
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
                    let what = match node {
                        Node::Folder(_) => "Removed from the folder",
                        Node::Keyword(_) => "Keyword removed",
                    };
                    self.show_status(format!("{what}: {}", photo_count(ids.len())));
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
            PhotoAction::Export => self.export_from_library(ids),
            PhotoAction::AutoTag => {
                self.start_auto_tag(ctx, &ids);
            }
        }
    }
}

impl LibraryView {
    /// Render one photo of the grid.
    fn ui_photo(
        &mut self,
        ui: &mut egui::Ui,
        index: usize,
        rect: Rect,
        action: &mut Option<PhotoAction>,
    ) {
        let id = self.visible[index];
        let Some(image) = self.library.image(id) else {
            return;
        };
        let response = ui.interact(rect, ui.scope_id().with(id), Sense::click_and_drag());
        let is_selected = self.selection.ids.contains(&id);
        let visuals = ui.visuals();
        let painter = ui.painter_at(rect.expand(1.0));

        let highlight = visuals.selection.bg_fill;
        painter.rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
        let area = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - FOOTER));
        let area = area.shrink(4.0);
        let weak = visuals.weak_text_color();
        self.paint_photo(&painter, id, area, weak);

        // Badges on top of the photo.
        let badge = |position, align, text: &str, color| {
            paint_badge(&painter, position, align, text, color);
        };
        match image.flag {
            Flag::Pick => badge(area.min, Align2::LEFT_TOP, "⚑", Color32::WHITE),
            Flag::Reject => badge(area.min, Align2::LEFT_TOP, "✖", REJECT_COLOR),
            Flag::None => {}
        }
        if image.variant > 0 {
            let text = format!("Copy {}", image.variant);
            badge(area.right_top(), Align2::RIGHT_TOP, &text, Color32::WHITE);
        }
        if image.companion.is_some() {
            paint_pair_badge(&painter, area);
        }
        if self.is_missing(id) {
            badge(
                area.right_bottom(),
                Align2::RIGHT_BOTTOM,
                "Missing",
                REJECT_COLOR,
            );
        }

        // The line below the photo.
        let line = rect.bottom() - FOOTER / 2.0;
        let mut right = rect.right() - 8.0;
        if let Some(label) = image.label {
            let dot = Rect::from_center_size(pos2(right - 5.0, line), Vec2::splat(10.0));
            painter.rect_filled(dot, 2.0, label_color(label));
            right -= 16.0;
        }
        if image.rating > 0 {
            let stars = "★".repeat(image.rating.into());
            let font = FontId::proportional(11.0);
            let end = pos2(right, line);
            let color = visuals.text_color();
            right = painter
                .text(end, Align2::RIGHT_CENTER, stars, font, color)
                .left()
                - 6.0;
        }
        let name = Rect::from_min_max(
            pos2(rect.left() + 8.0, rect.bottom() - FOOTER),
            pos2(right, rect.bottom()),
        );
        let start = name.left_center();
        let font = FontId::proportional(12.0);
        ui.painter_at(name.intersect(ui.clip_rect())).text(
            start,
            Align2::LEFT_CENTER,
            &image.filename,
            font,
            weak,
        );
        if is_selected {
            let stroke = egui::Stroke::new(2.0, highlight);
            painter.rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Inside);
        }

        self.handle_photo_input(ui, &response, id, action);
    }

    /// Paint the thumbnail of a photo, as large as it fits.
    pub fn paint_photo(&self, painter: &egui::Painter, id: ImageId, area: Rect, weak: Color32) {
        if let Some(texture) = self.thumbnails.get(id) {
            let tint = match self.library.image(id).map(|image| image.flag) {
                Some(Flag::Reject) => Color32::from_gray(90),
                _ => Color32::WHITE,
            };
            paint_texture(painter, texture, area, tint);
        } else if self.thumbnails.has_failed(id) && !self.is_video(id) {
            paint_no_preview(painter, area, weak);
        }
        if self.is_video(id) {
            paint_video(painter, area, weak);
        }
    }

    /// What opening does.
    pub(crate) fn open_hint(&self, id: ImageId) -> &'static str {
        if self.is_video(id) {
            "Play this video in the default player of the system"
        } else {
            "Edit this photo"
        }
    }

    fn handle_photo_input(
        &mut self,
        ui: &egui::Ui,
        response: &egui::Response,
        id: ImageId,
        action: &mut Option<PhotoAction>,
    ) {
        if response.double_clicked() {
            self.selection
                .click(&self.visible, id, egui::Modifiers::NONE);
            *action = Some(PhotoAction::Open);
        } else if response.clicked() {
            let modifiers = ui.input(|i| i.modifiers);
            self.selection.click(&self.visible, id, modifiers);
        }
        if response.secondary_clicked() && self.selection.ids.contains(&id) {
            // The menu opens the photo that was clicked, not another selected one.
            self.selection.current = Some(id);
        }
        // Dragging or right-clicking another photo is not about the selected ones.
        if (response.drag_started() || response.secondary_clicked())
            && !self.selection.ids.contains(&id)
        {
            self.selection
                .click(&self.visible, id, egui::Modifiers::NONE);
        }
        if response.drag_started() {
            response.dnd_set_drag_payload(DraggedPhotos(self.selected()));
        }
        response.context_menu(|ui| {
            let ids = self.selected();
            let open = ui.button("Open");
            if open.on_hover_text(self.open_hint(id)).clicked() {
                *action = Some(PhotoAction::Open);
            }
            if ids.iter().any(|id| !self.is_video(*id)) {
                if ui.button("Export…").clicked() {
                    *action = Some(PhotoAction::Export);
                }
                ui.menu_button("Edits", |ui| self.ui_edit_actions(ui, action));
            }
            ui.menu_button("Folders", |ui| self.ui_folder_choice(ui, &ids, action));
            self.ui_remove_from_folder(ui, action);
            if ui.button("Change capture time…").clicked() {
                *action = Some(PhotoAction::AskForTime);
            }
            self.ui_missing_actions(ui, &ids, action);
            crate::library::sidecar_writer::ui_sidecar_actions(ui, action);
            self.ui_pair_actions(ui, &ids, action);
            if ui.button("Remove from the library…").clicked() {
                *action = Some(PhotoAction::AskToRemove);
            }
            ui.separator();
            let warning = egui::RichText::new("⚠ Delete from disk…")
                .color(ui.visuals().warn_fg_color);
            if ui
                .button(warning)
                .on_hover_text("Move originals, XMP sidecars, and RAW+JPEG companions to the OS trash. This is not catalog-only removal")
                .clicked()
            {
                *action = Some(PhotoAction::AskToTrash);
            }
        });
        if let Some(image) = self.library.image(id)
            && !response.context_menu_opened()
        {
            response
                .clone()
                .on_hover_text_at_pointer(image.path.display().to_string());
        }
    }
}

/// Show the number of dragged photos next to the pointer.
fn ui_dragged_photos(ctx: &egui::Context) {
    if let Some(photos) = egui::DragAndDrop::payload::<DraggedPhotos>(ctx) {
        ui_drag_label(ctx, &photo_count(photos.0.len()));
    }
}

pub(crate) fn label_color(label: ColorLabel) -> Color32 {
    match label {
        ColorLabel::Red => Color32::from_rgb(225, 75, 75),
        ColorLabel::Orange => Color32::from_rgb(240, 145, 50),
        ColorLabel::Yellow => Color32::from_rgb(230, 200, 60),
        ColorLabel::Green => Color32::from_rgb(80, 180, 95),
        ColorLabel::Blue => Color32::from_rgb(75, 130, 225),
        ColorLabel::Purple => Color32::from_rgb(145, 95, 215),
        ColorLabel::Magenta => Color32::from_rgb(215, 85, 175),
    }
}

pub(crate) fn photo_count(count: usize) -> String {
    format!("{count} photo{}", if count == 1 { "" } else { "s" })
}

/// Like [`photo_count`], if `videos` of the files are not photos.
pub(crate) fn file_count(count: usize, videos: usize) -> String {
    let video_count = |count| format!("{count} {}", if count == 1 { "video" } else { "videos" });
    match (count - videos, videos) {
        (photos, 0) => photo_count(photos),
        (0, videos) => video_count(videos),
        (photos, videos) => format!("{} and {}", photo_count(photos), video_count(videos)),
    }
}

fn trash_confirmation_text() -> &'static str {
    "The original photos, existing XMP sidecars (both naming conventions), and RAW+JPEG \
     companions with their sidecars will be moved to the OS trash/recycle bin, not permanently \
     erased. After all files of a photo move successfully, its catalog entries, edits, ratings, \
     and keywords are removed. Shared originals with unselected virtual copies are skipped. \
     If imports, watched folders, exports, sidecar writing, or photo loads are active, Lumenark \
     asks you to wait and retry. Lumenark cannot undo this action and clears library undo/redo \
     history. If a file fails, \
     earlier files may already be in the trash; the report lists them. Recover through the OS \
     and reimport"
}

fn trash_status_text(removed: usize, failed: usize, moved_files: usize) -> String {
    let success = match removed {
        0 => "No photos removed from the library".to_string(),
        count => format!("Moved {} to the trash", photo_count(count)),
    };
    if failed == 0 {
        format!("{success} ({moved_files} files)")
    } else {
        format!("{success}; {} failed", photo_count(failed))
    }
}

fn trash_failure_text(failure: &TrashFailure) -> String {
    let mut text = format!("{}\n{}", failure.path.display(), failure.reason);
    if !failure.moved.is_empty() {
        text.push_str("\nAlready moved to trash:");
        for path in &failure.moved {
            text.push_str(&format!("\n• {}", path.display()));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counting_photos_and_videos() {
        assert_eq!(file_count(2, 0), "2 photos");
        assert_eq!(file_count(1, 1), "1 video");
        assert_eq!(file_count(5, 2), "3 photos and 2 videos");
    }

    #[test]
    fn test_selecting_photos() {
        let visible: Vec<_> = (0..5).map(|_| ImageId::new()).collect();
        let mut selection = PhotoSelection::default();
        let none = egui::Modifiers::NONE;
        let selected = |selection: &PhotoSelection| -> Vec<usize> {
            (0..5)
                .filter(|i| selection.ids.contains(&visible[*i]))
                .collect()
        };

        selection.click(&visible, visible[1], none);
        selection.click(&visible, visible[3], egui::Modifiers::SHIFT);
        assert_eq!(selected(&selection), [1, 2, 3]);
        selection.click(&visible, visible[0], egui::Modifiers::SHIFT);
        assert_eq!(selected(&selection), [0, 1]);
        selection.click(&visible, visible[4], egui::Modifiers::COMMAND);
        selection.click(&visible, visible[0], egui::Modifiers::COMMAND);
        assert_eq!(selected(&selection), [1, 4]);
        selection.retain(&visible[..2]);
        assert_eq!(selected(&selection), [1]);
        selection.click(&visible, visible[2], none);
        assert_eq!(selected(&selection), [2]);
    }

    #[test]
    fn removed_photos_stay_hidden_when_a_stale_grid_is_rebuilt() {
        let mut visible: Vec<_> = (0..3).map(|_| ImageId::new()).collect();
        let removed = visible[1];
        let pending = HashSet::from([removed]);
        let mut selection = PhotoSelection {
            ids: visible.iter().copied().collect(),
            current: Some(removed),
        };

        remove_from_grid(&mut visible, &mut selection, &[removed]);
        for _ in 0..2 {
            // A refresh from the stale model can append the ID again.
            visible.push(removed);
            selection.ids.insert(removed);
            selection.current = Some(removed);
            retain_pending_removals(&mut visible, &pending);
            selection.retain(&visible);
            assert!(!visible.contains(&removed));
            assert!(!selection.ids.contains(&removed));
            assert_eq!(selection.current, None);
        }
    }

    #[test]
    fn failed_reload_remains_outdated_for_a_later_retry() {
        let mut is_outdated = false;
        let mut pending = HashSet::from([ImageId::new()]);
        assert!(
            finish_reload(
                &mut is_outdated,
                &mut pending,
                Err(ServiceError::PhotoMissing),
            )
            .is_err()
        );
        assert!(is_outdated);
        assert!(!pending.is_empty());

        finish_reload(&mut is_outdated, &mut pending, Ok(())).unwrap();
        assert!(!is_outdated);
        assert!(pending.is_empty());
    }

    #[test]
    fn trash_confirmation_explains_scope_and_recovery() {
        let text = trash_confirmation_text();
        for expected in [
            "OS trash/recycle bin",
            "not permanently erased",
            "XMP sidecars",
            "RAW+JPEG",
            "cannot undo",
            "clears library undo/redo history",
            "Recover through the OS",
        ] {
            assert!(text.contains(expected), "missing {expected:?}");
        }
    }

    #[test]
    fn trash_status_distinguishes_partial_success() {
        assert_eq!(
            trash_status_text(2, 0, 4),
            "Moved 2 photos to the trash (4 files)"
        );
        assert_eq!(
            trash_status_text(1, 2, 3),
            "Moved 1 photo to the trash; 2 photos failed"
        );
        assert_eq!(
            trash_status_text(0, 1, 0),
            "No photos removed from the library; 1 photo failed"
        );
    }

    #[test]
    fn trash_report_includes_files_already_moved() {
        let failure = TrashFailure {
            ids: Vec::new(),
            path: "/photos/a.jpg".into(),
            reason: "permission denied".into(),
            moved: vec!["/photos/a.jpg.xmp".into()],
        };
        let text = trash_failure_text(&failure);
        assert!(text.contains("/photos/a.jpg"));
        assert!(text.contains("permission denied"));
        assert!(text.contains("Already moved to trash:"));
        assert!(text.contains("/photos/a.jpg.xmp"));
    }
}
