//! One photo of the import view as large as possible, to decide whether to import it. It replaces the
//! grid while it is open. [`crate::import::group_review`] compares similar photos instead.
//!
//! A photo on a camera has no file on disk. The scan copies it into a temporary folder first.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::egui::{self, Color32, Key, Modifiers};
use lumenark_catalog::Catalog;
use lumenark_services::{CameraCopy, Candidate, ImageSession};

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::backup_window::size_text;
use crate::import::duplicates::{
    Choice, LocalizedPlaceholder, Review, Side, StripCell, file_size, ui_choice,
    ui_compared_side_localized, ui_strip,
};
use crate::import::group_review::{NewReview, with_key};
use crate::import::stacks::Cell;
use crate::import::view::{Comparison, ImportView, Item, PhotoList};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::tasks::TaskError;

/// How many photos of a camera are kept on disk: two to compare, and some around them.
const MAX_COPIES: usize = 5;

/// What to read to show a photo large.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum LargeFile {
    Ready(PathBuf),
    /// It is still on its way from the camera.
    Copying,
    /// Only its small preview can be shown, because the camera did not send it, or it is a video.
    Missing,
}

/// Temporary copies of photos on a camera, by their position in the list. The one that was needed last is
/// at the end. `None` if the camera did not send it.
#[derive(Default)]
pub(crate) struct Copies {
    photos: Vec<(usize, Option<CameraCopy>)>,
    /// What the scan should copy next.
    requested: Vec<usize>,
    /// Whether the camera does not send anything any more.
    has_ended: bool,
}

impl Copies {
    pub fn add(&mut self, index: usize, copy: Option<CameraCopy>) {
        // A second copy of the same photo would only be loaded again.
        if !self.contains(index) {
            self.photos.push((index, copy));
            let surplus = self.photos.len().saturating_sub(MAX_COPIES);
            self.photos.drain(..surplus);
        }
    }

    fn contains(&self, index: usize) -> bool {
        self.photos.iter().any(|(of, _)| *of == index)
    }

    /// Keep these photos for longer than others, the first one longest. Returns those that are missing.
    fn need(&mut self, wanted: &[usize]) -> Vec<usize> {
        // The sort is stable, so the others stay in their order.
        self.photos.sort_by_key(|(of, _)| {
            let position = wanted.iter().position(|index| index == of);
            position.map_or(0, |position| wanted.len() - position)
        });
        let missing = wanted.iter().copied();
        missing.filter(|index| !self.contains(*index)).collect()
    }

    fn file(&self, index: usize) -> LargeFile {
        match self.photos.iter().find(|(of, _)| *of == index) {
            Some((_, Some(copy))) => LargeFile::Ready(copy.path().to_path_buf()),
            Some((_, None)) => LargeFile::Missing,
            None if self.has_ended => LargeFile::Missing,
            None => LargeFile::Copying,
        }
    }

    /// The camera was unplugged, for example. Photos that were copied before can still be shown.
    pub fn end(&mut self) {
        self.has_ended = true;
    }
}

/// The sizes of files, read on another thread because memory cards and network drives can be slow.
#[derive(Default)]
pub(crate) struct FileSizes {
    known: HashMap<PathBuf, Option<u64>>,
    running: Option<(PathBuf, Background<Option<u64>>)>,
}

impl FileSizes {
    /// `None` until it is known.
    fn get(&mut self, ctx: &egui::Context, path: &Path) -> Option<u64> {
        if let Some((of, work)) = &self.running
            && let Some(result) = work.result()
        {
            self.known.insert(of.clone(), result.ok().flatten());
            self.running = None;
        }
        if let Some(size) = self.known.get(path) {
            return *size;
        }
        if self.running.is_none() {
            let file = path.to_path_buf();
            let read = move || Ok::<_, TaskError>(file_size(&file));
            self.running = Some((path.to_path_buf(), Background::start(ctx, read)));
        }
        None
    }
}

/// What the import view shows in its middle.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Shown {
    /// A new photo next to one of the library.
    Library,
    /// New photos next to each other.
    New,
    Large,
    Grid,
}

impl ImportView {
    /// The file to show a photo large. [`Self::request_large`] gets those of a camera.
    pub fn large_file(&self, index: usize) -> LargeFile {
        let photo = &self.photos.items[index].candidate;
        if photo.format.is_video() {
            LargeFile::Missing
        } else if self.camera.is_some() {
            self.copies.file(index)
        } else {
            LargeFile::Ready(photo.path.clone())
        }
    }

