//! The Print module: compose photos on a page and save as PDF.
//!
//! The settings panel chooses the layout, page setup, color, and
//! sharpening. The central area shows a preview of the composed pages.
//! A filmstrip at the bottom shows the photos to print, from the Library
//! selection or the open photo in Develop. "Save as PDF" and "Print" render at
//! full print resolution on another thread.

use std::ops::RangeInclusive;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions, Vec2};
use lumenark_core::{EditGraph, ExportColor, ImageId, OutputSharpening, SharpenPreset};
use lumenark_image::OutputColor;
use lumenark_services::{
    Alignment, CaptionCheck, CaptionOptions, CaptionText, ContactSheetOptions, LayoutTemplate,
    Orientation, PaperSize, PhotoSize, PicturePackageOptions, Placement, PrintBackend, PrintPhoto,
    PrintPreset, PrintProgress, PrintRun, PrintSettings, PrintTarget, PrintTexts, PrinterInfo,
    RenderedPage, SingleImageOptions, builtin_print_presets, check_captions, find_print_preset,
    load_photo, open_loaded, photos_to_enlarge, platform_backend, print_placements, render_preview,
};
use tracing::error;

use crate::app::{LumenarkApp, Module};
use crate::export::view::{pick_profile, ui_profile_options, with_profile};
use crate::library::view::LibraryView;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// DPI for the on-screen preview. Lower than the print DPI for speed.
const PREVIEW_DPI: f64 = 72.0;

/// The sides of paper that can be entered. A page needs several gigabytes of memory if it is larger and
/// has many dots per inch.
const PAPER_MM: RangeInclusive<f64> = 50.0..=610.0;

/// Dialog for saving or renaming a print preset.
#[derive(Default)]
pub(crate) struct PrintPresetDialog {
    name: String,
    /// The preset to rename. `None` saves the current settings.
    renamed: Option<String>,
    is_shown: bool,
}

/// What the user chose in the menu of a preset.
enum PrintPresetAction {
    Apply,
    Update,
    Rename,
    Delete,
}

/// A photo to print.
struct LoadedPhoto {
    id: ImageId,
    /// The edits in the catalog when it was loaded. `None` if it is the open photo, whose edits can be
    /// newer.
    stored: Option<EditGraph>,
    photo: PrintPhoto,
}

/// The loaded photo, if its edits are still these. Otherwise, it must be loaded again.
fn take_unchanged(
    photos: &mut Vec<LoadedPhoto>,
    id: ImageId,
    graph: &EditGraph,
) -> Option<LoadedPhoto> {
    let is_same = |it: &LoadedPhoto| it.id == id && it.stored.as_ref() == Some(graph);
    let index = photos.iter().position(is_same)?;
    Some(photos.swap_remove(index))
}

/// The selected photos. Also those whose files are missing, so that the user reads that they are not
/// printed.
fn photos_to_print(library: &LibraryView) -> Vec<ImageId> {
    library.with_originals(library.selected())
}

/// The file to write for a chosen name. Not every system adds the ending to it.
fn pdf_path(chosen: PathBuf) -> PathBuf {
    if chosen
        .extension()
        .is_some_and(|it| it.eq_ignore_ascii_case("pdf"))
    {
        return chosen;
    }
    let mut name = chosen.clone().into_os_string();
    name.push(".pdf");
    let path = PathBuf::from(name);
    // Nobody was asked whether to replace that one.
    if path.exists() { chosen } else { path }
}

/// State of the Print module.
pub(crate) struct PrintState {
    /// The current print settings.
    pub settings: PrintSettings,
    /// Preview textures, one per page, rendered at [`PREVIEW_DPI`].
    preview_textures: Vec<TextureHandle>,
    /// Whether the preview needs re-rendering.
    dirty: bool,
    /// Where the photos are on the pages of the preview.
    placements: Vec<Vec<Placement>>,
    /// What to tell about the texts on them.
    caption_check: CaptionCheck,
    /// The page shown in the preview.
    current_page: usize,
    /// Status message after saving or printing.
    status: Option<StatusMessage>,
    /// Printers the system knows, loaded on first use.
    printers: Vec<PrinterInfo>,
    /// Whether printer discovery has run.
    printers_loaded: bool,
    /// The selected printer index, if any.
    selected_printer: Option<usize>,
    /// Number of copies to print.
    copies: u32,
    /// The preset applied last, if any.
    preset: Option<String>,
    /// The dialog for saving or renaming a preset.
    preset_dialog: Option<PrintPresetDialog>,
    /// Whether to draw margin and cell guides on the preview.
    show_guides: bool,
    /// IDs of the photos to print, from the Library selection or the open photo.
    photo_ids: Vec<ImageId>,
    /// Loaded photos, cached to avoid reloading on every frame.
    loaded_photos: Vec<LoadedPhoto>,
    /// Whether the loaded photos match `photo_ids`, with their current edits and texts.
    photos_current: bool,
    /// Whether the user chose to enter a paper size, which can be that of a known paper.
    has_own_paper: bool,
    /// The print that is prepared on another thread.
    running: Option<RunningPrint>,
}

struct RunningPrint {
    progress: Arc<PrintProgress>,
    /// What the user reads when it is done.
    done: StatusMessage,
}

/// The bar and text for the progress of a print.
pub(crate) fn print_progress_bar(
    progress: &PrintProgress,
    localization: &Localizer,
) -> (egui::ProgressBar, String) {
    let (done, total) = progress.photos();
    let part = progress.part();
    let args = MessageArgs::new()
        .with("current", done + 1)
        .with("total", total);
    let text = if done == total {
        localization.text(MessageId::PrintProgressPages)
    } else if part > 0.0 {
        let percent = format!("{:.0}", part * 100.0);
        let args = args.with("percent", percent.as_str());
        localization.format(MessageId::PrintProgressPhotoPart, &args)
    } else {
        localization.format(MessageId::PrintProgressPhoto, &args)
    };
    let bar = egui::ProgressBar::new((done as f32 + part) / total.max(1) as f32);
    (bar, text)
}

/// Stable select key for a layout template; serialized enum names stay in services.
fn layout_template_key(template: &LayoutTemplate) -> &'static str {
    match template {
        LayoutTemplate::SingleImage(_) => "single-image",
        LayoutTemplate::ContactSheet(_) => "contact-sheet",
        LayoutTemplate::PicturePackage(_) => "picture-package",
    }
}

/// Display a layout template through the app catalog, not services' English name.
fn layout_template_label(localization: &Localizer, template: &LayoutTemplate) -> String {
    let args = MessageArgs::new().with("template", layout_template_key(template));
    localization.format(MessageId::PrintLayoutTemplate, &args)
}

/// Stable select key for an alignment; serialized enum names stay in services.
fn alignment_key(alignment: Alignment) -> &'static str {
    match alignment {
        Alignment::Center => "center",
        Alignment::TopLeft => "top-left",
    }
}

/// Display an alignment through the app catalog, not services' English name.
fn alignment_label(localization: &Localizer, alignment: Alignment) -> String {
    let args = MessageArgs::new().with("alignment", alignment_key(alignment));
    localization.format(MessageId::PrintAlignmentValue, &args)
}

/// Display what is printed below photos. `None` is nothing.
fn caption_label(localization: &Localizer, text: Option<CaptionText>) -> String {
    let key = match text {
        None => "none",
        Some(CaptionText::Title) => "title",
        Some(CaptionText::Caption) => "caption",
        Some(CaptionText::FileName) => "file-name",
    };
    let args = MessageArgs::new().with("text", key);
    localization.format(MessageId::PrintCaptionValue, &args)
}

/// Stable select key for a paper orientation; serialized enum names stay in services.
fn orientation_key(orientation: Orientation) -> &'static str {
    match orientation {
        Orientation::Portrait => "portrait",
        Orientation::Landscape => "landscape",
    }
}

