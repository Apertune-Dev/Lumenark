//! The view for choosing which photos to import, and where to. It replaces the Library while it
//! is open.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, FontId, Pos2, Rect, Sense, pos2, vec2};
use lumenark_core::{FolderId, ImageFormat, PerceptualHash};
use lumenark_services::{
    Destination, DuplicateAction, FailedFile, ImportCandidate, ImportComparison, ImportJobStore,
    ImportOptions, ImportScan, ImportSource, ScanOptions, ScanUpdate, ServiceError,
    ThumbnailResult, UsbCamera, cards_of, find_devices, is_on_camera,
};

use crate::app::{LumenarkApp, service_error_message, task_error_message};
use crate::import::duplicates::{Choice, Review};
use crate::import::group_review::NewReview;
use crate::import::large_view::{Copies, FileSizes, LargeView, Shown};
use crate::import::presets::NewPhotoChoice;
use crate::import::project_files::{self, ProjectFiles};
use crate::import::similar::NewGroup;
use crate::import::stacks::{Stacks, ui_stacks};
use crate::import::{ImportSettings, ui_files};
use crate::library::face_views::hint_texts;
use crate::library::sidebar::{Node, NodeTree};
use crate::library::view::{
    FOOTER, paint_badge, paint_missing_codec_localized, paint_no_preview_text, paint_pair_badge,
    paint_texture, paint_video,
};
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};
use crate::thumbnail_textures::ThumbnailFailure;
use crate::toggle::ToggleUi;

/// How many thumbnails are kept, which is more than fit on a screen.
const MAX_KEPT: usize = 600;
/// Photos that are not imported are darker.
const UNSELECTED: Color32 = Color32::from_gray(90);

/// Build a cached error with an app-owned wrapper and raw technical details.
pub(crate) fn import_error(
    localization: &Localizer,
    id: MessageId,
    error: &dyn std::error::Error,
) -> StatusMessage {
    let details = error.to_string();
    let args = MessageArgs::new().with(TECHNICAL_DETAILS, details.as_str());
    StatusMessage::localized(localization, id, &args, true)
}

/// Keep an unstructured diagnostic raw; it is not app-owned translatable text.
pub(crate) fn import_raw_error(
    localization: &Localizer,
    error: &dyn std::error::Error,
) -> StatusMessage {
    StatusMessage::legacy(localization, error.to_string(), true)
}

/// Map a structured service error at the app boundary, retaining owned args.
/// With the TechnicalDetails fallback, an unmapped service diagnostic remains
/// byte-for-byte raw instead of acquiring a translated wrapper.
pub(crate) fn import_service_error(
    localization: &Localizer,
    fallback: MessageId,
    error: &ServiceError,
) -> StatusMessage {
    let (id, args) = service_error_message(fallback, error);
    if fallback == MessageId::TechnicalDetails && id == MessageId::TechnicalDetails {
        import_raw_error(localization, error)
    } else {
        StatusMessage::localized(localization, id, &args.as_args(), true)
    }
}

/// Map a background task error, preserving raw fallback for unknown errors.
pub(crate) fn import_task_error(
    localization: &Localizer,
    fallback: MessageId,
    error: &(dyn std::error::Error + Send + Sync + 'static),
) -> StatusMessage {
    let (id, args) = task_error_message(fallback, error);
    if fallback == MessageId::TechnicalDetails && id == MessageId::TechnicalDetails {
        import_raw_error(localization, error)
    } else {
        StatusMessage::localized(localization, id, &args.as_args(), true)
    }
}

/// Stable zero/nonzero key for optional sections of a complete message.
pub(crate) fn import_presence(count: usize) -> &'static str {
    if count == 0 { "zero" } else { "nonzero" }
}

/// A photo at the source.
pub(crate) struct Item {
    pub candidate: ImportCandidate,
    pub is_selected: bool,
    /// What the user chose if the library may have the photo already.
    pub resolution: Option<DuplicateAction>,
    pub texture: Option<egui::TextureHandle>,
    /// Why there is no preview, if creating it failed.
    failure: Option<ThumbnailFailure>,
    /// Whether the scan still looks for similar photos.
    is_comparing: bool,
    /// Number of the group with similar new photos.
    pub group: Option<usize>,
    /// When it was last shown.
    last_use: u64,
}

/// The photos at the source, and which of them the user wants.
#[derive(Default)]
pub(crate) struct PhotoList {
    pub items: Vec<Item>,
    /// Photos that look similar to each other.
    pub groups: Vec<NewGroup>,
    /// Positions of photos that match the filter.
    pub visible: Vec<usize>,
    /// How the grid shows them.
    pub stacks: Stacks,
    /// Whether the user wants no hints about faces. Those that were found stay for later.
    pub hides_faces: bool,
    only_new: bool,
    format: Option<ImageFormat>,
    /// Formats of all photos. Empty if there is only one.
    formats: Vec<ImageFormat>,
    /// Where a range of photos starts.
    last_click: Option<usize>,
    before_click: Option<BeforeClick>,
    frame: u64,
}

/// What a click changed, because it can be the first one of a double click.
struct BeforeClick {
    /// The photo that was clicked, or the one on top of a stack.
    photo: usize,
    selected: Vec<bool>,
    open_stack: Option<usize>,
    at: Click,
}

/// When and where the user clicked.
#[derive(Clone, Copy, Default)]
pub(crate) struct Click {
    /// In seconds.
    pub time: f64,
    pub position: Pos2,
}

/// The longest time between both clicks of a double click, as on Windows and macOS. egui only waits 0.3
/// seconds, but a slower second click would change the photo that moved there.
const DOUBLE_CLICK_SECONDS: f64 = 0.5;
/// How far the pointer can move between both clicks.
const DOUBLE_CLICK_DISTANCE: f32 = 8.0;

impl PhotoList {
    pub fn new(candidates: Vec<ImportCandidate>, only_new: bool) -> Self {
        let mut formats: Vec<_> = candidates.iter().map(|photo| photo.format).collect();
        formats.sort_by_key(|format| format.as_str());
        formats.dedup();
        if formats.len() == 1 {
            formats.clear();
        }
        let items = candidates.into_iter().map(|candidate| Item {
            candidate,
            is_selected: true,
            resolution: None,
            texture: None,
            failure: None,
            is_comparing: false,
            group: None,
            last_use: 0,
        });
        let mut list = Self {
            items: items.collect(),
            only_new,
            formats,
            ..Self::default()
        };
        list.apply_filter();
        list
    }

    pub fn has_format(&self, item: &Item) -> bool {
        self.format.is_none_or(|f| f == item.candidate.format)
    }

    /// Whether the photo matches the filter.
    pub fn is_visible(&self, item: &Item) -> bool {
        // The user wants to import a duplicate after choosing what to do with it.
        let is_new = item.candidate.is_imported != Some(true) || item.resolution.is_some();
        (is_new || !self.only_new) && self.has_format(item)
    }

    pub fn apply_filter(&mut self) {
        let items = self.items.iter().enumerate();
        let visible = items.filter(|(_, item)| self.is_visible(item));
        self.visible = visible.map(|(index, _)| index).collect();
        self.arrange();
    }

    #[cfg(test)]
    pub fn show_format(&mut self, format: Option<ImageFormat>) {
        self.format = format;
        self.apply_filter();
    }

    /// Select or deselect everything that the user sees.
    pub fn select_visible(&mut self, is_selected: bool) {
        for &index in &self.visible {
            self.items[index].is_selected = is_selected;
        }
    }

    /// Change one photo, or with `is_range` all from the last one that was clicked.
    fn click(&mut self, index: usize, is_range: bool) {
        if is_range
            && let Some(last) = self.last_click
            && let Some(range) = self.range(last, index)
        {
            let is_selected = self.items[last].is_selected;
            for index in range {
                self.items[index].is_selected = is_selected;
            }
            return;
        }
        let item = &mut self.items[index];
        item.is_selected = !item.is_selected;
        self.last_click = Some(index);
    }

    /// Follow a click that can be the second one of a double click. Returns the photo to open large, if
    /// the first click was on one, and takes back what that click changed.
    ///
    /// The first click can move the grid, so the second one can be on another photo, or on a button.
    pub fn follow_double_click(&mut self, at: Click) -> Option<usize> {
        let before = self.before_click.take().filter(|before| {
            at.time - before.at.time < DOUBLE_CLICK_SECONDS
                && at.position.distance(before.at.position) < DOUBLE_CLICK_DISTANCE
        })?;
        for (item, is_selected) in self.items.iter_mut().zip(before.selected) {
            item.is_selected = is_selected;
        }
        if self.stacks.open != before.open_stack
            && let Some(changed) = before.open_stack.or(self.stacks.open)
        {
            self.toggle_stack(changed);
        }
        Some(before.photo)
    }