    /// Get these photos from the camera, the most important one first.
    pub fn request_large(&mut self, mut wanted: Vec<usize>) {
        if self.camera.is_none() {
            return;
        }
        wanted.retain(|index| !self.photos.items[*index].candidate.format.is_video());
        wanted.truncate(MAX_COPIES);
        self.copies.requested = self.copies.need(&wanted);
        if let Some(scan) = &self.scan {
            scan.request_copies(self.copies.requested.clone());
        }
    }

    /// What to show in this frame.
    pub fn shown(&mut self) -> Shown {
        if self.review.is_some() {
            Shown::Library
        } else if self.new_review.is_some() {
            Shown::New
        } else if self.large.is_some() {
            Shown::Large
        } else {
            // Nothing large is shown, so the camera can send previews again.
            self.request_large(Vec::new());
            Shown::Grid
        }
    }

    /// Show something else instead of the grid. Comparing with the library needs the catalog.
    pub fn open(&mut self, comparison: Comparison, catalog: Option<&Catalog>) {
        match comparison {
            Comparison::Library(index) => {
                self.review = catalog.map(|catalog| Review::new(catalog, &self.photos, index));
            }
            Comparison::New(index) => {
                self.new_review = NewReview::new(&mut self.photos, index);
            }
            Comparison::Large(index) => self.large = Some(LargeView::new(index)),
        }
    }

    /// Follow what the user did in the large view. A comparison goes back to it.
    fn leave_large(
        &mut self,
        large: LargeView,
        stays: bool,
        comparison: Option<Comparison>,
        catalog: Option<&Catalog>,
    ) {
        self.large = stays.then_some(large);
        if let Some(comparison) = comparison {
            self.open(comparison, catalog);
        }
    }

    /// The size of the complete file, once it is there.
    pub fn large_size(&mut self, ctx: &egui::Context, index: usize) -> Option<u64> {
        match self.large_file(index) {
            LargeFile::Ready(path) => self.file_sizes.get(ctx, &path),
            _ => None,
        }
    }

    /// Go back one step. Returns whether there was one, or whether only the grid is left.
    pub fn go_back(&mut self) -> bool {
        // A comparison can come from the large view.
        self.review.take().is_some()
            || self.new_review.take().is_some()
            || self.large.take().is_some()
            || self.photos.close_stack()
    }

    /// What to say about a photo that is not shown large.
    pub fn large_note(&self, index: usize, localization: &Localizer) -> String {
        let id = match self.large_file(index) {
            _ if self.photos.items[index].candidate.format.is_video() => {
                MessageId::ImportLargeVideo
            }
            LargeFile::Ready(_) => MessageId::ImportLoading,
            LargeFile::Copying => MessageId::ImportLargeCopying,
            LargeFile::Missing => MessageId::ImportOnlySmallPreview,
        };
        localization.text(id)
    }
}

impl Item {
    /// Whether the user can decide about it. Not if the library uses this very file.
    fn can_choose(&self) -> bool {
        self.candidate.is_imported != Some(true) || self.is_duplicate()
    }
}

impl PhotoList {
    /// All photos in the order of the grid. Those of a stack follow each other.
    fn in_order(&self) -> Vec<usize> {
        let cells = self.stacks.cells.iter();
        let photos = cells.flat_map(|cell| match cell {
            Cell::Photo(index) => vec![*index],
            Cell::Stack(group) => self.members(*group),
        });
        photos.collect()
    }

    /// Import a photo or not, like the user wants it.
    fn choose_import(&mut self, index: usize, is_wanted: bool) {
        let item = &self.items[index];
        if !item.can_choose() {
            return;
        }
        if !item.is_same_content() {
            self.choose_single(index, is_wanted);
        } else if !is_wanted {
            self.choose(index, Choice::Skip, None);
        } else if item.is_skipped() {
            // Otherwise, the import would skip it. An earlier choice to replace a photo stays.
            self.choose(index, Choice::KeepBoth, None);
        }
    }
}

/// What the user does in a frame.
#[derive(Default)]
struct Actions {
    /// Whether to import the photo.
    decision: Option<bool>,
    next: Option<usize>,
    compares: Option<Comparison>,
    closes: bool,
}

/// The photo that the user looks at.
pub(crate) struct LargeView {
    shown: usize,
    side: Side,
    /// Whether the strip must show the photo.
    scrolls: bool,
}

impl LargeView {
    pub fn new(index: usize) -> Self {
        Self {
            shown: index,
            side: Side::new(),
            scrolls: true,
        }
    }

    fn show(&mut self, photos: &PhotoList, index: usize) {
        // The same part of all photos of a group is interesting, like a face.
        let group = photos.group_of(index);
        if group.is_none() || group != photos.group_of(self.shown) {
            self.side.canvas.reset_view();
        }
        (self.shown, self.scrolls) = (index, true);
    }