/// Display an orientation through the app catalog, not services' English name.
fn orientation_label(localization: &Localizer, orientation: Orientation) -> String {
    let args = MessageArgs::new().with("orientation", orientation_key(orientation));
    localization.format(MessageId::PrintOrientationValue, &args)
}

/// Stable select key for a sharpening preset; serialized enum names stay in core.
fn sharpen_preset_key(preset: SharpenPreset) -> &'static str {
    match preset {
        SharpenPreset::Screen => "screen",
        SharpenPreset::PrintGlossy => "print-glossy",
        SharpenPreset::PrintMatte => "print-matte",
    }
}

/// Stable select key for the sharpening choice, including no sharpening.
fn sharpening_key(sharpening: Option<OutputSharpening>) -> &'static str {
    match sharpening {
        Some(sharpening) => sharpen_preset_key(sharpening.preset),
        None => "none",
    }
}

/// Display a sharpening choice through the app catalog, not core's English name.
fn sharpening_label(localization: &Localizer, key: &str) -> String {
    let args = MessageArgs::new().with("preset", key);
    localization.format(MessageId::PrintSharpeningValue, &args)
}

impl PrintState {
    /// Show the status in a language that was just chosen.
    pub(crate) fn reload_status(&mut self, localization: &Localizer) {
        if let Some(status) = &mut self.status {
            status.reload(localization);
        }
    }

    pub(crate) fn new() -> Self {
        Self {
            settings: PrintSettings::default(),
            preview_textures: Vec::new(),
            placements: Vec::new(),
            caption_check: CaptionCheck::default(),
            dirty: true,
            current_page: 0,
            status: None,
            printers: Vec::new(),
            printers_loaded: false,
            selected_printer: None,
            copies: 1,
            preset: None,
            preset_dialog: None,
            show_guides: true,
            photo_ids: Vec::new(),
            loaded_photos: Vec::new(),
            photos_current: false,
            has_own_paper: false,
            running: None,
        }
    }

    /// The progress of a print that is not finished yet.
    pub(crate) fn progress(&self) -> Option<&PrintProgress> {
        self.running.as_ref().map(|running| &*running.progress)
    }

    /// Mark the preview as needing re-rendering.
    pub(crate) fn invalidate(&mut self) {
        self.dirty = true;
    }

    /// Load the photos again, because their edits or texts changed. Those without new edits stay.
    pub(crate) fn reload_photos(&mut self) {
        self.photos_current = false;
    }

    /// How many of the chosen photos are not printed, because they could not be loaded.
    fn missing_photos(&self) -> usize {
        self.photo_ids
            .len()
            .saturating_sub(self.loaded_photos.len())
    }

    /// Set the photos to print and mark them as needing loading. Also if they are the same as before,
    /// because their edits and texts can be new.
    pub(crate) fn set_photo_ids(&mut self, ids: Vec<ImageId>) {
        self.reload_photos();
        if self.photo_ids != ids {
            self.photo_ids = ids;
            self.dirty = true;
            self.current_page = 0;
        }
    }
}

impl LumenarkApp {
    /// Switch to the Print module, loading photos from the Library selection
    /// or the open photo in Develop.
    pub(crate) fn open_print(&mut self) {
        if self.module == Module::Print {
            return;
        }
        let ids = if self.module == Module::Library {
            photos_to_print(&self.library)
        } else if let Some(session) = &self.session {
            vec![session.image_ref().id]
        } else {
            Vec::new()
        };
        self.print_state.set_photo_ids(ids);
        self.set_module(Module::Print);
    }

    /// Load the photos to print from the catalog, caching them in the state.
    fn load_print_photos(&mut self) {
        if self.print_state.photos_current {
            return;
        }
        let mut before = std::mem::take(&mut self.print_state.loaded_photos);
        self.print_state.photos_current = true;
        self.print_state.dirty = true;

        for &id in &self.print_state.photo_ids {
            let stored = self.catalog.as_ref().and_then(|it| it.get_image(id).ok());
            // The open photo can have edits that are not stored yet.
            let session = self.session.as_mut().filter(|it| it.image_ref().id == id);
            let mut loaded = if let Some(session) = session {
                LoadedPhoto {
                    id,
                    stored: None,
                    photo: session.print_photo(),
                }
            } else {
                let Some((image, graph)) = &stored else {
                    continue;
                };
                if !image.path.exists() {
                    continue;
                }
                if let Some(same) = take_unchanged(&mut before, id, graph) {
                    same
                } else {
                    let opened = load_photo(&self.renderer, &image.path)
                        .and_then(|it| open_loaded(self.catalog.as_ref(), it, Some(id)));
                    match opened {
                        Ok(mut session) => LoadedPhoto {
                            id,
                            stored: Some(graph.clone()),
                            photo: session.print_photo(),
                        },
                        Err(error) => {
                            tracing::warn!(%error, ?id, "Failed to load photo for printing");
                            continue;
                        }
                    }
                }
            };
            // The title may have changed since the photo was opened.
            if let Some((image, _)) = &stored {
                loaded.photo.texts = PrintTexts::of(image);
            }
            self.print_state.loaded_photos.push(loaded);
        }
    }