    /// Follow a click on a photo or a stack.
    pub fn follow_click(&mut self, click: GridClick, is_range: bool, at: Click) {
        self.before_click = Some(BeforeClick {
            photo: click.photo,
            selected: self.items.iter().map(|item| item.is_selected).collect(),
            open_stack: self.stacks.open,
            at,
        });
        match click.stack {
            Some(group) => self.toggle_stack(group),
            None => self.click(click.photo, is_range),
        }
    }

    /// Photos to import. Hidden ones are not, so that the user knows what happens.
    pub fn selected(&self) -> impl Iterator<Item = &ImportCandidate> {
        let visible = self.visible.iter().map(|index| &self.items[*index]);
        visible
            .filter(|item| item.is_selected)
            .map(|item| &item.candidate)
    }

    /// What the button to start the import says.
    fn import_text(&self, localization: &Localizer) -> String {
        let visible = self.visible.iter().map(|index| &self.items[*index]);
        let (mut imported, mut skipped, mut videos): (usize, usize, usize) = (0, 0, 0);
        for item in visible.filter(|item| item.is_selected) {
            if item.is_skipped() {
                skipped += 1;
            } else {
                imported += 1;
                videos += usize::from(item.candidate.format.is_video());
            }
        }
        let identical = self.skipped_identical();
        (imported, skipped) = (imported.saturating_sub(identical), skipped + identical);
        let photos = imported.saturating_sub(videos);
        let files_kind = if videos == 0 {
            "photos"
        } else if photos == 0 {
            "videos"
        } else {
            "both"
        };
        let args = MessageArgs::new()
            .with("photos", photos)
            .with("videos", videos)
            .with("skipped", skipped)
            .with("files-kind", files_kind)
            .with("skipped-kind", import_presence(skipped));
        localization.format(MessageId::ImportButton, &args)
    }

    fn unchecked(&self) -> usize {
        let is_unchecked = |item: &&Item| item.candidate.is_imported.is_none();
        self.items.iter().filter(is_unchecked).count()
    }

    /// Remember that photos are visible. Returns those without a thumbnail.
    fn use_thumbnails(&mut self, shown: &[usize]) -> Vec<usize> {
        self.frame += 1;
        for &index in shown {
            self.items[index].last_use = self.frame;
        }
        let loaded = |item: &&mut Item| item.texture.is_some();
        let mut kept: Vec<_> = self.items.iter_mut().filter(loaded).collect();
        if kept.len() > MAX_KEPT {
            kept.sort_by_key(|item| item.last_use);
            let count = kept.len() - MAX_KEPT / 2;
            for item in kept.into_iter().take(count) {
                if item.last_use < self.frame {
                    item.texture = None;
                }
            }
        }
        let is_missing = |index: &usize| {
            let item = &self.items[*index];
            item.texture.is_none() && item.failure.is_none()
        };
        shown.iter().copied().filter(is_missing).collect()
    }
}

/// The virtual folder for new photos.
#[derive(Default)]
pub(crate) struct FolderChoice {
    pub folder: Option<FolderId>,
    /// Name of a new folder inside of `folder`.
    new_folder: Option<String>,
}

impl FolderChoice {
    pub fn new(folder: Option<FolderId>) -> Self {
        Self {
            folder,
            new_folder: None,
        }
    }

    /// Whether the user wants a new folder, but did not enter its name.
    pub fn has_missing_name(&self) -> bool {
        let name = self.new_folder.as_ref();
        name.is_some_and(|name| name.trim().is_empty())
    }

    pub fn new_name(&self) -> Option<String> {
        let name = self.new_folder.as_ref();
        name.map(|name| name.trim().to_string())
    }

    /// Render the folder choice with the active catalog.
    pub fn ui_localized(
        &mut self,
        ui: &mut egui::Ui,
        folders: &NodeTree,
        localization: &Localizer,
    ) {
        ui.strong(localization.text(MessageId::ImportFolderInLibrary));
        let selected = self.folder.map(|id| folders.path(Node::Folder(id)));
        egui::ComboBox::from_id_salt("import_folder")
            .selected_text(selected.unwrap_or_else(|| localization.text(MessageId::ImportNone)))
            .width(ui.available_width())
            .show_ui(ui, |ui| {
                ui.selectable_value(
                    &mut self.folder,
                    None,
                    localization.text(MessageId::ImportNone),
                );
                for entry in folders.all() {
                    if let Node::Folder(id) = entry.node
                        && !entry.is_smart
                    {
                        let name = folders.path(entry.node);
                        ui.selectable_value(&mut self.folder, Some(id), name);
                    }
                }
            });
        let mut creates_folder = self.new_folder.is_some();
        let text = localization.text(if self.folder.is_some() {
            MessageId::ImportCreateFolderInside
        } else {
            MessageId::ImportCreateFolder
        });
        if ui.toggle(&mut creates_folder, text).changed() {
            self.new_folder = creates_folder.then(String::new);
        }
        if let Some(name) = &mut self.new_folder {
            ui.add(
                egui::TextEdit::singleline(name)
                    .hint_text(localization.text(MessageId::ImportFolderNameHint))
                    .desired_width(f32::INFINITY),
            );
        }
    }
}

/// What the user chose so far.
#[derive(Default)]
pub(crate) struct ImportView {
    /// The folder to import, unless `camera` is set.
    source: String,
    /// Single files to import, dropped from a file browser. `None` for a folder or a camera.
    files: Option<Vec<PathBuf>>,
    pub camera: Option<UsbCamera>,
    /// The source that `is_camera` is about.
    checked_source: String,
    is_camera: bool,
    /// The memory cards that the source is on, which can be ejected after the import.
    /// `None` until they are found.
    cards: Option<Vec<PathBuf>>,
    /// Connected cameras and memory cards. `None` while searching.
    devices: Option<Vec<ImportSource>>,
    /// Whether the user wants to search again.
    searches: bool,
    library_folder: FolderChoice,
    /// What happens with the files, if they are for a project with a folder on disk.
    project_files: ProjectFiles<ImportSettings>,
    new_photos: NewPhotoChoice,
    recreates_folders: bool,
    /// The current source/start problem, retained as a renderable message.
    error: Option<StatusMessage>,
    /// What the list shows.
    scanned: Option<ScanOptions>,
    pub scan: Option<ImportScan>,
    /// Whether the list is not complete.
    is_searching: bool,
    pub photos: PhotoList,
    /// Open while the user compares photos with those of the library.
    pub review: Option<Review>,
    /// Open while the user compares new photos with each other.
    pub new_review: Option<NewReview>,
    /// Open while the user looks at one photo.
    pub large: Option<LargeView>,
    /// Photos of the camera that were copied to show them large.
    pub copies: Copies,
    pub file_sizes: FileSizes,
    unsupported: usize,
    failed: Vec<FailedFile>,
    /// Folders with exports, whose photos are not shown.
    left_out: Vec<PathBuf>,
    /// Photos of the library that similar ones cannot be found for yet.
    without_hash: usize,
    /// What the new photos look like, by the hash of their file.
    looks: HashMap<String, Option<PerceptualHash>>,
}

impl ImportView {
    /// Whether the faces of a group are still compared, which happens next from now on.
    pub fn waits_for_hints(&self, group: usize, finds_faces: bool) -> bool {
        let (Some(scan), Some(options)) = (&self.scan, &self.scanned) else {
            return false;
        };
        let is_camera = matches!(options.source, ImportSource::Camera(_));
        let waits = finds_faces && !is_camera && !self.photos.groups[group].has_all_hints;
        if waits {
            scan.request_hints(group);
        }
        waits
    }

    /// End the scan. Waits for a camera, which other programs could not use otherwise.
    pub fn close(self) {
        if let Some(scan) = self.scan
            && self.camera.is_some()
        {
            scan.stop();
        }
    }