    /// Follow a decision, and go on to the next photo. Returns whether there is still one to show.
    fn decide(&mut self, photos: &mut PhotoList, is_wanted: bool) -> bool {
        let [previous, next] = around(&photos.in_order(), self.shown);
        photos.choose_import(self.shown, is_wanted);
        // A filter can hide the photo now.
        let order = photos.in_order();
        let candidates = [next, Some(self.shown), previous];
        let next = (candidates.into_iter().flatten()).find(|index| order.contains(index));
        if let Some(next) = next.filter(|next| *next != self.shown) {
            self.show(photos, next);
        }
        next.is_some()
    }
}

/// The photos before and after this one.
fn around(order: &[usize], shown: usize) -> [Option<usize>; 2] {
    let position = order.iter().position(|index| *index == shown);
    let previous = position.and_then(|position| order.get(position.checked_sub(1)?));
    let next = position.and_then(|position| order.get(position + 1));
    [previous.copied(), next.copied()]
}

impl LumenarkApp {
    /// Render the photo instead of the grid of the import view.
    pub(crate) fn ui_import_large(&mut self, ui: &mut egui::Ui) {
        let Some(mut view) = self.import.view.take() else {
            return;
        };
        if let Some(mut large) = view.large.take() {
            let (stays, compares) = self.ui_large_photo(ui, &mut view, &mut large);
            if !stays || compares.is_some() {
                self.compare_preview.invalidate();
                self.next_photos.clear();
            }
            view.leave_large(large, stays, compares, self.catalog.as_ref());
        }
        self.import.view = Some(view);
    }