    /// Render the Print module.
    pub(crate) fn ui_print(&mut self, ui: &mut egui::Ui) {
        self.load_print_photos();
        let loaded = &self.print_state.loaded_photos;
        let photos: Vec<_> = loaded.iter().map(|it| it.photo.clone()).collect();

        if photos.is_empty() {
            ui.centered_and_justified(|ui| {
                if self.print_state.photo_ids.is_empty() {
                    ui.weak(self.localization.text(MessageId::PrintNoPhotos));
                } else {
                    ui.weak(self.localization.text(MessageId::PrintPhotosNotLoaded));
                }
            });
            return;
        }

        egui::Panel::left("print_settings")
            .default_size(260.0)
            .size_range(200.0..=400.0)
            .show(ui, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    self.ui_print_settings(ui, &photos);
                });
            });

        // Before the preview, which fills the rest.
        egui::Panel::bottom("print_filmstrip").show(ui, |ui| {
            ui.add_space(4.0);
            self.ui_print_filmstrip(ui);
            ui.add_space(4.0);
        });

        egui::CentralPanel::default().show(ui, |ui| {
            self.ui_print_preview(ui, &photos);
        });
    }

    /// Filmstrip of the photos to print, with thumbnails.
    fn ui_print_filmstrip(&mut self, ui: &mut egui::Ui) {
        let loaded = &self.print_state.loaded_photos;
        let ids: Vec<_> = loaded.iter().map(|it| it.id).collect();
        let missing = self.print_state.missing_photos();

        ui.horizontal(|ui| {
            ui.strong(self.localization.text(MessageId::PrintPhotosToPrint));
            ui.label(format!("{}", ids.len()));
            if missing > 0 {
                let args = MessageArgs::new().with("count", missing);
                let text = self
                    .localization
                    .format(MessageId::PrintPhotosMissing, &args);
                ui.colored_label(ui.visuals().warn_fg_color, text);
            }
        });
        ui.add_space(4.0);

        let thumb_size = 64.0;
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal(|ui| {
                for (index, &id) in ids.iter().enumerate() {
                    let is_current =
                        self.photo_index_for_page(self.print_state.current_page) == Some(index);
                    let size = Vec2::splat(thumb_size);

                    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

                    // Draw the thumbnail or a placeholder.
                    if let Some(texture) = self.library.thumbnails.get(id) {
                        // The whole photo in its shape, in the middle.
                        let size = texture.resolution_vec2();
                        let size = size * (thumb_size / size.max_elem().max(1.0));
                        ui.painter().image(
                            texture.id(),
                            egui::Rect::from_center_size(rect.center(), size),
                            egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                            egui::Color32::WHITE,
                        );
                    } else {
                        ui.painter()
                            .rect_filled(rect, 2.0, ui.visuals().widgets.inactive.bg_fill);
                    }

                    // Highlight the current photo.
                    if is_current {
                        ui.painter().rect_stroke(
                            rect,
                            2.0,
                            egui::Stroke::new(2.0, ui.visuals().selection.bg_fill),
                            egui::StrokeKind::Inside,
                        );
                    }

                    if response.clicked() {
                        // Find the page that contains this photo.
                        if let Some(page) = self.page_for_photo(index) {
                            self.print_state.current_page = page;
                        }
                    }
                    if response.hovered() {
                        let args = MessageArgs::new().with("number", index + 1);
                        let text = self.localization.format(MessageId::PrintPhotoNumber, &args);
                        response.show_tooltip_ui(|ui| {
                            ui.label(text);
                        });
                    }
                }
            });
        });

        // Request thumbnails for visible photos.
        self.request_thumbnails(ui.ctx(), &ids);
    }

    /// Which photo index is shown on the given page, for filmstrip highlighting.
    fn photo_index_for_page(&self, page: usize) -> Option<usize> {
        let placements = self.print_state.placements.get(page)?;
        placements.first().map(|it| it.photo_index)
    }

    /// Which page contains the given photo index, for filmstrip navigation.
    fn page_for_photo(&self, photo_index: usize) -> Option<usize> {
        let mut pages = self.print_state.placements.iter();
        pages.position(|placements| placements.iter().any(|it| it.photo_index == photo_index))
    }

    fn ui_print_settings(&mut self, ui: &mut egui::Ui, photos: &[PrintPhoto]) {
        let mut changed = false;
        changed |= self.ui_print_presets(ui);
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        changed |= self.ui_print_layout(ui);
        changed |= self.ui_print_caption(ui);
        changed |= self.ui_print_page_setup(ui);
        changed |= self.ui_print_output(ui);
        self.ui_print_enlargement(ui, photos);
        self.ui_print_printer(ui);

        ui.add_space(12.0);
        ui.separator();
        ui.add_space(4.0);

        if self.print_state.running.is_some() {
            self.ui_running_print(ui);
        } else {
            self.ui_print_buttons(ui, photos);
        }
        if let Some(status) = &self.print_state.status {
            ui.add_space(4.0);
            ui.weak(status.text());
        }

        if changed {
            self.print_state.invalidate();
        }
    }

    fn ui_print_buttons(&mut self, ui: &mut egui::Ui, photos: &[PrintPhoto]) {
        ui.horizontal(|ui| {
            let has_pages = !self.print_state.placements.is_empty();
            let save = egui::Button::new(self.localization.text(MessageId::PrintSaveAsPdf));
            if ui.add_enabled(has_pages, save).clicked() {
                self.save_print_pdf(ui.ctx(), photos);
            }
            let can_print = has_pages && self.print_state.selected_printer.is_some();
            if ui
                .add_enabled(
                    can_print,
                    egui::Button::new(self.localization.text(MessageId::PrintPrint)),
                )
                .clicked()
            {
                self.submit_print_job(ui.ctx(), photos);
            }
        });
    }

    /// Render the progress instead of the buttons.
    fn ui_running_print(&self, ui: &mut egui::Ui) {
        let Some(progress) = self.print_state.progress() else {
            return;
        };
        let (bar, text) = print_progress_bar(progress, &self.localization);
        ui.label(text);
        ui.add(bar.desired_height(6.0));
        ui.add_space(4.0);
        if progress.is_cancelled() {
            ui.weak(self.localization.text(MessageId::PrintStopping));
        } else if ui
            .button(self.localization.text(MessageId::PrintCancel))
            .on_hover_text(self.localization.text(MessageId::PrintCancelHint))
            .clicked()
        {
            progress.cancel();
        }
    }

    /// Render the progress in the status bar for the other modules. From right to left.
    pub(crate) fn ui_print_status(&self, ui: &mut egui::Ui) {
        let Some(progress) = self.print_state.progress() else {
            return;
        };
        ui.ctx().request_repaint_after(Duration::from_millis(200));
        if self.module == Module::Print {
            return;
        }
        if progress.is_cancelled() {
            ui.label(self.localization.text(MessageId::PrintStopping));
        } else if ui
            .small_button(self.localization.text(MessageId::PrintStop))
            .clicked()
        {
            progress.cancel();
        }
        let (bar, text) = print_progress_bar(progress, &self.localization);
        ui.add(bar.desired_width(160.0));
        ui.label(text);
    }

    /// Preset chooser: built-in presets and the user's own.
    fn ui_print_presets(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.strong(self.localization.text(MessageId::PrintPresetsTitle));
        ui.add_space(4.0);

        let current = self.print_state.settings.clone();

        egui::ScrollArea::vertical()
            .max_height(200.0)
            .show(ui, |ui| {
                for preset in builtin_print_presets() {
                    let is_used = preset.is_used_in(&current);
                    let label = ui.selectable_label(is_used, &preset.name);
                    if label.on_hover_text(&preset.description).clicked() {
                        self.apply_print_preset(&preset.name);
                        changed = true;
                    }
                    ui.add_space(2.0);
                }

                if !self.print_presets.presets().is_empty() {
                    ui.add_space(4.0);
                    ui.strong(self.localization.text(MessageId::PrintMyPresets));
                    ui.add_space(4.0);
                }

                let mut chosen: Option<(String, PrintPresetAction)> = None;
                for preset in self.print_presets.presets() {
                    let is_last = self.print_state.preset.as_ref() == Some(&preset.name);
                    let is_used = is_last && preset.is_used_in(&current);
                    if let Some(action) =
                        ui_own_print_preset(ui, preset, is_last, is_used, &self.localization)
                    {
                        chosen = Some((preset.name.clone(), action));
                    }
                    ui.add_space(2.0);
                }
                if let Some((name, action)) = chosen {
                    changed |= self.change_print_preset(&name, &action);
                }
            });

        ui.add_space(4.0);
        if self.print_state.preset_dialog.is_some() {
            changed |= self.ui_print_preset_dialog(ui);
        } else if ui
            .button(self.localization.text(MessageId::PrintSaveAsPreset))
            .on_hover_text(self.localization.text(MessageId::PrintSaveAsPresetHint))
            .clicked()
        {
            self.print_state.preset_dialog = Some(PrintPresetDialog::default());
        }
        changed
    }

    /// Copy the values of a preset into the print settings.
    fn apply_print_preset(&mut self, name: &str) -> bool {
        let Some(preset) = find_print_preset(&self.print_presets, name) else {
            return false;
        };
        self.print_state.settings = preset.settings.clone();
        self.print_state.preset = Some(preset.name);
        self.print_state.has_own_paper = false;
        true
    }

    fn change_print_preset(&mut self, name: &str, action: &PrintPresetAction) -> bool {
        match action {
            PrintPresetAction::Apply => self.apply_print_preset(name),
            PrintPresetAction::Update => {
                self.save_print_preset(name.to_string());
                true
            }
            PrintPresetAction::Rename => {
                self.print_state.preset_dialog = Some(PrintPresetDialog {
                    name: name.to_string(),
                    renamed: Some(name.to_string()),
                    ..PrintPresetDialog::default()
                });
                false
            }
            PrintPresetAction::Delete => {
                self.print_presets.remove(name);
                self.print_state.preset_dialog = None;
                match self.print_presets.save() {
                    Ok(()) => {
                        let args = MessageArgs::new().with("name", name);
                        self.show_message(MessageId::StatusPrintPresetDeleted, &args);
                    }
                    Err(e) => self.show_message_error(MessageId::ErrorPrintPresetsSave, &e),
                }
                false
            }
        }
    }

    /// Save the current settings as a preset, replacing one with the same name.
    fn save_print_preset(&mut self, name: String) {
        let preset = PrintPreset {
            name: name.clone(),
            description: String::new(),
            settings: self.print_state.settings.clone(),
        };
        self.print_presets.upsert(preset);
        match self.print_presets.save() {
            Ok(()) => {
                let args = MessageArgs::new().with("name", name.as_str());
                self.show_message(MessageId::StatusPrintPresetSaved, &args);
            }
            Err(e) => self.show_message_error(MessageId::ErrorPrintPresetsSave, &e),
        }
        self.print_state.preset = Some(name);
    }

    fn ui_print_preset_dialog(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(dialog) = &mut self.print_state.preset_dialog else {
            return false;
        };
        let title = match &dialog.renamed {
            Some(name) => {
                let args = MessageArgs::new().with("name", name.as_str());
                self.localization
                    .format(MessageId::PrintPresetNewName, &args)
            }
            None => self.localization.text(MessageId::PrintPresetNameLabel),
        };
        ui.label(title);
        let edit = egui::TextEdit::singleline(&mut dialog.name).desired_width(f32::INFINITY);
        let field = ui.add(edit);
        if !dialog.is_shown {
            dialog.is_shown = true;
            field.request_focus();
        }
        let is_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        let is_rename = dialog.renamed.is_some();

        let name = dialog.name.trim().to_string();
        let is_builtin = builtin_print_presets().iter().any(|p| p.name == name);
        let is_own = self.print_presets.find(&name).is_some();
        let is_same = dialog.renamed.as_ref() == Some(&name);
        if is_builtin || (is_rename && is_own && !is_same) {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                self.localization.text(MessageId::PrintPresetNameTaken),
            );
        }
        let is_valid = !name.is_empty() && !is_builtin && !(is_rename && is_own && !is_same);
        let text = match (is_rename, is_own) {
            (true, _) => self.localization.text(MessageId::ActionRename),
            (false, true) => self.localization.text(MessageId::ActionReplace),
            (false, false) => self.localization.text(MessageId::ActionSave),
        };
        let (mut is_done, mut is_cancelled) = (false, false);
        ui.horizontal(|ui| {
            is_done = ui.add_enabled(is_valid, egui::Button::new(text)).clicked();
            is_cancelled = ui
                .button(self.localization.text(MessageId::DialogCancel))
                .clicked();
        });
        is_done |= is_entered && is_valid && !is_own;
        if !is_done && !is_cancelled {
            if is_entered {
                field.request_focus();
            }
            return false;
        }
        let Some(dialog) = self.print_state.preset_dialog.take() else {
            return false;
        };
        if is_cancelled {
            return false;
        }
        let Some(old_name) = dialog.renamed else {
            self.save_print_preset(name);
            return true;
        };
        // Rename: remove the old, save with the new name.
        if self.print_presets.remove(&old_name) {
            self.save_print_preset(name.clone());
            if self.print_state.preset.as_ref() == Some(&old_name) {
                self.print_state.preset = Some(name.clone());
            }
            let args = MessageArgs::new().with("name", name.as_str());
            self.show_message(MessageId::StatusPrintPresetRenamed, &args);
        }
        true
    }

    /// Printer chooser and copies. Loads printers on first use.
    fn ui_print_printer(&mut self, ui: &mut egui::Ui) {
        // Load printers on first render.
        if !self.print_state.printers_loaded {
            self.print_state.printers_loaded = true;
            let backend = platform_backend();
            match backend.printers() {
                Ok(printers) => {
                    // Select the default printer, or the first one.
                    self.print_state.selected_printer = printers
                        .iter()
                        .position(|p| p.is_default)
                        .or(if printers.is_empty() { None } else { Some(0) });
                    self.print_state.printers = printers;
                }
                Err(error) => {
                    let details = error.to_string();
                    let args = MessageArgs::new().with(TECHNICAL_DETAILS, details.as_str());
                    self.print_state.status = Some(StatusMessage::localized(
                        &self.localization,
                        MessageId::ErrorPrinterList,
                        &args,
                        true,
                    ));
                }
            }
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.strong(self.localization.text(MessageId::PrintPrinter));
        ui.add_space(4.0);

        if self.print_state.printers.is_empty() {
            ui.weak(self.localization.text(MessageId::PrintNoPrinters));
            return;
        }

        let selected_name = self
            .print_state
            .selected_printer
            .and_then(|i| self.print_state.printers.get(i))
            .map(|p| p.name.clone())
            .unwrap_or_else(|| self.localization.text(MessageId::PrintChoosePrinter));

        egui::ComboBox::new("Printer", self.localization.text(MessageId::PrintPrinter))
            .selected_text(selected_name)
            .show_ui(ui, |ui| {
                for (index, printer) in self.print_state.printers.iter().enumerate() {
                    let label = if printer.is_default {
                        let args = MessageArgs::new().with("name", printer.name.as_str());
                        self.localization
                            .format(MessageId::PrintPrinterDefault, &args)
                    } else {
                        printer.name.clone()
                    };
                    if ui
                        .selectable_label(self.print_state.selected_printer == Some(index), &label)
                        .clicked()
                    {
                        self.print_state.selected_printer = Some(index);
                    }
                }
            });

        let copies_label = self.localization.text(MessageId::PrintCopies);
        ui.horizontal(|ui| {
            ui.label(copies_label);
            ui.add(egui::DragValue::new(&mut self.print_state.copies).range(1..=99));
        });
    }

    /// Layout template and its options. Returns whether anything changed.
    fn ui_print_layout(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.strong(self.localization.text(MessageId::PrintLayout));
        ui.add_space(4.0);

        let localization = &self.localization;
        let templates = [
            LayoutTemplate::SingleImage(SingleImageOptions::default()),
            LayoutTemplate::ContactSheet(ContactSheetOptions::default()),
            LayoutTemplate::PicturePackage(PicturePackageOptions::default()),
        ];
        let current_name = layout_template_label(localization, &self.print_state.settings.template);
        egui::ComboBox::new("Template", localization.text(MessageId::PrintTemplate))
            .selected_text(current_name)
            .show_ui(ui, |ui| {
                for template in templates {
                    let label = layout_template_label(localization, &template);
                    changed |= ui
                        .selectable_value(&mut self.print_state.settings.template, template, label)
                        .changed();
                }
            });

        match &mut self.print_state.settings.template {
            LayoutTemplate::SingleImage(options) => {
                changed |= ui
                    .toggle(
                        &mut options.rotate_to_fit,
                        localization.text(MessageId::PrintRotateToFit),
                    )
                    .changed();
                let alignments = [Alignment::Center, Alignment::TopLeft];
                let alignment_labels =
                    alignments.map(|alignment| alignment_label(localization, alignment));
                egui::ComboBox::new("Alignment", localization.text(MessageId::PrintAlignment))
                    .selected_text(alignment_label(localization, options.alignment))
                    .show_ui(ui, |ui| {
                        for (alignment, label) in
                            alignments.into_iter().zip(alignment_labels.iter())
                        {
                            changed |= ui
                                .selectable_value(&mut options.alignment, alignment, label.as_str())
                                .changed();
                        }
                    });
            }
            LayoutTemplate::ContactSheet(options) => {
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut options.rows)
                            .range(1..=10)
                            .prefix(localization.text(MessageId::PrintRowsPrefix)),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut options.columns)
                            .range(1..=10)
                            .prefix(localization.text(MessageId::PrintColumnsPrefix)),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut options.spacing_mm)
                            .range(0.0..=50.0)
                            .prefix(localization.text(MessageId::PrintSpacingPrefix))
                            .suffix(" mm"),
                    )
                    .changed();
            }
            LayoutTemplate::PicturePackage(options) => {
                ui.label(localization.text(MessageId::PrintCells));
                let mut removed = None;
                for (index, (size, count)) in options.cells.iter_mut().enumerate() {
                    ui.horizontal(|ui| {
                        let label = PhotoSize::STANDARD
                            .iter()
                            .find(|(_, s)| {
                                (s.width_mm - size.width_mm).abs() < 0.1
                                    && (s.height_mm - size.height_mm).abs() < 0.1
                            })
                            .map(|(name, _)| *name)
                            .unwrap_or("Custom");
                        // Keep the legacy saturating f64 -> u32 conversion so
                        // deserialized preset values render exactly as before.
                        let args = MessageArgs::new()
                            .with("width", u64::from(size.width_mm as u32))
                            .with("height", u64::from(size.height_mm as u32));
                        egui::ComboBox::from_id_salt(format!("pkg_size_{index}"))
                            .selected_text(localization.format(MessageId::PrintCellSize, &args))
                            .show_ui(ui, |ui| {
                                for (name, standard) in PhotoSize::STANDARD {
                                    if ui.selectable_label(label == name, name).clicked() {
                                        size.width_mm = standard.width_mm;
                                        size.height_mm = standard.height_mm;
                                        changed = true;
                                    }
                                }
                            });
                        changed |= ui
                            .add(egui::DragValue::new(count).range(1..=12).prefix("× "))
                            .changed();
                        if ui.small_button("✕").clicked() {
                            removed = Some(index);
                        }
                    });
                }
                if let Some(index) = removed {
                    options.cells.remove(index);
                    changed = true;
                }
                if ui
                    .small_button(localization.text(MessageId::PrintAddCell))
                    .clicked()
                {
                    options.cells.push((
                        PhotoSize {
                            width_mm: 50.0,
                            height_mm: 75.0,
                        },
                        1,
                    ));
                    changed = true;
                }
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut options.spacing_mm)
                            .range(0.0..=50.0)
                            .prefix(localization.text(MessageId::PrintSpacingPrefix))
                            .suffix(" mm"),
                    )
                    .changed();
            }
        }
        changed
    }

    /// The text below the photos. Returns whether anything changed.
    fn ui_print_caption(&mut self, ui: &mut egui::Ui) -> bool {
        let localization = &self.localization;
        let settings = &mut self.print_state.settings;
        let LayoutTemplate::SingleImage(options) = &mut settings.template else {
            return false;
        };
        let mut changed = false;
        let current = options.caption.map(|it| it.text);
        egui::ComboBox::new("Caption", localization.text(MessageId::PrintCaption))
            .selected_text(caption_label(localization, current))
            .show_ui(ui, |ui| {
                for text in [None].into_iter().chain(CaptionText::ALL.map(Some)) {
                    let label = caption_label(localization, text);
                    if ui.selectable_label(current == text, label).clicked() && current != text {
                        // The size stays when the text changes.
                        options.caption = text.map(|text| CaptionOptions {
                            text,
                            ..options.caption.unwrap_or(CaptionOptions::new(text))
                        });
                        changed = true;
                    }
                }
            });
        if let Some(caption) = &mut options.caption {
            let size = egui::DragValue::new(&mut caption.size_pt)
                .range(6.0..=48.0)
                .speed(0.1)
                .max_decimals(1)
                .prefix(localization.text(MessageId::PrintCaptionSizePrefix))
                .suffix(" pt");
            changed |= ui.add(size).changed();
        }
        let check = self.print_state.caption_check;
        for (count, message) in [
            (check.without_text, MessageId::PrintCaptionMissing),
            (check.without_room, MessageId::PrintCaptionNoRoom),
            (
                check.with_unknown_characters,
                MessageId::PrintCaptionUnknownCharacters,
            ),
        ] {
            if count > 0 {
                let args = MessageArgs::new().with("count", count);
                ui.weak(localization.format(message, &args));
            }
        }
        changed
    }

    /// Paper size, orientation, and margins. Returns whether anything changed.
    fn ui_print_page_setup(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.strong(self.localization.text(MessageId::PrintPage));
        ui.add_space(4.0);

        changed |= self.ui_print_paper(ui);

        let orientations = [Orientation::Portrait, Orientation::Landscape];
        let orientation_labels =
            orientations.map(|orientation| orientation_label(&self.localization, orientation));
        egui::ComboBox::new(
            "Orientation",
            self.localization.text(MessageId::PrintOrientation),
        )
        .selected_text(orientation_label(
            &self.localization,
            self.print_state.settings.setup.orientation,
        ))
        .show_ui(ui, |ui| {
            for (orientation, label) in orientations.into_iter().zip(orientation_labels.iter()) {
                changed |= ui
                    .selectable_value(
                        &mut self.print_state.settings.setup.orientation,
                        orientation,
                        label.as_str(),
                    )
                    .changed();
            }
        });

        let mut margins = self.print_state.settings.setup.margins_mm;
        ui.horizontal(|ui| {
            ui.label(self.localization.text(MessageId::PrintMargins));
            for (index, side) in ["top", "right", "bottom", "left"].iter().enumerate() {
                let args = MessageArgs::new().with("side", *side);
                let prefix = self.localization.format(MessageId::PrintMarginSide, &args);
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut margins[index])
                            .range(0.0..=50.0)
                            .prefix(prefix),
                    )
                    .changed();
            }
        });
        if margins != self.print_state.settings.setup.margins_mm {
            self.print_state.settings.setup.margins_mm = margins;
            changed = true;
        }
        changed
    }

    /// A known paper, or the size of another one. Returns whether anything changed.
    fn ui_print_paper(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        let localization = &self.localization;
        let state = &mut self.print_state;
        let paper = &mut state.settings.setup.paper;
        let mut known = PaperSize::BUILT_IN.iter();
        let known = known.find(|(_, size)| size == paper && !state.has_own_paper);
        let own_name = localization.text(MessageId::PrintPaperCustom);
        egui::ComboBox::new("Paper", localization.text(MessageId::PrintPaper))
            .selected_text(known.map_or(own_name.as_str(), |(name, _)| *name))
            .show_ui(ui, |ui| {
                for (name, size) in PaperSize::BUILT_IN {
                    let is_chosen = known.is_some_and(|(_, known)| *known == size);
                    if ui.selectable_label(is_chosen, name).clicked() {
                        *paper = size;
                        state.has_own_paper = false;
                        changed = true;
                    }
                }
                if ui.selectable_label(known.is_none(), &own_name).clicked() {
                    state.has_own_paper = true;
                }
            });
        if known.is_none() {
            ui.horizontal(|ui| {
                for (length, prefix) in [
                    (&mut paper.width_mm, MessageId::PrintPaperWidthPrefix),
                    (&mut paper.height_mm, MessageId::PrintPaperHeightPrefix),
                ] {
                    let value = egui::DragValue::new(length)
                        .range(PAPER_MM)
                        .max_decimals(1)
                        .prefix(localization.text(prefix))
                        .suffix(" mm");
                    changed |= ui.add(value).changed();
                }
            });
        }
        changed
    }

    /// DPI, colors, and print sharpening. Returns whether anything changed.
    fn ui_print_output(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.strong(self.localization.text(MessageId::PrintOutput));
        ui.add_space(4.0);

        changed |= ui
            .add(
                egui::DragValue::new(&mut self.print_state.settings.dpi)
                    .range(72.0..=600.0)
                    .prefix(self.localization.text(MessageId::PrintDpiPrefix)),
            )
            .changed();

        self.ui_print_colors(ui);
        changed |= self.ui_print_sharpening(ui);
        changed
    }

    /// The colors that the printer gets. The preview does not show them.
    fn ui_print_colors(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let localization = &self.localization;
            let color = &mut self.print_state.settings.color;
            egui::ComboBox::new("Colors", localization.text(MessageId::PrintColors))
                .selected_text(color.name())
                .truncate()
                .show_ui(ui, |ui| {
                    let srgb = ExportColor::default();
                    let name = srgb.name();
                    ui.selectable_value(color, srgb, name);
                })
                .response
                .on_hover_text(localization.text(MessageId::PrintColorsHint));
            if ui
                .button(localization.text(MessageId::ExportProfile))
                .on_hover_text(localization.text(MessageId::PrintProfileHint))
                .clicked()
            {
                self.choose_print_profile();
            }
        });
        if let ExportColor::Profile(profile) = &mut self.print_state.settings.color {
            ui_profile_options(ui, profile, &self.localization);
            ui.weak(self.localization.text(MessageId::PrintColorsHint));
        }
    }

    fn choose_print_profile(&mut self) {
        let Some(path) = pick_profile(&self.localization) else {
            return;
        };
        let color = with_profile(&self.print_state.settings.color, path);
        // Better now than when the print starts.
        match OutputColor::new(&color) {
            Ok(output) if output.is_cmyk() => {
                self.show_message(MessageId::ErrorPrintCmykProfile, &MessageArgs::new());
            }
            Ok(_) => self.print_state.settings.color = color,
            Err(e) => self.show_message_error(MessageId::ErrorExportProfile, &e),
        }
    }

    /// Whether a network enlarges small photos. The preview does not show it.
    fn ui_print_enlargement(&mut self, ui: &mut egui::Ui, photos: &[PrintPhoto]) {
        let localization = &self.localization;
        let settings = &mut self.print_state.settings;
        let text = localization.text(MessageId::PrintEnlarge);
        ui.toggle(&mut settings.enlarges, text)
            .on_hover_text(localization.text(MessageId::PrintEnlargeHint));
        if settings.enlarges {
            ui.weak(match photos_to_enlarge(settings, photos) {
                0 => localization.text(MessageId::PrintEnlargeNone),
                count => localization.format(
                    MessageId::PrintEnlargeCount,
                    &MessageArgs::new().with("count", count),
                ),
            });
        }
    }

    /// Print sharpening preset and amount. Returns whether anything changed.
    fn ui_print_sharpening(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        let localization = &self.localization;
        let current_key = sharpening_key(self.print_state.settings.sharpening);
        let presets = [SharpenPreset::PrintGlossy, SharpenPreset::PrintMatte];
        let preset_labels =
            presets.map(|preset| sharpening_label(localization, sharpen_preset_key(preset)));

        egui::ComboBox::new("Sharpening", localization.text(MessageId::PrintSharpening))
            .selected_text(sharpening_label(localization, current_key))
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(
                        self.print_state.settings.sharpening.is_none(),
                        sharpening_label(localization, "none"),
                    )
                    .clicked()
                {
                    self.print_state.settings.sharpening = None;
                    changed = true;
                }
                for (preset, label) in presets.into_iter().zip(preset_labels.iter()) {
                    let is_selected = self
                        .print_state
                        .settings
                        .sharpening
                        .is_some_and(|s| s.preset == preset);
                    if ui.selectable_label(is_selected, label.as_str()).clicked() {
                        let amount = self
                            .print_state
                            .settings
                            .sharpening
                            .map(|s| s.amount)
                            .filter(|a| *a > 0.0)
                            .unwrap_or(50.0);
                        self.print_state.settings.sharpening =
                            Some(OutputSharpening { preset, amount });
                        changed = true;
                    }
                }
            });

        if let Some(sharpening) = &mut self.print_state.settings.sharpening {
            changed |= ui
                .add(
                    egui::Slider::new(&mut sharpening.amount, 0.0..=100.0)
                        .text(localization.text(MessageId::PrintSharpeningAmount)),
                )
                .changed();
        }
        changed
    }

    fn ui_print_preview(&mut self, ui: &mut egui::Ui, photos: &[PrintPhoto]) {
        if self.print_state.dirty {
            self.render_print_preview(photos, ui.ctx());
        }

        if self.print_state.preview_textures.is_empty() {
            ui.centered_and_justified(|ui| {
                ui.weak(self.localization.text(MessageId::PrintNothingToPreview));
            });
            return;
        }

        let page_count = self.print_state.preview_textures.len();
        ui.horizontal(|ui| {
            if page_count > 1 {
                if ui
                    .add_enabled(self.print_state.current_page > 0, egui::Button::new("←"))
                    .clicked()
                {
                    self.print_state.current_page -= 1;
                }
                let args = MessageArgs::new()
                    .with("current", self.print_state.current_page + 1)
                    .with("total", page_count);
                ui.label(self.localization.format(MessageId::PrintPageOf, &args));
                if ui
                    .add_enabled(
                        self.print_state.current_page + 1 < page_count,
                        egui::Button::new("→"),
                    )
                    .clicked()
                {
                    self.print_state.current_page += 1;
                }
            }
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.toggle(
                    &mut self.print_state.show_guides,
                    self.localization.text(MessageId::PrintGuides),
                );
            });
        });
        ui.add_space(4.0);

        if self.print_state.current_page >= page_count {
            self.print_state.current_page = page_count - 1;
        }

        let texture = &self.print_state.preview_textures[self.print_state.current_page];
        let size = texture.resolution();
        let available = ui.available_size();
        let scale = (available.x / size[0] as f32)
            .min(available.y / size[1] as f32)
            .min(1.0);
        let display_size = Vec2::new(size[0] as f32 * scale, size[1] as f32 * scale);

        ui.centered_and_justified(|ui| {
            let (rect, _) = ui.allocate_exact_size(display_size, egui::Sense::hover());
            ui.painter().image(
                texture.id(),
                rect,
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)),
                egui::Color32::WHITE,
            );

            if self.print_state.show_guides {
                self.paint_print_guides(ui, rect, display_size);
            }
        });
    }

    /// Draw margin and cell borders on the preview.
    fn paint_print_guides(&self, ui: &mut egui::Ui, rect: egui::Rect, display_size: Vec2) {
        let settings = &self.print_state.settings;
        let (page_w_mm, page_h_mm) = settings.setup.page_mm();
        if page_w_mm <= 0.0 || page_h_mm <= 0.0 {
            return;
        }
        let px_per_mm = display_size.x / page_w_mm as f32;
        let guide_color = egui::Color32::from_rgba_unmultiplied(0, 120, 255, 120);
        let margin_color = egui::Color32::from_rgba_unmultiplied(255, 80, 80, 120);
        let painter = ui.painter();

        // Margin guides (red rectangle for the printable area).
        if let Some((left, top, width, height)) = settings.setup.printable_mm() {
            let min = egui::pos2(
                rect.min.x + left as f32 * px_per_mm,
                rect.min.y + top as f32 * px_per_mm,
            );
            let max = egui::pos2(
                min.x + width as f32 * px_per_mm,
                min.y + height as f32 * px_per_mm,
            );
            let printable = egui::Rect::from_min_max(min, max);
            painter.rect_stroke(
                printable,
                0.0,
                egui::Stroke::new(1.0, margin_color),
                egui::StrokeKind::Inside,
            );
        }

        // Cell borders of this page.
        let page = self.print_state.current_page;
        let Some(placements) = self.print_state.placements.get(page) else {
            return;
        };
        for placement in placements {
            let [x, y, w, h] = placement.rect_mm;
            let min = egui::pos2(
                rect.min.x + x as f32 * px_per_mm,
                rect.min.y + y as f32 * px_per_mm,
            );
            let max = egui::pos2(min.x + w as f32 * px_per_mm, min.y + h as f32 * px_per_mm);
            let cell = egui::Rect::from_min_max(min, max);
            painter.rect_stroke(
                cell,
                0.0,
                egui::Stroke::new(1.0, guide_color),
                egui::StrokeKind::Inside,
            );
        }
    }

    /// Render preview textures at screen resolution.
    fn render_print_preview(&mut self, photos: &[PrintPhoto], ctx: &egui::Context) {
        self.print_state.dirty = false;
        self.print_state.preview_textures.clear();
        let settings = &self.print_state.settings;
        self.print_state.placements = print_placements(settings, photos);
        self.print_state.caption_check = check_captions(settings, photos);
        // The settings beside the preview show what was just found.
        ctx.request_repaint();

        let mut preview_settings = self.print_state.settings.clone();
        preview_settings.dpi = PREVIEW_DPI;
        preview_settings.color = ExportColor::default();

        let Ok(pages) = render_preview(&preview_settings, photos, &self.renderer) else {
            return;
        };

        for page in &pages {
            if let Some(texture) = page_to_texture(page, ctx) {
                self.print_state.preview_textures.push(texture);
            }
        }
    }

    /// Ask for a file, and write the pages at full print resolution.
    fn save_print_pdf(&mut self, ctx: &egui::Context, photos: &[PrintPhoto]) {
        let Some(path) = rfd::FileDialog::new()
            .set_file_name("print.pdf")
            .add_filter(
                self.localization.text(MessageId::PrintFileFilterPdf),
                &["pdf"],
            )
            .save_file()
        else {
            return;
        };
        let path = pdf_path(path);
        let shown = path.display().to_string();
        let args = MessageArgs::new().with("path", shown.as_str());
        let done = self.print_message(MessageId::StatusPrintSaved, &args);
        self.start_print(ctx, photos, PrintTarget::Pdf(path), done);
    }

    /// Send the pages at full print resolution to the selected printer.
    fn submit_print_job(&mut self, ctx: &egui::Context, photos: &[PrintPhoto]) {
        let Some(printer_index) = self.print_state.selected_printer else {
            self.print_state.status = Some(StatusMessage::localized(
                &self.localization,
                MessageId::PrintChoosePrinterFirst,
                &MessageArgs::new(),
                true,
            ));
            return;
        };
        let Some(printer) = self.print_state.printers.get(printer_index) else {
            self.print_state.status = Some(StatusMessage::localized(
                &self.localization,
                MessageId::PrintPrinterGone,
                &MessageArgs::new(),
                true,
            ));
            return;
        };
        let target = PrintTarget::Printer {
            name: printer.name.clone(),
            uri: printer.uri.clone(),
            copies: self.print_state.copies,
        };
        let args = MessageArgs::new().with("printer", printer.name.as_str());
        let done = self.print_message(MessageId::StatusPrintSent, &args);
        self.start_print(ctx, photos, target, done);
    }

    fn print_message(&self, id: MessageId, args: &MessageArgs) -> StatusMessage {
        StatusMessage::localized(&self.localization, id, args, false)
    }

    /// Render, and write or send the pages on another thread.
    fn start_print(
        &mut self,
        ctx: &egui::Context,
        photos: &[PrintPhoto],
        target: PrintTarget,
        done: StatusMessage,
    ) {
        if self.print_state.running.is_some() {
            return;
        }
        let run = PrintRun {
            settings: self.print_state.settings.clone(),
            photos: photos.to_vec(),
            target,
        };
        let progress = Arc::new(PrintProgress::default());
        self.print_state.status = None;
        self.print_state.running = Some(RunningPrint {
            progress: Arc::clone(&progress),
            done,
        });
        let renderer = Arc::clone(&self.renderer);
        let work = move || run.run(&renderer, &progress);
        self.tasks.run(ctx, work, TaskResult::Printed);
    }

    pub(crate) fn finish_print(&mut self, result: Result<(), TaskError>) {
        let Some(running) = self.print_state.running.take() else {
            return;
        };
        let status = match result {
            Ok(()) => {
                // The language may have changed since.
                let mut done = running.done;
                done.reload(&self.localization);
                done
            }
            Err(_) if running.progress.is_cancelled() => {
                self.print_message(MessageId::StatusPrintStopped, &MessageArgs::new())
            }
            Err(e) => {
                error!(error = %e, "Printing failed");
                let details = e.to_string();
                let args = MessageArgs::new().with(TECHNICAL_DETAILS, details.as_str());
                StatusMessage::localized(&self.localization, MessageId::ErrorPrint, &args, true)
            }
        };
        self.show_status_message(status.clone());
        self.print_state.status = Some(status);
    }
}