    fn read_updates(&mut self, ctx: &egui::Context, only_new: bool, localization: &Localizer) {
        let mut is_checked = false;
        while let Some(update) = self.scan.as_ref().and_then(ImportScan::next_update) {
            match update {
                ScanUpdate::Found {
                    candidates,
                    unsupported,
                    failed,
                    left_out,
                    without_hash,
                } => {
                    self.photos = PhotoList::new(candidates, only_new);
                    self.unsupported = unsupported;
                    self.failed = failed;
                    self.left_out = left_out;
                    self.without_hash = without_hash;
                    self.is_searching = false;
                }
                ScanUpdate::Checked {
                    index,
                    is_imported,
                    matches,
                    is_compared_later,
                } => {
                    let item = &mut self.photos.items[index];
                    item.candidate.is_imported = Some(is_imported);
                    item.candidate.matches = matches;
                    item.is_comparing = is_compared_later;
                    is_checked = true;
                }
                ScanUpdate::Compared {
                    index,
                    matches,
                    look,
                } => {
                    self.looks
                        .extend(look.map(|look| (look.file_hash, look.hash)));
                    let item = &mut self.photos.items[index];
                    item.candidate.matches = matches;
                    item.is_comparing = false;
                }
                ScanUpdate::Copied { index, copy } => self.copies.add(index, copy),
                ScanUpdate::Grouped { groups } => self.photos.set_groups(groups),
                ScanUpdate::Hints { group, hints } => {
                    // The next key of the user is about the photos that they see.
                    let is_shown =
                        (self.new_review.as_ref()).is_some_and(|review| review.shown().0 == group);
                    self.photos.set_hints(group, hints, !is_shown);
                }
                ScanUpdate::Thumbnail { index, result } => {
                    let item = &mut self.photos.items[index];
                    match result {
                        ThumbnailResult::Loaded(image) => {
                            item.failure = None;
                            let size = [image.width() as usize, image.height() as usize];
                            let pixels = egui::ColorImage::from_rgba_unmultiplied(size, &image);
                            let options = egui::TextureOptions::LINEAR;
                            item.texture =
                                Some(ctx.load_texture("import_thumbnail", pixels, options));
                        }
                        ThumbnailResult::MissingCodec(missing) => {
                            // A stale photo must not stay visible next to the missing-codec sign.
                            item.failure = Some(ThumbnailFailure::MissingCodec(missing));
                            item.texture = None;
                        }
                        ThumbnailResult::Failed(_) => {
                            item.failure = Some(ThumbnailFailure::Failed);
                            item.texture = None;
                        }
                    }
                }
                ScanUpdate::Failed(e) => {
                    self.error = Some(import_service_error(
                        localization,
                        MessageId::TechnicalDetails,
                        &e,
                    ));
                    self.is_searching = false;
                    self.copies.end();
                }
            }
        }
        if is_checked && only_new {
            self.photos.apply_filter();
        }
    }

    /// What the user chose as source. `None` if there is nothing yet.
    fn chosen_source(&self, settings: &ImportSettings) -> Option<ScanOptions> {
        if let Some(files) = &self.files {
            return Some(ScanOptions {
                source: ImportSource::Files(files.clone()),
                include_subfolders: false,
                combines_pairs: settings.combines_pairs,
                includes_videos: settings.includes_videos,
                finds_similar: settings.finds_similar,
            });
        }
        let folder = self.source.trim();
        let (source, include_subfolders) = match &self.camera {
            Some(camera) => (ImportSource::Camera(camera.clone()), true),
            None if folder.is_empty() => return None,
            None => {
                let source = ImportSource::Folder(folder.into());
                (source, settings.include_subfolders)
            }
        };
        Some(ScanOptions {
            source,
            include_subfolders,
            combines_pairs: settings.combines_pairs,
            includes_videos: settings.includes_videos,
            finds_similar: settings.finds_similar,
        })
    }

    /// Why the import cannot start, if so.
    fn missing_choice(&self, settings: &ImportSettings) -> Option<MessageId> {
        let settings = self.project_files.choice(settings);
        let copies_files = settings.copies_files || self.is_on_camera();
        if self.photos.selected().next().is_none() {
            Some(MessageId::ImportMissingSelectPhotos)
        } else if copies_files && settings.destination.trim().is_empty() {
            Some(MessageId::ImportMissingDestination)
        } else if self.library_folder.has_missing_name() {
            Some(MessageId::ImportMissingFolderName)
        } else {
            None
        }
    }

    fn is_on_camera(&self) -> bool {
        self.is_camera || self.camera.is_some()
    }

    /// Whether the import can eject its source. Not if the library uses files on the same drive.
    fn can_eject(&self, settings: &ImportSettings) -> bool {
        let settings = self.project_files.choice(settings);
        if !settings.copies_files && !self.is_on_camera() {
            return false;
        }
        let destination = settings.destination.trim();
        let is_needed = |card: &PathBuf| Path::new(destination).starts_with(card);
        let cards = self.cards.as_deref().unwrap_or_default();
        self.camera.is_none() && !cards.is_empty() && !cards.iter().any(is_needed)
    }

    /// Whether the import ejects its source. The import looks for cards itself if they are not known yet.
    fn ejects_card(&self, settings: &ImportSettings) -> bool {
        settings.ejects_card && (self.cards.is_none() || self.can_eject(settings))
    }

    /// Use the cards that were found for a source, unless the user chose another one meanwhile.
    fn show_cards(&mut self, source: &ImportSource, cards: Vec<PathBuf>) {
        if self
            .scanned
            .as_ref()
            .is_some_and(|scanned| scanned.source == *source)
        {
            self.cards = Some(cards);
        }
    }

    /// Forget what is known about the source. A card can have been inserted or removed.
    fn search_again(&mut self) {
        self.devices = None;
        self.checked_source.clear();
        // Photos may have been added as well.
        self.scanned = None;
        self.cards = None;
    }

    /// Returns whether the user is typing, so that the source is not complete.
    fn ui_source(
        &mut self,
        ui: &mut egui::Ui,
        settings: &mut ImportSettings,
        localization: &Localizer,
    ) -> bool {
        ui.strong(localization.text(MessageId::ImportFrom));
        let mut is_typing = false;
        if self.files.is_some() {
            // Single files that were dropped from a file browser. They stay the source until the
            // user closes the view, so there is no folder field and no device list.
            let count = self.files.as_ref().map_or(0, Vec::len);
            let args = MessageArgs::new().with("count", count);
            ui.label(localization.format(MessageId::ImportDroppedFiles, &args));
            settings.ui_pairs(ui, localization);
            settings.ui_videos(ui, localization);
            settings.ui_similar(ui, localization);
            return false;
        }
        ui.add_enabled_ui(self.camera.is_none(), |ui| {
            is_typing = ui_folder_field_localized(
                ui,
                &mut self.source,
                MessageId::ImportFolderWithPhotos,
                localization,
            );
        });
        for device in self.devices.iter().flatten() {
            match device {
                ImportSource::Folder(card) => {
                    let name = card.parent().unwrap_or(card).display().to_string();
                    let is_chosen = self.camera.is_none() && Path::new(&self.source) == card;
                    let args = MessageArgs::new().with("name", name.as_str());
                    let button =
                        egui::Button::new(localization.format(MessageId::ImportMemoryCard, &args));
                    if ui.add(button.selected(is_chosen)).clicked() {
                        self.camera = None;
                        self.source = card.display().to_string();
                    }
                }
                ImportSource::Camera(camera) => {
                    let is_chosen = self.camera.as_ref() == Some(camera);
                    let args = MessageArgs::new().with("name", camera.name.as_str());
                    let button =
                        egui::Button::new(localization.format(MessageId::ImportCamera, &args));
                    if ui.add(button.selected(is_chosen)).clicked() {
                        // A second click goes back to the folder.
                        self.camera = (!is_chosen).then(|| camera.clone());
                    }
                }
                // Devices are only folders and cameras.
                ImportSource::Files(_) => {}
            }
        }
        ui.horizontal_wrapped(|ui| {
            let Some(devices) = &self.devices else {
                ui.weak(localization.text(MessageId::ImportLookingForDevices));
                return;
            };
            if devices.is_empty() {
                ui.weak(localization.text(MessageId::ImportNoDevices));
            }
            self.searches = ui
                .small_button(localization.text(MessageId::ImportSearchAgain))
                .clicked();
        });
        ui.add_enabled_ui(self.camera.is_none(), |ui| {
            ui.toggle(
                &mut settings.include_subfolders,
                localization.text(MessageId::ImportIncludeSubfolders),
            );
        });
        settings.ui_pairs(ui, localization);
        settings.ui_videos(ui, localization);
        settings.ui_similar(ui, localization);
        // Looking at a memory card can be slow, so not in every frame.
        if self.source != self.checked_source {
            self.checked_source.clone_from(&self.source);
            self.is_camera = is_on_camera(Path::new(self.source.trim()));
        }
        is_typing
    }

    fn ui_library_folder(
        &mut self,
        ui: &mut egui::Ui,
        folders: &NodeTree,
        localization: &Localizer,
    ) {
        self.library_folder.ui_localized(ui, folders, localization);
        ui.toggle(
            &mut self.recreates_folders,
            localization.text(MessageId::ImportCreateSourceFolders),
        );
    }