    /// Returns whether it stays open.
    fn ui_large_photo(
        &mut self,
        ui: &mut egui::Ui,
        view: &mut ImportView,
        large: &mut LargeView,
    ) -> (bool, Option<Comparison>) {
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let order = view.photos.in_order();
        if !order.contains(&large.shown) {
            return (false, None);
        }
        let mut actions = Actions::default();
        let size = view.large_size(ui.ctx(), large.shown);
        egui::Panel::top("import_large_top").show(ui, |ui| {
            ui.add_space(4.0);
            ui_top(ui, view, large, &order, size, localization, &mut actions);
            ui.add_space(4.0);
        });
        egui::Panel::bottom("import_large_bottom").show(ui, |ui| {
            ui.add_space(6.0);
            ui_decisions(ui, &view.photos, large.shown, localization, &mut actions);
            ui.add_space(6.0);
            let badge = |index: usize| cell(view.photos.is_added(index), localization);
            let scrolls = std::mem::take(&mut large.scrolls);
            let id = "import_large_photos";
            let (clicked, shown) =
                ui_strip(ui, id, &view.photos, &order, large.shown, scrolls, badge);
            view.request_thumbnails(&shown);
            actions.next = clicked.or(actions.next);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().show(ui, |ui| {
            self.ui_large_side(ui, view, large, &order);
        });
        if !ui.ctx().egui_wants_keyboard_input() {
            read_keys(ui.ctx(), &order, large.shown, &mut actions);
        }

        if let Some(is_wanted) = actions.decision {
            actions.closes |= !large.decide(&mut view.photos, is_wanted);
        } else if let Some(next) = actions.next.filter(|next| *next != large.shown) {
            large.show(&view.photos, next);
        }
        (!actions.closes, actions.compares)
    }

    fn ui_large_side(
        &mut self,
        ui: &mut egui::Ui,
        view: &mut ImportView,
        large: &mut LargeView,
        order: &[usize],
    ) {
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let [previous, next] = around(order, large.shown);
        let wanted = [Some(large.shown), next, previous];
        view.request_large(wanted.into_iter().flatten().collect());
        match view.large_file(large.shown) {
            LargeFile::Ready(path) => {
                let source = (path, None);
                // Reading it twice would take longer.
                if self.next_photos.is_reading(&source.0) {
                    large.side.forget_others(&source);
                } else {
                    let start = |path| Background::start(ui.ctx(), self.loading_work(path));
                    (large.side).load_localized(&source, None, start, localization);
                }
            }
            LargeFile::Copying | LargeFile::Missing => large.side.forget_all(),
        }
        if let Some(open) = large.side.session().map(ImageSession::image_ref) {
            // Photos next to each other mostly come from the same camera.
            let size = [open.width, open.height];
            let around = [next, previous].into_iter().flatten();
            let candidates = around.filter_map(|index| match view.large_file(index) {
                LargeFile::Ready(path) => Some(Candidate { path, size }),
                _ => None,
            });
            let (path, candidates) = (open.path.clone(), candidates.collect::<Vec<_>>());
            self.read_ahead_of(ui.ctx(), &path, &candidates);
        }
        let item = &view.photos.items[large.shown];
        let placeholder = LocalizedPlaceholder {
            id: "import_large",
            title: item.candidate.name(),
            texture: item.texture.as_ref(),
            note: view.large_note(large.shown, localization),
        };
        let area = ui.available_rect_before_wrap();
        ui_compared_side_localized(
            ui,
            area,
            &mut large.side,
            &mut self.compare_preview,
            &self.renderer,
            &placeholder,
            localization,
        );
    }
}

/// What the strip says about a photo.
fn cell(is_added: bool, localization: &Localizer) -> StripCell {
    let (id, color) = if is_added {
        (MessageId::ImportLargeImport, Choice::KeepBoth.color())
    } else {
        (MessageId::ImportGroupSkip, Color32::WHITE)
    };
    StripCell::new(localization.text(id), color, is_added)
}

/// Render which photo it is, and buttons to go to others.
fn ui_top(
    ui: &mut egui::Ui,
    view: &ImportView,
    large: &LargeView,
    order: &[usize],
    size: Option<u64>,
    localization: &Localizer,
    actions: &mut Actions,
) {
    let index = large.shown;
    ui.horizontal(|ui| {
        let button = ui.button(localization.text(MessageId::ImportAllPhotos));
        let help = localization.text(MessageId::ImportBackToAllPhotosHint);
        actions.closes = button.on_hover_text(help).clicked();
        ui.separator();
        let [previous, next] = around(order, index);
        for (name, help, target) in [
            ("⏴", MessageId::ImportPreviousPhotoHint, previous),
            ("⏵", MessageId::ImportNextPhotoHint, next),
        ] {
            let button = ui.add_enabled(target.is_some(), egui::Button::new(name));
            if button.on_hover_text(localization.text(help)).clicked() {
                actions.next = target;
            }
        }
        let position = order.iter().position(|other| *other == index);
        let args = MessageArgs::new()
            .with("done", position.unwrap_or(0) + 1)
            .with("total", order.len());
        ui.label(localization.format(MessageId::ImportProgress, &args));
        let item = &view.photos.items[index];
        for (is_possible, text, comparison) in [
            (
                view.photos.group_of(index).is_some(),
                MessageId::ImportCompareWithSimilarNewEllipsis,
                Comparison::New(index),
            ),
            (
                item.is_duplicate(),
                MessageId::ImportCompareWithLibraryEllipsis,
                Comparison::Library(index),
            ),
        ] {
            if is_possible {
                ui.separator();
                if ui.button(localization.text(text)).clicked() {
                    actions.compares = Some(comparison);
                }
            }
        }
        if let Some(image) = large.side.session().map(ImageSession::image_ref) {
            ui.separator();
            let time = image.captured_at;
            let facts = [
                Some(format!("{} × {}", image.width, image.height)),
                size.map(size_text),
                time.map(|time| time.format("%Y-%m-%d %H:%M:%S").to_string()),
            ];
            let facts: Vec<_> = facts.into_iter().flatten().collect();
            let text = egui::RichText::new(facts.join(" · ")).weak();
            ui.add(egui::Label::new(text).truncate());
        }
    });
}

/// Render what the user can decide.
fn ui_decisions(
    ui: &mut egui::Ui,
    photos: &PhotoList,
    index: usize,
    localization: &Localizer,
    actions: &mut Actions,
) {
    let (item, is_added) = (&photos.items[index], photos.is_added(index));
    let width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
    ui.horizontal(|ui| {
        for (is_wanted, name, text, key) in [
            (
                false,
                MessageId::ImportGroupSkip,
                MessageId::ImportLargeSkipText,
                "X",
            ),
            (
                true,
                MessageId::ImportLargeImport,
                MessageId::ImportLargeImportText,
                "P",
            ),
        ] {
            let texts = [
                with_key(&localization.text(name), key, localization),
                localization.text(text),
            ];
            let is_chosen = is_added == is_wanted;
            let response = ui_choice(ui, width, texts, is_chosen, item.can_choose());
            let response = response
                .on_disabled_hover_text(localization.text(MessageId::ImportLargeInLibraryHint));
            if response.clicked() {
                actions.decision = Some(is_wanted);
            }
        }
    });
}

fn read_keys(ctx: &egui::Context, order: &[usize], shown: usize, actions: &mut Actions) {
    let pressed = |key| ctx.input_mut(|i| i.consume_key(Modifiers::NONE, key));
    for (key, is_wanted) in [(Key::X, false), (Key::P, true)] {
        if pressed(key) {
            actions.decision = Some(is_wanted);
        }
    }
    let [previous, next] = around(order, shown);
    for (key, target) in [(Key::ArrowLeft, previous), (Key::ArrowRight, next)] {
        if pressed(key) {
            actions.next = target.or(actions.next);
        }
    }
}

#[cfg(test)]
mod tests;