/// Convert a rendered page to an egui texture for preview.
fn page_to_texture(page: &RenderedPage, ctx: &egui::Context) -> Option<TextureHandle> {
    let options = lumenark_image::EncodeOptions {
        color: lumenark_image::OutputColor::new(&ExportColor::default()).ok()?,
        jpeg_quality: 85,
        is_lossless: false,
        bit_depth: lumenark_image::BitDepth::Eight,
        is_hdr: false,
    };
    let jpeg = lumenark_image::encode_image_to_memory(
        &page.image,
        &lumenark_image::Metadata::default(),
        lumenark_core::ImageFormat::Jpeg,
        options,
    )
    .ok()?;

    let decoded = image::load_from_memory(&jpeg).ok()?.to_rgba8();
    let size = [decoded.width() as usize, decoded.height() as usize];
    let color_image = ColorImage::from_rgba_unmultiplied(size, decoded.as_raw());
    Some(ctx.load_texture("print-preview", color_image, TextureOptions::LINEAR))
}

/// `is_last` is whether the preset was applied last, and `is_used` whether the settings did not
/// change since.
fn ui_own_print_preset(
    ui: &mut egui::Ui,
    preset: &PrintPreset,
    is_last: bool,
    is_used: bool,
    localization: &Localizer,
) -> Option<PrintPresetAction> {
    let mut action = None;
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.menu_button("…", |ui| {
            let update = egui::Button::new(localization.text(MessageId::PrintPresetUpdate));
            if ui.add_enabled(!is_used, update).clicked() {
                action = Some(PrintPresetAction::Update);
            }
            if ui
                .button(localization.text(MessageId::PrintPresetRenameMenu))
                .clicked()
            {
                action = Some(PrintPresetAction::Rename);
            }
            if ui
                .button(localization.text(MessageId::ActionDelete))
                .clicked()
            {
                action = Some(PrintPresetAction::Delete);
            }
        });
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let text = if is_last && !is_used {
                let args = MessageArgs::new().with("name", preset.name.as_str());
                localization.format(MessageId::PrintPresetChangedLabel, &args)
            } else {
                preset.name.clone()
            };
            let label = ui.add(egui::Button::selectable(is_used, text).truncate());
            if label
                .on_hover_text(if is_last && !is_used {
                    localization.text(MessageId::PrintPresetChangedHint)
                } else {
                    localization.text(MessageId::PrintPresetApplyHint)
                })
                .clicked()
            {
                action = Some(PrintPresetAction::Apply);
            }
        });
    });
    action
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::thumbnail_textures::ThumbnailTextures;
    use lumenark_catalog::Catalog;
    use lumenark_core::{ImageFormat, ImageRef};
    use lumenark_services::{Library, Thumbnails};

    #[test]
    fn test_messages_about_prints_are_complete() {
        let localization = Localizer::bootstrap();
        let (_, text) = print_progress_bar(&PrintProgress::default(), &localization);
        assert_eq!(text, "Preparing the pages");
        let count = |count: usize| {
            let args = MessageArgs::new().with("count", count);
            localization.format(MessageId::PrintEnlargeCount, &args)
        };
        assert_eq!(count(1), "Enlarges 1 photo");
        assert_eq!(count(3), "Enlarges 3 photos");
        let args = MessageArgs::new()
            .with("current", 2usize)
            .with("total", 5usize)
            .with("percent", "40");
        let text = localization.format(MessageId::PrintProgressPhotoPart, &args);
        assert_eq!(text, "Photo 2 of 5, 40%");
    }

    #[test]
    fn test_print_page_and_cell_messages_keep_their_english_text() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new()
            .with("current", 2usize)
            .with("total", 5usize);
        assert_eq!(
            localization.format(MessageId::PrintPageOf, &args),
            "Page 2 of 5"
        );
        let args = MessageArgs::new()
            .with("width", 50u64)
            .with("height", 75u64);
        assert_eq!(
            localization.format(MessageId::PrintCellSize, &args),
            "50×75 mm"
        );
        let args = MessageArgs::new().with("number", 3usize);
        assert_eq!(
            localization.format(MessageId::PrintPhotoNumber, &args),
            "Photo 3"
        );
        let args = MessageArgs::new().with("name", "Office printer");
        assert_eq!(
            localization.format(MessageId::PrintPrinterDefault, &args),
            "Office printer (default)"
        );
    }

    #[test]
    fn test_layout_template_labels_cover_every_variant() {
        let localization = Localizer::bootstrap();
        let cases = [
            (
                LayoutTemplate::SingleImage(SingleImageOptions::default()),
                "single-image",
                "Single Image",
            ),
            (
                LayoutTemplate::ContactSheet(ContactSheetOptions::default()),
                "contact-sheet",
                "Contact Sheet",
            ),
            (
                LayoutTemplate::PicturePackage(PicturePackageOptions::default()),
                "picture-package",
                "Picture Package",
            ),
        ];
        for (template, key, label) in &cases {
            assert_eq!(layout_template_key(template), *key);
            assert_eq!(layout_template_label(&localization, template), *label);
        }
    }

    #[test]
    fn test_alignment_and_orientation_labels_keep_their_english_text() {
        let localization = Localizer::bootstrap();
        for (alignment, key, label) in [
            (Alignment::Center, "center", "Center"),
            (Alignment::TopLeft, "top-left", "Top left"),
        ] {
            assert_eq!(alignment_key(alignment), key);
            assert_eq!(alignment_label(&localization, alignment), label);
        }
        for (orientation, key, label) in [
            (Orientation::Portrait, "portrait", "Portrait"),
            (Orientation::Landscape, "landscape", "Landscape"),
        ] {
            assert_eq!(orientation_key(orientation), key);
            assert_eq!(orientation_label(&localization, orientation), label);
        }
    }

    #[test]
    fn test_sharpening_labels_cover_every_choice() {
        let localization = Localizer::bootstrap();
        let cases = [
            (None, "none", "None"),
            (
                Some(OutputSharpening {
                    preset: SharpenPreset::Screen,
                    amount: 50.0,
                }),
                "screen",
                "Screen",
            ),
            (
                Some(OutputSharpening {
                    preset: SharpenPreset::PrintGlossy,
                    amount: 50.0,
                }),
                "print-glossy",
                "Print glossy",
            ),
            (
                Some(OutputSharpening {
                    preset: SharpenPreset::PrintMatte,
                    amount: 50.0,
                }),
                "print-matte",
                "Print matte",
            ),
        ];
        for (sharpening, key, label) in cases {
            assert_eq!(sharpening_key(sharpening), key);
            assert_eq!(sharpening_label(&localization, key), label);
        }
    }

    #[test]
    fn test_new_edits_are_printed() {
        let id = ImageId::new();
        let mut state = PrintState::new();
        state.set_photo_ids(vec![id]);
        state.photos_current = true;
        // The same photo again, for example after going to Develop.
        state.set_photo_ids(vec![id]);
        assert!(!state.photos_current);

        let graph = EditGraph::new(id);
        let image = lumenark_image::LinearImage::new(2, 2);
        let photo = PrintPhoto {
            photo: Arc::new(lumenark_image::Photo::new(image, None)),
            graph: graph.clone(),
            networks: None,
            texts: PrintTexts::default(),
        };
        let mut edited = graph.clone();
        edited.geometry.size = [0.5, 1.0];
        let stored = |stored| {
            vec![LoadedPhoto {
                id,
                stored,
                photo: photo.clone(),
            }]
        };
        assert!(take_unchanged(&mut stored(Some(graph.clone())), id, &edited).is_none());
        // It was open in Develop, so nobody knows which of its edits were stored.
        assert!(take_unchanged(&mut stored(None), id, &graph).is_none());
        assert!(take_unchanged(&mut stored(Some(graph.clone())), id, &graph).is_some());
    }

    #[test]
    fn test_missing_photos_are_counted() {
        let folder = tempfile::tempdir().unwrap();
        let catalog = Catalog::create(&folder.path().join("c.lumcat")).unwrap();
        let image = ImageRef::new("a.jpg".into(), 60, 40, ImageFormat::Jpeg, "a".into());
        catalog.insert_image(&image).unwrap();
        let id = image.id;
        let thumbnails = Thumbnails::new(folder.path().join("thumbnails"));
        let mut library = LibraryView::new(ThumbnailTextures::new(thumbnails));
        library.library = Library::load(&catalog).unwrap();
        library.refresh();
        library.select_photo(id);
        // The Library knows this already, but the user must still read it here.
        library.set_missing(id, true);
        let mut state = PrintState::new();
        state.set_photo_ids(photos_to_print(&library));
        assert_eq!(state.missing_photos(), 1);

        let text = Localizer::bootstrap().format(
            MessageId::PrintPhotosMissing,
            &MessageArgs::new().with("count", state.missing_photos()),
        );
        assert_eq!(text, "1 photo could not be loaded and will not be printed");
    }

    #[test]
    fn test_pdf_files_have_their_ending() {
        let folder = tempfile::tempdir().unwrap();
        let path = |name: &str| folder.path().join(name);
        assert_eq!(pdf_path(path("a.pdf")), path("a.pdf"));
        assert_eq!(pdf_path(path("a.PDF")), path("a.PDF"));
        assert_eq!(pdf_path(path("a 1.5")), path("a 1.5.pdf"));
        // Never replace a file without a question.
        std::fs::write(path("b.pdf"), "other").unwrap();
        assert_eq!(pdf_path(path("b")), path("b"));
    }

    #[test]
    fn test_caption_messages() {
        let localization = Localizer::bootstrap();
        let texts = [None].into_iter().chain(CaptionText::ALL.map(Some));
        let labels: Vec<_> = texts.map(|it| caption_label(&localization, it)).collect();
        assert_eq!(labels, ["None", "Title", "Caption", "File name"]);
        let count = |message, count: usize| {
            localization.format(message, &MessageArgs::new().with("count", count))
        };
        let missing = MessageId::PrintCaptionMissing;
        assert_eq!(count(missing, 1), "1 photo does not have this text");
        assert_eq!(count(missing, 2), "2 photos do not have this text");
        let unknown = count(MessageId::PrintCaptionUnknownCharacters, 1);
        assert!(unknown.starts_with("The text of 1 photo has"), "{unknown}");
    }

    #[test]
    fn test_margin_side_prefixes_keep_their_english_text() {
        let localization = Localizer::bootstrap();
        for (side, prefix) in [
            ("top", "T "),
            ("right", "R "),
            ("bottom", "B "),
            ("left", "L "),
        ] {
            let args = MessageArgs::new().with("side", side);
            assert_eq!(
                localization.format(MessageId::PrintMarginSide, &args),
                prefix
            );
        }
    }

    #[test]
    fn test_print_preset_messages_keep_their_english_text() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with("name", "My preset");
        assert_eq!(
            localization.format(MessageId::StatusPrintPresetDeleted, &args),
            "Deleted the print preset \"My preset\""
        );
        assert_eq!(
            localization.format(MessageId::StatusPrintPresetSaved, &args),
            "Saved the print preset \"My preset\""
        );
        assert_eq!(
            localization.format(MessageId::StatusPrintPresetRenamed, &args),
            "Renamed the print preset to \"My preset\""
        );
        assert_eq!(
            localization.format(MessageId::PrintPresetNewName, &args),
            "New name of \"My preset\""
        );
        assert_eq!(
            localization.format(MessageId::PrintPresetChangedLabel, &args),
            "* My preset"
        );
    }
}