    /// Render what happens with the files.
    fn ui_files(
        &mut self,
        ui: &mut egui::Ui,
        remembered: &mut ImportSettings,
        localization: &Localizer,
    ) {
        let is_on_camera = self.is_on_camera();
        ui.strong(localization.text(MessageId::SettingsFiles));
        self.project_files
            .choice_mut(remembered)
            .ui_files(ui, is_on_camera, localization);
        let settings = self.project_files.choice(remembered);
        if settings.copies_files || is_on_camera {
            let destination = &settings.destination;
            self.project_files.ui_note(ui, destination, localization);
        }
        if self.can_eject(remembered) {
            remembered.ui_eject(ui, localization);
        }
    }

    /// Create the thumbnails of these photos next, if they have none.
    pub fn request_thumbnails(&mut self, shown: &[usize]) {
        let missing = self.photos.use_thumbnails(shown);
        if let Some(scan) = &self.scan {
            scan.request_thumbnails(missing);
        }
    }

    /// Render what the grid shows. Returns the photo to compare if the user wants that.
    fn ui_filter(
        &mut self,
        ui: &mut egui::Ui,
        settings: &mut ImportSettings,
        width: &mut f32,
        localization: &Localizer,
    ) -> Option<Comparison> {
        let mut compared = None;
        let photos = &mut self.photos;
        ui.horizontal_wrapped(|ui| {
            let mut has_changed = ui
                .toggle(
                    &mut settings.only_new,
                    localization.text(MessageId::ImportOnlyNewPhotos),
                )
                .changed();
            if !photos.formats.is_empty() {
                let name = |format: Option<ImageFormat>| {
                    format.map_or_else(
                        || localization.text(MessageId::ImportAllFormats),
                        |f| f.as_str().to_uppercase(),
                    )
                };
                egui::ComboBox::from_id_salt("import_format")
                    .selected_text(name(photos.format))
                    .show_ui(ui, |ui| {
                        let formats = photos.formats.iter().copied().map(Some);
                        for format in std::iter::once(None).chain(formats) {
                            let choice =
                                ui.selectable_value(&mut photos.format, format, name(format));
                            has_changed |= choice.changed();
                        }
                    });
            }
            if has_changed {
                photos.only_new = settings.only_new;
                photos.apply_filter();
            }
            ui.separator();
            let has_photos = !photos.visible.is_empty();
            for (id, is_selected) in [
                (MessageId::ImportSelectAll, true),
                (MessageId::ImportSelectNone, false),
            ] {
                if ui
                    .add_enabled(has_photos, egui::Button::new(localization.text(id)))
                    .clicked()
                {
                    photos.select_visible(is_selected);
                }
            }
            let slider = egui::Slider::new(width, 120.0..=360.0).show_value(false);
            ui.add(slider)
                .on_hover_text(localization.text(MessageId::ImportPhotoSizeHint));
        });
        ui.horizontal_wrapped(|ui| {
            let duplicates = photos.duplicates();
            if let Some(first) = duplicates.first() {
                let args = MessageArgs::new().with("count", duplicates.len());
                let text = egui::RichText::new(
                    localization.format(MessageId::ImportCompareLibrary, &args),
                );
                let button = ui
                    .button(text.strong())
                    .on_hover_text(localization.text(MessageId::ImportCompareLibraryHint));
                if button.clicked() {
                    compared = Some(Comparison::Library(*first));
                }
            }
            let stacks = &mut settings.stacks_similar;
            if let Some(first) = photos.ui_groups(ui, stacks, localization) {
                compared = Some(Comparison::New(first));
            }
            photos.use_stacks(settings.stacks_similar);
            let (shown, all) = (photos.visible.len(), photos.items.len());
            let selected = photos.selected().count();
            if all > 0 {
                let args = MessageArgs::new()
                    .with("shown", shown)
                    .with("all", all)
                    .with("selected", selected);
                ui.weak(localization.format(MessageId::ImportFilterShown, &args));
            }
            if shown > 0 {
                ui.weak(localization.text(MessageId::ImportOpenLargeTip));
            }
            let unchecked = photos.unchecked();
            if unchecked > 0 {
                let checked = all - unchecked;
                let args = MessageArgs::new().with("checked", checked).with("all", all);
                ui.weak(localization.format(MessageId::ImportComparingLibrary, &args));
            }
            let comparing = photos.items.iter().filter(|item| item.is_comparing).count();
            if unchecked == 0 && comparing > 0 {
                let args = MessageArgs::new().with("count", comparing);
                ui.weak(localization.format(MessageId::ImportLookingSimilar, &args));
            }
            if self.without_hash > 0 {
                let args = MessageArgs::new().with("count", self.without_hash);
                // Not a warning, because nobody asked for this comparison.
                ui.weak(localization.format(MessageId::ImportLibraryNotCompared, &args))
                    .on_hover_text(localization.text(MessageId::ImportSimilarLibraryHint));
            }
            if self.unsupported > 0 {
                let args = MessageArgs::new().with("count", self.unsupported);
                ui.weak(localization.format(MessageId::ImportUnsupportedCount, &args));
            }
            if !self.left_out.is_empty() {
                let args = MessageArgs::new().with("count", self.left_out.len());
                let text = localization.format(MessageId::ImportExportsLeftOut, &args);
                ui.weak(text).on_hover_ui(|ui| {
                    ui.label(localization.text(MessageId::ImportExportsLeftOutHint));
                    for folder in &self.left_out {
                        ui.weak(folder.display().to_string());
                    }
                });
            }
            if !self.failed.is_empty() {
                let color = ui.visuals().error_fg_color;
                let args = MessageArgs::new().with("count", self.failed.len());
                let text = localization.format(MessageId::ImportUnreadableFolders, &args);
                let title = localization.text(MessageId::ImportNotRead);
                ui.colored_label(color, text)
                    .on_hover_ui(|ui| ui_files(ui, &title, &self.failed, localization));
            }
        });
        compared
    }

    /// Render the photos. Returns the one to compare if the user wants that.
    pub fn ui_grid(
        &mut self,
        ui: &mut egui::Ui,
        cell_width: f32,
        localization: &Localizer,
    ) -> Option<Comparison> {
        if let Some(error) = &mut self.error {
            error.reload(localization);
        }
        if self.photos.visible.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(ui.available_height() * 0.35);
                if self.is_searching {
                    ui.spinner();
                    ui.label(localization.text(MessageId::ImportLookingForPhotos));
                } else if let Some(error) = &self.error {
                    ui.colored_label(ui.visuals().error_fg_color, error.text());
                } else if self.scanned.is_none() {
                    ui.label(localization.text(MessageId::ImportChooseSource));
                } else if self.photos.items.is_empty() {
                    ui.label(localization.text(MessageId::ImportNoPhotos));
                } else {
                    ui.label(localization.text(MessageId::ImportNoFilterMatch));
                }
            });
            return None;
        }
        let photos = &mut self.photos;
        let (actions, shown) = ui_stacks(ui, photos, cell_width, localization);
        let compared = actions.compared;
        let (at, is_click, is_range) = ui.input(|i| {
            let at = Click {
                time: i.time,
                position: i.pointer.interact_pos().unwrap_or_default(),
            };
            (at, i.pointer.primary_clicked(), i.modifiers.shift)
        });
        // Instead of what is under the pointer now.
        if is_click && let Some(photo) = photos.follow_double_click(at) {
            self.request_thumbnails(&shown);
            return Some(Comparison::Large(photo));
        }
        if let Some(click) = actions.clicked {
            photos.follow_click(click, is_range, at);
        }
        if let Some((index, choice)) = actions.chosen {
            photos.choose(index, choice, None);
        }
        if let Some((selected, is_selected)) = actions.selected {
            for index in selected {
                photos.items[index].is_selected = is_selected;
            }
        }
        if let Some(group) = actions.kept_group {
            photos.keep_all(group);
        }
        if let Some(group) = actions.toggled_stack {
            photos.toggle_stack(group);
        }
        self.request_thumbnails(&shown);
        compared
    }
}

/// A click on a photo or on a stack.
pub(crate) struct GridClick {
    /// The one on top of a stack.
    pub photo: usize,
    pub stack: Option<usize>,
}

/// What the user did in the grid.
#[derive(Default)]
pub(crate) struct GridActions {
    pub clicked: Option<GridClick>,
    pub compared: Option<Comparison>,
    chosen: Option<(usize, Choice)>,
    /// Photos to import, or not.
    pub selected: Option<(Vec<usize>, bool)>,
    /// A group whose photos are all imported.
    pub kept_group: Option<usize>,
    /// A stack to open or close.
    pub toggled_stack: Option<usize>,
}

impl GridActions {
    /// Compare the photos of a group with each other.
    pub fn compare_group(&mut self, photos: &PhotoList, group: usize) {
        let first = photos.members(group).first().copied();
        self.compared = first.map(Comparison::New).or(self.compared);
    }
}

/// Render one photo with what the user can do with it.
pub(crate) fn ui_item(
    ui: &egui::Ui,
    photos: &PhotoList,
    index: usize,
    rect: Rect,
    localization: &Localizer,
    actions: &mut GridActions,
) {
    let item = &photos.items[index];
    let new_badge = photos.new_badge(index, localization);
    let (mut response, badge) = ui_photo(ui, item, index, rect, new_badge, localization);
    let hints = photos.hint(index);
    let hints = hints.map_or_else(Vec::new, |hint| hint_texts(hint, localization));
    let hints: Vec<_> = hints.into_iter().map(|hint| hint.help).collect();
    for hint in &hints {
        response = response.on_hover_text_at_pointer(hint);
    }
    if response.clicked() {
        actions.clicked = Some(GridClick {
            photo: index,
            stack: None,
        });
    }
    if ui_large_button(ui, rect, ui.scope_id().with(index), localization) {
        actions.compared = Some(Comparison::Large(index));
    }
    let has_similar = photos.group_of(index).is_some();
    let (comparison, hint) = if item.is_duplicate() {
        (
            Comparison::Library(index),
            localization.text(MessageId::ImportCompareWithLibrary),
        )
    } else {
        // Also why it has this mark.
        let action = localization.text(MessageId::ImportCompareWithSimilarNew);
        let lines: Vec<_> = hints.into_iter().chain([action]).collect();
        (Comparison::New(index), lines.join("\n"))
    };
    if badge.is_some_and(|badge| ui_badge_button(ui, badge, index, &hint)) {
        actions.compared = Some(comparison);
    }
    response.context_menu(|ui| {
        if ui
            .button(localization.text(MessageId::ImportOpenLarge))
            .clicked()
        {
            actions.compared = Some(Comparison::Large(index));
        }
        let button =
            egui::Button::new(localization.text(MessageId::ImportCompareWithSimilarNewEllipsis));
        if has_similar && ui.add(button).clicked() {
            actions.compared = Some(Comparison::New(index));
        }
        if !item.is_duplicate() {
            return;
        }
        if ui
            .button(localization.text(MessageId::ImportCompareWithLibraryEllipsis))
            .clicked()
        {
            actions.compared = Some(Comparison::Library(index));
        }
        ui.separator();
        for choice in Choice::ALL {
            let is_chosen = item.choice() == choice;
            let can_replace = item.candidate.matches.iter().any(|found| found.can_replace);
            let is_enabled = choice != Choice::Replace || can_replace;
            let button = egui::Button::selectable(is_chosen, choice.name(localization));
            if ui.add_enabled(is_enabled, button).clicked() {
                actions.chosen = Some((index, choice));
            }
        }
    });
}

/// What the user wants to see instead of the grid: one photo large, or what to compare it with.
#[derive(Clone, Copy)]
pub(crate) enum Comparison {
    Library(usize),
    /// Similar new photos.
    New(usize),
    Large(usize),
}

/// Render a button on top of a photo to open it large, while the pointer is over the `cell`. Returns
/// whether it was clicked. `of` is the cell, because an open stack shows a photo twice.
pub(crate) fn ui_large_button(
    ui: &egui::Ui,
    cell: Rect,
    of: egui::Id,
    localization: &Localizer,
) -> bool {
    // Next to the mark, because the hint with the name of the file covers what is below the pointer.
    let rect = Rect::from_min_size(
        mark_area(cell).right_top() + vec2(5.0, 0.0),
        vec2(26.0, 26.0),
    );
    let id = of.with("large");
    let response = ui.interact(rect, id, Sense::click());
    let hint = localization.text(MessageId::ImportOpenLargeHint);
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &hint));
    if ui.rect_contains_pointer(cell) || response.has_focus() {
        let painter = ui.painter_at(cell);
        let strength = if response.hovered() { 230 } else { 160 };
        painter.rect_filled(rect, 4.0, Color32::from_black_alpha(strength));
        painter.text(
            rect.center(),
            Align2::CENTER_CENTER,
            "🔍",
            FontId::proportional(16.0),
            Color32::WHITE,
        );
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.on_hover_text(hint).clicked()
}

/// Let the user click the badge of a photo to compare, which is on top of the photo.
fn ui_badge_button(ui: &egui::Ui, badge: Rect, index: usize, hint: &str) -> bool {
    let id = ui.scope_id().with((index, "badge"));
    let response = ui.interact(badge, id, Sense::click());
    if response.hovered() {
        let stroke = egui::Stroke::new(1.0, Color32::WHITE);
        let painter = ui.painter_at(badge.expand(1.0));
        painter.rect_stroke(badge, 3.0, stroke, egui::StrokeKind::Outside);
    }
    let response = response.on_hover_cursor(egui::CursorIcon::PointingHand);
    response.on_hover_text(hint).clicked()
}

/// Render one photo of the grid. Also returns where it says that the library may have it, or
/// `new_badge`.
fn ui_photo(
    ui: &egui::Ui,
    item: &Item,
    index: usize,
    rect: Rect,
    new_badge: Option<(String, Color32)>,
    localization: &Localizer,
) -> (egui::Response, Option<Rect>) {
    let name = item.candidate.name();
    let response = ui.interact(rect, ui.scope_id().with(index), Sense::click());
    let is_selected = item.is_selected;
    response.widget_info(|| {
        let kind = egui::Role::CheckBox;
        egui::WidgetInfo::selected(kind, true, is_selected, &name)
    });
    let mark = if is_selected { Mark::All } else { Mark::None };
    let area = paint_item(
        ui,
        item,
        ui.scope_id().with(index),
        rect,
        mark,
        localization,
    );
    let painter = ui.painter_at(rect.expand(1.0));
    let weak = ui.visuals().weak_text_color();
    let badge = if item.is_duplicate() {
        Some(item.duplicate_badge(localization))
    } else {
        let is_imported = item.candidate.is_imported == Some(true);
        let in_library = is_imported.then(|| {
            let args = MessageArgs::new().with("kind", "in-library");
            (
                localization.format(MessageId::ImportBadge, &args),
                Color32::WHITE,
            )
        });
        in_library.or(new_badge)
    };
    let badge = badge.map(|(text, color)| {
        let (corner, align) = (area.right_top(), Align2::RIGHT_TOP);
        paint_badge(&painter, corner, align, &text, color)
    });
    if item.candidate.companion.is_some() {
        paint_pair_badge(&painter, area);
    }
    let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - FOOTER), rect.max);
    let line = line.shrink2(vec2(8.0, 0.0));
    let font = FontId::proportional(12.0);
    ui.painter_at(line.intersect(ui.clip_rect())).text(
        line.left_center(),
        Align2::LEFT_CENTER,
        &name,
        font,
        weak,
    );
    let response = response.on_hover_ui_at_pointer(|ui| {
        for path in item.candidate.files() {
            ui.label(path.display().to_string());
        }
    });
    (response, badge)
}

/// How many photos of a cell are imported.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mark {
    None,
    Some,
    All,
}

/// The part of a cell above its name.
fn photo_area(rect: Rect) -> Rect {
    let area = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - FOOTER));
    area.shrink(4.0)
}

/// Where a cell shows whether the photo is imported.
pub(crate) fn mark_area(rect: Rect) -> Rect {
    Rect::from_min_size(photo_area(rect).min + vec2(4.0, 4.0), vec2(18.0, 18.0))
}

/// Paint a cell without its name. Returns where the photo is.
pub(crate) fn paint_item(
    ui: &egui::Ui,
    item: &Item,
    id: egui::Id,
    rect: Rect,
    mark: Mark,
    localization: &Localizer,
) -> Rect {
    let is_selected = mark != Mark::None;
    let visuals = ui.visuals();
    let painter = ui.painter_at(rect.expand(1.0));
    let highlight = visuals.selection.bg_fill;
    painter.rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
    let area = photo_area(rect);
    let weak = visuals.weak_text_color();
    if let Some(texture) = &item.texture {
        let tint = if is_selected {
            Color32::WHITE
        } else {
            UNSELECTED
        };
        paint_texture(&painter, texture, area, tint);
    }
    if item.candidate.format.is_video() {
        paint_video(&painter, area, weak);
    } else if item.texture.is_none() {
        match &item.failure {
            Some(ThumbnailFailure::MissingCodec(missing)) => {
                let hover = id.with("missing_codec");
                paint_missing_codec_localized(
                    ui,
                    &painter,
                    area,
                    weak,
                    hover,
                    missing,
                    localization,
                );
            }
            Some(ThumbnailFailure::Failed) => paint_no_preview_text(
                &painter,
                area,
                weak,
                &localization.text(MessageId::LibraryNoPreview),
            ),
            None => {}
        }
    }

    let position = mark_area(rect);
    let (fill, border) = if is_selected {
        (highlight, highlight)
    } else {
        (Color32::from_black_alpha(150), Color32::from_gray(200))
    };
    let stroke = egui::Stroke::new(1.5, border);
    painter.rect(position, 3.0, fill, stroke, egui::StrokeKind::Inside);
    if is_selected {
        let color = visuals.selection.stroke.color;
        let line = |points| painter.line_segment(points, egui::Stroke::new(2.0, color));
        let points: &[(f32, f32)] = match mark {
            Mark::All => &[(4.0, 9.5), (7.5, 13.0), (14.0, 5.5)],
            _ => &[(4.5, 9.0), (13.5, 9.0)],
        };
        for pair in points.windows(2) {
            line([pair[0], pair[1]].map(|(x, y)| position.min + vec2(x, y)));
        }
        let stroke = egui::Stroke::new(2.0, highlight);
        painter.rect_stroke(rect, 4.0, stroke, egui::StrokeKind::Inside);
    }
    area
}

/// Render a folder field with a registered hint and the active catalog.
pub(crate) fn ui_folder_field_localized(
    ui: &mut egui::Ui,
    path: &mut String,
    hint: MessageId,
    localization: &Localizer,
) -> bool {
    let hint = localization.text(hint);
    ui_folder_field_text(ui, path, &hint, localization)
}

fn ui_folder_field_text(
    ui: &mut egui::Ui,
    path: &mut String,
    hint: &str,
    localization: &Localizer,
) -> bool {
    ui.horizontal(|ui| {
        let field = ui.add(
            egui::TextEdit::singleline(path)
                .hint_text(hint)
                .desired_width(ui.available_width() - 80.0),
        );
        if ui
            .button(localization.text(MessageId::ImportChoose))
            .clicked()
        {
            let mut dialog = rfd::FileDialog::new();
            if Path::new(path).is_dir() {
                dialog = dialog.set_directory(&*path);
            }
            if let Some(folder) = dialog.pick_folder() {
                *path = folder.display().to_string();
            }
        }
        field.has_focus()
    })
    .inner
}

impl ImportSettings {
    /// Render all choices, for the settings.
    pub(crate) fn ui(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.toggle(
            &mut self.include_subfolders,
            localization.text(MessageId::ImportIncludeSubfolders),
        );
        ui.toggle(
            &mut self.only_new,
            localization.text(MessageId::ImportOnlyShowNewPhotos),
        );
        self.ui_pairs(ui, localization);
        self.ui_videos(ui, localization);
        self.ui_similar(ui, localization);
        ui.add_space(4.0);
        ui.label(localization.text(MessageId::SettingsFiles));
        self.ui_files(ui, false, localization);
        self.ui_eject(ui, localization);
    }

    fn ui_eject(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.toggle(
            &mut self.ejects_card,
            localization.text(MessageId::ImportEjectCard),
        )
        .on_hover_text(localization.text(MessageId::ImportEjectCardHint));
    }

    fn ui_pairs(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.toggle(
            &mut self.combines_pairs,
            localization.text(MessageId::ImportCombineRawJpeg),
        )
        .on_hover_text(localization.text(MessageId::ImportCombineRawJpegHint));
    }

    fn ui_videos(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.toggle(
            &mut self.includes_videos,
            localization.text(MessageId::ImportIncludeVideos),
        )
        .on_hover_text(localization.text(MessageId::ImportIncludeVideosHint));
    }

    fn ui_similar(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        ui.toggle(
            &mut self.finds_similar,
            localization.text(MessageId::ImportLookForSimilar),
        )
        .on_hover_text(localization.text(MessageId::ImportFindSimilarHint));
        ui.toggle(
            &mut self.finds_faces,
            localization.text(MessageId::ImportFindFaces),
        )
        .on_hover_text(localization.text(MessageId::ImportFindFacesHint));
    }

    fn ui_files(&mut self, ui: &mut egui::Ui, is_camera: bool, localization: &Localizer) {
        let settings = self;
        let copies_files = settings.copies_files || is_camera;
        ui.add_enabled_ui(!is_camera, |ui| {
            let button = ui.radio(
                !copies_files,
                localization.text(MessageId::ImportLeaveFiles),
            );
            let button = button
                .on_disabled_hover_text(localization.text(MessageId::ImportCameraCopyDisabledHint));
            if button.clicked() {
                settings.copies_files = false;
            }
        });
        for (removes_source, name, hint) in [
            (
                false,
                MessageId::ImportCopyToFolder,
                MessageId::ImportSourceStays,
            ),
            (
                true,
                MessageId::ImportMoveToFolder,
                MessageId::ImportMoveHint,
            ),
        ] {
            let is_chosen = copies_files && settings.removes_source == removes_source;
            if ui
                .radio(is_chosen, localization.text(name))
                .on_hover_text(localization.text(hint))
                .clicked()
            {
                settings.removes_source = removes_source;
                // Cameras do not change the choice for folders.
                settings.copies_files |= !is_camera;
            }
        }
        ui.add_enabled_ui(copies_files, |ui| {
            ui_folder_field_localized(
                ui,
                &mut settings.destination,
                MessageId::ImportDestinationFolder,
                localization,
            );
            ui.toggle(
                &mut settings.by_date,
                localization.text(MessageId::ImportByDate),
            );
        });
    }
}

impl LumenarkApp {
    /// Let the user choose what to import. `folder` is the suggested virtual folder.
    pub(crate) fn open_import_view(&mut self, ctx: &egui::Context, folder: Option<FolderId>) {
        self.open_import_view_with(ctx, folder, None, None);
    }

    /// Open the import view with a source that is already chosen: `source` is a folder, `files`
    /// are single files dropped from a file browser. `folder` is the suggested virtual folder.
    pub(crate) fn open_import_view_with(
        &mut self,
        ctx: &egui::Context,
        folder: Option<FolderId>,
        source: Option<PathBuf>,
        files: Option<Vec<PathBuf>>,
    ) {
        if self.import.is_running() {
            self.show_message(MessageId::ImportWaitFinished, &MessageArgs::new());
            return;
        }
        if self.settings.import.destination.is_empty()
            && let Some(folders) = directories::UserDirs::new()
            && let Some(pictures) = folders.picture_dir()
        {
            let suggestion = pictures.join("Lumenark");
            self.settings.import.destination = suggestion.display().to_string();
        }
        self.finish_descriptions(&[]);
        // That a card can be removed is only true for the one of the last import.
        self.forget_message(MessageId::ImportSummaryWithCard);
        // Devices are only interesting for a folder, not for dropped files. Whether dropped files
        // are on a card is checked once, not in every frame.
        let searches_devices = files.is_none();
        let is_camera = files
            .as_ref()
            .is_some_and(|files| files.iter().any(|path| is_on_camera(path)));
        self.import.view = Some(ImportView {
            library_folder: FolderChoice::new(folder),
            source: source.map_or_else(String::new, |path| path.display().to_string()),
            files,
            is_camera,
            ..Default::default()
        });
        if searches_devices {
            self.search_devices(ctx);
        }
    }

    fn search_devices(&mut self, ctx: &egui::Context) {
        self.tasks
            .run(ctx, || Ok(find_devices()), TaskResult::Devices);
    }

    pub(crate) fn show_source_cards(
        &mut self,
        result: Result<(Vec<PathBuf>, ImportSource), TaskError>,
    ) {
        if let (Some(view), Ok((cards, source))) = (&mut self.import.view, result) {
            view.show_cards(&source, cards);
        }
    }

    pub(crate) fn show_devices(&mut self, result: Result<Vec<ImportSource>, TaskError>) {
        if let Some(view) = &mut self.import.view {
            view.devices = Some(result.unwrap_or_default());
        }
    }

    /// Render the view instead of the Library.
    pub(crate) fn ui_import_view(&mut self, ui: &mut egui::Ui) {
        let Some(view) = &mut self.import.view else {
            return;
        };
        let ctx = ui.ctx().clone();
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let settings = &mut self.settings.import;
        let folders = Rc::clone(&self.library.folders);
        view.read_updates(&ctx, settings.only_new, localization);
        view.project_files.update(
            &self.library.library,
            self.catalog.as_ref(),
            view.library_folder.folder,
            |project| settings.for_project(project),
        );
        if let Some(error) = &mut view.error {
            error.reload(localization);
        }

        let (mut is_typing, mut starts, mut closes) = (false, false, false);
        egui::Panel::right("import_choices")
            .default_size(320.0)
            .size_range(260.0..=520.0)
            .show(ui, |ui| {
                egui::Panel::bottom("import_buttons").show(ui, |ui| {
                    ui.add_space(6.0);
                    let missing = view.missing_choice(settings);
                    let button = egui::Button::new(view.photos.import_text(localization));
                    let size = [ui.available_width(), 28.0];
                    let button = ui
                        .add_enabled_ui(missing.is_none(), |ui| ui.add_sized(size, button))
                        .inner;
                    let missing_text = missing.map(|id| localization.text(id)).unwrap_or_default();
                    starts = button.on_disabled_hover_text(missing_text).clicked();
                    let size = [ui.available_width(), 24.0];
                    closes = ui
                        .add_sized(
                            size,
                            egui::Button::new(localization.text(MessageId::DialogCancel)),
                        )
                        .on_hover_text(localization.text(MessageId::ImportBackToLibraryHint))
                        .clicked();
                    ui.add_space(4.0);
                });
                egui::ScrollArea::vertical()
                    .auto_shrink(false)
                    .show(ui, |ui| {
                        ui.add_space(6.0);
                        ui.heading(localization.text(MessageId::SettingsImportPhotos));
                        ui.add_space(6.0);
                        is_typing = view.ui_source(ui, settings, localization);
                        ui.separator();
                        view.ui_files(ui, settings, localization);
                        ui.separator();
                        view.ui_library_folder(ui, &folders, localization);
                        ui.separator();
                        let presets = (&self.preset_store, &mut self.import_presets);
                        let templates = self.library.library.custom_templates();
                        (view.new_photos).ui_localized(
                            ui,
                            presets.0,
                            presets.1,
                            templates,
                            false,
                            localization,
                        );
                        if !view.photos.items.is_empty()
                            && let Some(error) = &view.error
                        {
                            ui.add_space(4.0);
                            ui.colored_label(ui.visuals().error_fg_color, error.text());
                        }
                    });
            });
        match view.shown() {
            Shown::Library => self.ui_import_review(ui),
            Shown::New => self.ui_new_review(ui),
            Shown::Large => self.ui_import_large(ui),
            Shown::Grid => {
                let cell_width = &mut self.library.cell_width;
                let mut compared = None;
                egui::Panel::top("import_filter").show(ui, |ui| {
                    ui.add_space(4.0);
                    compared = view.ui_filter(ui, settings, cell_width, localization);
                    ui.add_space(4.0);
                });
                let central = egui::CentralPanel::default();
                let clicked = central.show(ui, |ui| view.ui_grid(ui, *cell_width, localization));
                if let Some(comparison) = compared.or(clicked.inner) {
                    view.open(comparison, self.catalog.as_ref());
                }
            }
        }
        let Some(view) = &mut self.import.view else {
            return;
        };

        if std::mem::take(&mut view.searches) {
            view.search_again();
            self.search_devices(&ctx);
        }
        if !is_typing {
            self.scan_source(&ctx);
        }
        if starts {
            self.start_import(&ctx);
        } else if closes {
            self.import.view = None;
        }
    }

    /// List the photos of the source if the user chose another one.
    fn scan_source(&mut self, ctx: &egui::Context) {
        let localization = Arc::clone(&self.localization);
        let (Some(catalog), Some(view)) = (&self.catalog, &mut self.import.view) else {
            return;
        };
        let source = view.chosen_source(&self.settings.import);
        let finds_faces = self.settings.import.finds_faces;
        if source == view.scanned {
            // A new scan would forget what the user decided.
            if let Some(scan) = &view.scan {
                scan.set_finds_faces(finds_faces);
            }
            view.photos.hides_faces = !finds_faces;
            return;
        }
        view.scanned.clone_from(&source);
        view.photos = PhotoList::default();
        (view.review, view.new_review) = (None, None);
        (view.large, view.copies) = (None, Copies::default());
        view.file_sizes = FileSizes::default();
        (view.error, view.is_searching) = (None, false);
        (view.unsupported, view.failed) = (0, Vec::new());
        view.left_out.clear();
        view.cards = None;
        (view.without_hash, view.looks) = (0, HashMap::new());
        let previous = view.scan.take();
        let Some(options) = source else {
            return;
        };
        if let ImportSource::Folder(folder) = &options.source
            && !folder.is_dir()
        {
            let path = folder.display().to_string();
            let args = MessageArgs::new().with("path", path.as_str());
            view.error = Some(StatusMessage::localized(
                localization.as_ref(),
                MessageId::ImportFolderMissing,
                &args,
                true,
            ));
            return;
        }
        // Asking about a drive can be slow.
        let source = options.source.clone();
        let find = move || Ok((cards_of(&source), source));
        self.tasks.run(ctx, find, TaskResult::SourceCards);
        view.is_searching = true;
        let renderer = Arc::clone(&self.renderer);
        let on_change = {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        };
        let scan = ImportScan::start(catalog, renderer, options, previous, on_change);
        scan.set_finds_faces(finds_faces);
        view.photos.hides_faces = !finds_faces;
        view.scan = Some(scan);
    }

    fn start_import(&mut self, ctx: &egui::Context) {
        let localization = Arc::clone(&self.localization);
        let (Some(catalog), Some(view)) = (&self.catalog, &mut self.import.view) else {
            return;
        };
        let settings = view.project_files.choice(&self.settings.import);
        // What the list shows, even if the user is typing another folder.
        let Some(scanned) = view.scanned.clone() else {
            return;
        };
        let selection: HashSet<PathBuf> = view
            .photos
            .selected()
            .flat_map(ImportCandidate::files)
            .cloned()
            .collect();
        let adjustments = match view.new_photos.adjustments(&self.preset_store) {
            Ok(adjustments) => adjustments,
            Err(e) => {
                view.error = Some(import_service_error(
                    localization.as_ref(),
                    MessageId::TechnicalDetails,
                    &e,
                ));
                return;
            }
        };
        let visible = view.photos.visible.iter();
        let duplicates = visible.filter_map(|index| {
            let item = &view.photos.items[*index];
            let action = item.resolution.clone().filter(|_| item.is_selected)?;
            Some((item.candidate.path.clone(), action))
        });
        let mut duplicates: HashMap<_, _> = duplicates.collect();
        let comparison = ImportComparison {
            perceptual_hashes: view.looks.clone(),
            kept_with: view.photos.kept_with(&duplicates),
            kept_together: view.photos.kept_together(),
        };
        for path in view.photos.kept_identical() {
            duplicates.entry(path).or_insert(DuplicateAction::KeepBoth);
        }
        let copies_files = settings.copies_files || view.is_on_camera();
        let path = PathBuf::from(settings.destination.trim());
        if copies_files && let Err(e) = project_files::prepare(Some(catalog), &path) {
            view.error = Some(import_service_error(
                localization.as_ref(),
                MessageId::TechnicalDetails,
                &e,
            ));
            return;
        }
        let destination = Destination {
            project_folder: view.project_files.folder_around(&path),
            path,
            by_date: settings.by_date,
            remove_source: settings.removes_source,
            eject_source: view.ejects_card(&self.settings.import),
        };
        let options = ImportOptions {
            source: scanned.source,
            include_subfolders: scanned.include_subfolders,
            selection: Some(selection),
            destination: copies_files.then_some(destination),
            folder: view.library_folder.folder,
            new_folder: view.library_folder.new_name(),
            recreate_folders: view.recreates_folders,
            template: self.settings.description_template.clone(),
            combines_pairs: scanned.combines_pairs,
            adjustments,
            keywords: view.new_photos.keywords(),
            custom_template: view.new_photos.custom_template,
            duplicates,
            comparison,
        };
        match ImportJobStore::next_to(catalog.path()).create(&options) {
            Ok(job) => {
                let scan = view.scan.take();
                self.import.view = None;
                self.run_import_job(ctx, job.id, scan);
            }
            Err(e) => {
                view.error = Some(import_service_error(
                    localization.as_ref(),
                    MessageId::TechnicalDetails,
                    &e,
                ));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn list(photos: &[(&str, ImageFormat, Option<bool>)]) -> PhotoList {
        let candidates = photos
            .iter()
            .map(|&(name, format, is_imported)| ImportCandidate {
                path: Path::new("/card").join(name),
                companion: None,
                format,
                is_imported,
                matches: Vec::new(),
            });
        PhotoList::new(candidates.collect(), false)
    }

    fn selected(list: &PhotoList) -> Vec<String> {
        list.selected().map(ImportCandidate::name).collect()
    }

    fn german_localizer() -> Localizer {
        use crate::localization::{
            CatalogEntry, CatalogMetadata, CatalogRegistry, Direction, Origin, Review, Technical,
            app_catalog_registry, app_message_registry,
        };

        let mut entries = app_catalog_registry().unwrap().entries().to_vec();
        let source = r#"# lumenark: tag = de
# lumenark: autonym = Deutsch
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

import-folder-missing = Fehlender Ordner: { $path }
"#;
        entries.push(CatalogEntry {
            metadata: CatalogMetadata {
                tag: "de".to_string(),
                autonym: "Deutsch".to_string(),
                script: "Latn".to_string(),
                variant: None,
                direction: Direction::Ltr,
                origin: Origin::AiAssisted,
                review: Review::Unreviewed,
                technical: Technical::Validated,
            },
            aliases: &[],
            source: source.as_bytes().into(),
        });
        let registry = CatalogRegistry::new(entries).unwrap();
        Localizer::load(&registry, app_message_registry(), &["de"])
    }

    #[test]
    fn test_only_cards_that_are_not_needed_can_be_ejected() {
        let mut view = ImportView {
            source: "/media/card/DCIM".into(),
            ..Default::default()
        };
        let mut settings = ImportSettings {
            destination: "/home/photos".into(),
            ..Default::default()
        };
        assert!(!view.can_eject(&settings), "a folder on disk");
        view.cards = Some(vec!["/media/card".into()]);
        assert!(!view.can_eject(&settings), "the photos stay on the card");
        settings.copies_files = true;
        assert!(view.can_eject(&settings));
        settings.copies_files = false;
        view.is_camera = true;
        assert!(view.can_eject(&settings), "they are always copied");
        settings.destination = "/media/card/library".into();
        assert!(!view.can_eject(&settings), "the library would be gone");
    }

    #[test]
    fn test_hints_about_faces_need_no_other_scan() {
        let view = ImportView {
            source: "/media/card/DCIM".into(),
            checked_source: "/media/card/DCIM".into(),
            ..Default::default()
        };
        let mut settings = ImportSettings::default();
        let source = view.chosen_source(&settings);
        assert!(source.is_some());
        settings.finds_faces = !settings.finds_faces;
        assert_eq!(view.chosen_source(&settings), source, "choices are lost");
    }

    #[test]
    fn test_cards_are_looked_for_again() {
        let mut view = ImportView {
            source: "/media/card/DCIM".into(),
            checked_source: "/media/card/DCIM".into(),
            is_camera: true,
            ..Default::default()
        };
        let settings = ImportSettings {
            ejects_card: true,
            destination: "/home/photos".into(),
            ..Default::default()
        };
        // An import that starts before they are found does not ignore the choice.
        assert!(view.ejects_card(&settings));
        view.scanned = view.chosen_source(&settings);
        let source = ImportSource::Folder("/media/card/DCIM".into());
        view.show_cards(
            &ImportSource::Folder("/media/old/DCIM".into()),
            vec!["/media/old".into()],
        );
        assert_eq!(view.cards, None, "the user chose another source meanwhile");
        view.show_cards(&source, Vec::new());
        assert!(!view.ejects_card(&settings), "it is not inserted");

        view.search_again();
        assert!(view.checked_source != view.source && view.scanned.is_none());
        view.scanned = view.chosen_source(&settings);
        view.show_cards(&source, vec!["/media/card".into()]);
        assert!(view.can_eject(&settings) && view.ejects_card(&settings));
    }

    #[test]
    fn test_only_visible_photos_are_selected_and_imported() {
        let (jpeg, raw) = (ImageFormat::Jpeg, ImageFormat::Cr3);
        let mut list = list(&[
            ("1.cr3", raw, Some(false)),
            ("1.jpg", jpeg, Some(true)),
            ("2.cr3", raw, None),
            ("2.jpg", jpeg, Some(false)),
        ]);
        assert_eq!(selected(&list).len(), 4);
        assert_eq!((list.formats.len(), list.unchecked()), (2, 1));
        assert_eq!(
            list.import_text(&Localizer::bootstrap()),
            "Import 3 photos, skip 1"
        );

        // Photos count as new until they were compared.
        list.only_new = true;
        list.apply_filter();
        assert_eq!(selected(&list), ["1.cr3", "2.cr3", "2.jpg"]);
        list.format = Some(raw);
        list.apply_filter();
        list.select_visible(false);
        assert!(selected(&list).is_empty());
        list.click(2, false);
        assert_eq!(selected(&list), ["2.cr3"]);

        // What was hidden did not change.
        (list.only_new, list.format) = (false, None);
        list.apply_filter();
        assert_eq!(selected(&list), ["1.jpg", "2.cr3", "2.jpg"]);
    }

    #[test]
    fn test_ranges_get_the_state_of_the_first_photo() {
        let names = ["a", "b", "c", "d"].map(|name| (name, ImageFormat::Png, None));
        let mut list = list(&names);
        assert!(list.formats.is_empty());
        list.click(1, false);
        list.click(3, true);
        assert_eq!(selected(&list), ["a"]);
        list.click(1, false);
        list.click(2, true);
        assert_eq!(selected(&list), ["a", "b", "c"]);
    }

    #[test]
    fn import_button_uses_complete_plural_and_presence_selects() {
        let localization = Localizer::bootstrap();
        let format = |photos: usize, videos: usize, skipped: usize, files_kind: &str| {
            let args = MessageArgs::new()
                .with("photos", photos)
                .with("videos", videos)
                .with("skipped", skipped)
                .with("files-kind", files_kind)
                .with("skipped-kind", import_presence(skipped));
            localization.format(MessageId::ImportButton, &args)
        };
        assert_eq!(format(1, 0, 0, "photos"), "Import 1 photo");
        assert_eq!(format(0, 2, 0, "videos"), "Import 2 videos");
        assert_eq!(
            format(2, 1, 2, "both"),
            "Import 2 photos and 1 video, skip 2"
        );
    }

    #[test]
    fn cached_error_owns_arguments_and_rerenders_after_language_change() {
        let english = Localizer::bootstrap();
        let german = german_localizer();
        let path = String::from("/card");
        let args = MessageArgs::new().with("path", path.as_str());
        let mut status =
            StatusMessage::localized(&english, MessageId::ImportFolderMissing, &args, true);
        drop(args);
        drop(path);
        assert_eq!(status.text(), "This folder does not exist: /card");

        status.reload(&german);
        assert_eq!(status.text(), "Fehlender Ordner: /card");
    }

    #[test]
    fn service_and_task_errors_keep_raw_fallback_and_map_structured_variants() {
        let localization = Localizer::bootstrap();
        // Cancelled is now mapped; its English stays byte-identical ("Cancelled").
        let (id, _) = crate::app::service_error_message(
            MessageId::TechnicalDetails,
            &ServiceError::Cancelled,
        );
        assert_eq!(id, MessageId::ErrorCancelled);
        let mapped = import_service_error(
            &localization,
            MessageId::TechnicalDetails,
            &ServiceError::Cancelled,
        );
        assert_eq!(mapped.text(), "Cancelled");

        // A deferred transparent wrapper keeps the raw fallback byte-for-byte.
        let raw = import_service_error(
            &localization,
            MessageId::TechnicalDetails,
            &ServiceError::Io(std::io::Error::other("disk failure")),
        );
        assert_eq!(raw.text(), "disk failure");

        let structured = import_service_error(
            &localization,
            MessageId::TechnicalDetails,
            &ServiceError::PhotoMissing,
        );
        assert_eq!(
            structured.text(),
            "The photo is missing, or its drive is not connected"
        );

        let mapped_task: TaskError = Box::new(ServiceError::Cancelled);
        let (id, _) =
            crate::app::task_error_message(MessageId::TechnicalDetails, mapped_task.as_ref());
        assert_eq!(id, MessageId::ErrorCancelled);
        let mapped = import_task_error(
            &localization,
            MessageId::TechnicalDetails,
            mapped_task.as_ref(),
        );
        assert_eq!(mapped.text(), "Cancelled");

        let raw_task: TaskError = Box::new(ServiceError::Io(std::io::Error::other("disk failure")));
        let raw = import_task_error(
            &localization,
            MessageId::TechnicalDetails,
            raw_task.as_ref(),
        );
        assert_eq!(raw.text(), "disk failure");

        let structured_task: TaskError = Box::new(ServiceError::PhotoMissing);
        let structured = import_task_error(
            &localization,
            MessageId::TechnicalDetails,
            structured_task.as_ref(),
        );
        assert_eq!(
            structured.text(),
            "The photo is missing, or its drive is not connected"
        );
    }
}
