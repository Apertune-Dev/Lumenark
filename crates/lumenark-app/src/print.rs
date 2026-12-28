//! The Print module: compose photos on a page and save as PDF.
//!
//! The settings panel chooses the layout, page setup, color, and
//! sharpening. The central area shows a preview of the composed pages.
//! A filmstrip at the bottom shows the photos to print, from the Library
//! selection or the open photo in Develop. "Save as PDF" and "Print" render at
//! full print resolution on another thread.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, ColorImage, TextureHandle, TextureOptions, Vec2};
use lumenark_core::{ExportColor, ImageId, OutputSharpening, SharpenPreset};
use lumenark_services::{
    Alignment, ContactSheetOptions, LayoutTemplate, Orientation, PaperSize, PhotoSize,
    PicturePackageOptions, PrintBackend, PrintPhoto, PrintPreset, PrintProgress, PrintRun,
    PrintSettings, PrintTarget, PrinterInfo, RenderedPage, SingleImageOptions,
    builtin_print_presets, compute_placements, find_print_preset, load_photo, open_loaded,
    photos_to_enlarge, platform_backend, render_preview,
};
use tracing::error;

use crate::app::{LumenarkApp, Module};
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// DPI for the on-screen preview. Lower than the print DPI for speed.
const PREVIEW_DPI: f64 = 72.0;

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

/// State of the Print module.
pub(crate) struct PrintState {
    /// The current print settings.
    pub settings: PrintSettings,
    /// Preview textures, one per page, rendered at [`PREVIEW_DPI`].
    preview_textures: Vec<TextureHandle>,
    /// Whether the preview needs re-rendering.
    dirty: bool,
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
    loaded_photos: Vec<PrintPhoto>,
    /// Whether the loaded photos match `photo_ids`.
    photos_current: bool,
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

    /// Set the photos to print and mark them as needing loading.
    pub(crate) fn set_photo_ids(&mut self, ids: Vec<ImageId>) {
        if self.photo_ids != ids {
            self.photo_ids = ids;
            self.photos_current = false;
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
            let selected = self.library.with_originals(self.library.selected());
            selected
                .into_iter()
                .filter(|id| !self.library.is_missing(*id))
                .collect()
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
        self.print_state.loaded_photos.clear();
        self.print_state.photos_current = true;

        let Some(catalog) = &self.catalog else {
            return;
        };

        for &id in &self.print_state.photo_ids {
            // Use the open session if it matches, to avoid reloading.
            if let Some(session) = &self.session
                && session.image_ref().id == id
            {
                self.print_state.loaded_photos.push(session.print_photo());
                continue;
            }
            // Load from the catalog.
            let Ok((image, _graph)) = catalog.get_image(id) else {
                continue;
            };
            if !image.path.exists() {
                continue;
            }
            match load_photo(&self.renderer, &image.path)
                .and_then(|loaded| open_loaded(Some(catalog), loaded, Some(id)))
            {
                Ok(session) => {
                    self.print_state.loaded_photos.push(session.print_photo());
                }
                Err(error) => {
                    tracing::warn!(%error, ?id, "Failed to load photo for printing");
                }
            }
        }
    }

    /// Render the Print module.
    pub(crate) fn ui_print(&mut self, ui: &mut egui::Ui) {
        self.load_print_photos();
        let photos = self.print_state.loaded_photos.clone();

        if photos.is_empty() {
            ui.centered_and_justified(|ui| {
                if self.print_state.photo_ids.is_empty() {
                    ui.weak("Select photos in the Library or open one in Develop to print.");
                } else {
                    ui.weak("Could not load the selected photos.");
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

        egui::CentralPanel::default().show(ui, |ui| {
            self.ui_print_preview(ui, &photos);
            ui.add_space(8.0);
            ui.separator();
            ui.add_space(4.0);
            self.ui_print_filmstrip(ui);
        });
    }

    /// Filmstrip of the photos to print, with thumbnails.
    fn ui_print_filmstrip(&mut self, ui: &mut egui::Ui) {
        let ids = self.print_state.photo_ids.clone();
        if ids.is_empty() {
            return;
        }

        ui.horizontal(|ui| {
            ui.strong("Photos to print:");
            ui.label(format!("{}", ids.len()));
        });
        ui.add_space(4.0);

        let thumb_size = 64.0;
        egui::ScrollArea::horizontal().show(ui, |ui| {
            ui.horizontal(|ui| {
                for (index, &id) in ids.iter().enumerate() {
                    let is_current =
                        self.photo_index_for_page(self.print_state.current_page) == Some(index);
                    let available = ui.available_size();
                    let size = Vec2::new(thumb_size, thumb_size.min(available.y));

                    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());

                    // Draw the thumbnail or a placeholder.
                    if let Some(texture) = self.library.thumbnails.get(id) {
                        ui.painter().image(
                            texture.id(),
                            rect,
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
                        response.show_tooltip_ui(|ui| {
                            ui.label(format!("Photo {}", index + 1));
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
        let settings = &self.print_state.settings;
        let aspects: Vec<(u32, u32)> = self
            .print_state
            .loaded_photos
            .iter()
            .map(|p| p.dimensions())
            .collect();
        let pages = compute_placements(&settings.template, &settings.setup, &aspects);
        pages
            .get(page)
            .and_then(|placements| placements.first())
            .map(|p| p.photo_index)
    }

    /// Which page contains the given photo index, for filmstrip navigation.
    fn page_for_photo(&self, photo_index: usize) -> Option<usize> {
        let settings = &self.print_state.settings;
        let aspects: Vec<(u32, u32)> = self
            .print_state
            .loaded_photos
            .iter()
            .map(|p| p.dimensions())
            .collect();
        let pages = compute_placements(&settings.template, &settings.setup, &aspects);
        pages
            .iter()
            .position(|placements| placements.iter().any(|p| p.photo_index == photo_index))
    }

    fn ui_print_settings(&mut self, ui: &mut egui::Ui, photos: &[PrintPhoto]) {
        let mut changed = false;
        changed |= self.ui_print_presets(ui);
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        changed |= self.ui_print_layout(ui);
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
            if ui.button("Save as PDF…").clicked() {
                self.save_print_pdf(ui.ctx(), photos);
            }
            let can_print = self.print_state.selected_printer.is_some();
            if ui
                .add_enabled(can_print, egui::Button::new("Print"))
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
        ui.strong("Presets");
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
                    ui.strong("My presets");
                    ui.add_space(4.0);
                }

                let mut chosen: Option<(String, PrintPresetAction)> = None;
                for preset in self.print_presets.presets() {
                    let is_last = self.print_state.preset.as_ref() == Some(&preset.name);
                    let is_used = is_last && preset.is_used_in(&current);
                    if let Some(action) = ui_own_print_preset(ui, preset, is_last, is_used) {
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
            .button("Save as preset…")
            .on_hover_text("Save the current settings to use them again")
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
                    Ok(()) => self.show_status(format!("Deleted the print preset \"{name}\"")),
                    Err(e) => self.show_error("Failed to save presets", &e),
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
            Ok(()) => self.show_status(format!("Saved the print preset \"{name}\"")),
            Err(e) => self.show_error("Failed to save presets", &e),
        }
        self.print_state.preset = Some(name);
    }

    fn ui_print_preset_dialog(&mut self, ui: &mut egui::Ui) -> bool {
        let Some(dialog) = &mut self.print_state.preset_dialog else {
            return false;
        };
        ui.label(match &dialog.renamed {
            Some(name) => format!("New name of \"{name}\""),
            None => "Name of the preset".to_string(),
        });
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
            ui.colored_label(ui.visuals().warn_fg_color, "Another preset has this name");
        }
        let is_valid = !name.is_empty() && !is_builtin && !(is_rename && is_own && !is_same);
        let text = match (is_rename, is_own) {
            (true, _) => "Rename",
            (false, true) => "Replace",
            (false, false) => "Save",
        };
        let (mut is_done, mut is_cancelled) = (false, false);
        ui.horizontal(|ui| {
            is_done = ui.add_enabled(is_valid, egui::Button::new(text)).clicked();
            is_cancelled = ui.button("Cancel").clicked();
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
            self.show_status(format!("Renamed the print preset to \"{name}\""));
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
                    self.print_state.status = Some(StatusMessage::legacy(
                        &self.localization,
                        error.to_string(),
                        true,
                    ));
                }
            }
        }

        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.strong("Printer");
        ui.add_space(4.0);

        if self.print_state.printers.is_empty() {
            ui.weak("No printers found. Save as PDF instead.");
            return;
        }

        let selected_name = self
            .print_state
            .selected_printer
            .and_then(|i| self.print_state.printers.get(i))
            .map(|p| p.name.as_str())
            .unwrap_or("Choose a printer");

        egui::ComboBox::from_label("Printer")
            .selected_text(selected_name)
            .show_ui(ui, |ui| {
                for (index, printer) in self.print_state.printers.iter().enumerate() {
                    let label = if printer.is_default {
                        format!("{} (default)", printer.name)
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

        ui.horizontal(|ui| {
            ui.label("Copies:");
            ui.add(egui::DragValue::new(&mut self.print_state.copies).range(1..=99));
        });
    }

    /// Layout template and its options. Returns whether anything changed.
    fn ui_print_layout(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.strong("Layout");
        ui.add_space(4.0);

        let current_name = match &self.print_state.settings.template {
            LayoutTemplate::SingleImage(_) => "Single Image",
            LayoutTemplate::ContactSheet(_) => "Contact Sheet",
            LayoutTemplate::PicturePackage(_) => "Picture Package",
        };
        egui::ComboBox::from_label("Template")
            .selected_text(current_name)
            .show_ui(ui, |ui| {
                changed |= ui
                    .selectable_value(
                        &mut self.print_state.settings.template,
                        LayoutTemplate::SingleImage(SingleImageOptions::default()),
                        "Single Image",
                    )
                    .changed();
                changed |= ui
                    .selectable_value(
                        &mut self.print_state.settings.template,
                        LayoutTemplate::ContactSheet(ContactSheetOptions::default()),
                        "Contact Sheet",
                    )
                    .changed();
                changed |= ui
                    .selectable_value(
                        &mut self.print_state.settings.template,
                        LayoutTemplate::PicturePackage(PicturePackageOptions::default()),
                        "Picture Package",
                    )
                    .changed();
            });

        match &mut self.print_state.settings.template {
            LayoutTemplate::SingleImage(options) => {
                changed |= ui
                    .toggle(&mut options.rotate_to_fit, "Rotate to fit")
                    .changed();
                egui::ComboBox::from_label("Alignment")
                    .selected_text(match options.alignment {
                        Alignment::Center => "Center",
                        Alignment::TopLeft => "Top left",
                    })
                    .show_ui(ui, |ui| {
                        changed |= ui
                            .selectable_value(&mut options.alignment, Alignment::Center, "Center")
                            .changed();
                        changed |= ui
                            .selectable_value(
                                &mut options.alignment,
                                Alignment::TopLeft,
                                "Top left",
                            )
                            .changed();
                    });
            }
            LayoutTemplate::ContactSheet(options) => {
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut options.rows)
                            .range(1..=10)
                            .prefix("Rows: "),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut options.columns)
                            .range(1..=10)
                            .prefix("Columns: "),
                    )
                    .changed();
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut options.spacing_mm)
                            .range(0.0..=50.0)
                            .prefix("Spacing: ")
                            .suffix(" mm"),
                    )
                    .changed();
            }
            LayoutTemplate::PicturePackage(options) => {
                ui.label("Cells:");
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
                        egui::ComboBox::from_id_salt(format!("pkg_size_{index}"))
                            .selected_text(format!(
                                "{}×{} mm",
                                size.width_mm as u32, size.height_mm as u32
                            ))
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
                if ui.small_button("+ Add cell").clicked() {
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
                            .prefix("Spacing: ")
                            .suffix(" mm"),
                    )
                    .changed();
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
        ui.strong("Page");
        ui.add_space(4.0);

        let paper_name = PaperSize::BUILT_IN
            .iter()
            .find(|(_, size)| *size == self.print_state.settings.setup.paper)
            .map(|(name, _)| *name)
            .unwrap_or("Custom");
        egui::ComboBox::from_label("Paper")
            .selected_text(paper_name)
            .show_ui(ui, |ui| {
                for (name, size) in PaperSize::BUILT_IN {
                    changed |= ui
                        .selectable_value(&mut self.print_state.settings.setup.paper, size, name)
                        .changed();
                }
            });

        egui::ComboBox::from_label("Orientation")
            .selected_text(match self.print_state.settings.setup.orientation {
                Orientation::Portrait => "Portrait",
                Orientation::Landscape => "Landscape",
            })
            .show_ui(ui, |ui| {
                changed |= ui
                    .selectable_value(
                        &mut self.print_state.settings.setup.orientation,
                        Orientation::Portrait,
                        "Portrait",
                    )
                    .changed();
                changed |= ui
                    .selectable_value(
                        &mut self.print_state.settings.setup.orientation,
                        Orientation::Landscape,
                        "Landscape",
                    )
                    .changed();
            });

        let mut margins = self.print_state.settings.setup.margins_mm;
        ui.horizontal(|ui| {
            ui.label("Margins (mm):");
            for (index, prefix) in ["T ", "R ", "B ", "L "].iter().enumerate() {
                changed |= ui
                    .add(
                        egui::DragValue::new(&mut margins[index])
                            .range(0.0..=50.0)
                            .prefix(*prefix),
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

    /// DPI and print sharpening. Returns whether anything changed.
    fn ui_print_output(&mut self, ui: &mut egui::Ui) -> bool {
        let mut changed = false;
        ui.add_space(8.0);
        ui.separator();
        ui.add_space(4.0);
        ui.strong("Output");
        ui.add_space(4.0);

        changed |= ui
            .add(
                egui::DragValue::new(&mut self.print_state.settings.dpi)
                    .range(72.0..=600.0)
                    .prefix("DPI: "),
            )
            .changed();

        changed |= self.ui_print_sharpening(ui);
        changed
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
        let current_label = match &self.print_state.settings.sharpening {
            None => "None",
            Some(s) if s.preset == SharpenPreset::PrintGlossy => "Print glossy",
            Some(s) if s.preset == SharpenPreset::PrintMatte => "Print matte",
            Some(_) => "Screen",
        };

        egui::ComboBox::from_label("Sharpening")
            .selected_text(current_label)
            .show_ui(ui, |ui| {
                if ui
                    .selectable_label(current_label == "None", "None")
                    .clicked()
                {
                    self.print_state.settings.sharpening = None;
                    changed = true;
                }
                for (preset, label) in [
                    (SharpenPreset::PrintGlossy, "Print glossy"),
                    (SharpenPreset::PrintMatte, "Print matte"),
                ] {
                    if ui.selectable_label(current_label == label, label).clicked() {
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
                .add(egui::Slider::new(&mut sharpening.amount, 0.0..=100.0).text("Amount"))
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
                ui.weak("Nothing to preview.");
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
                ui.label(format!(
                    "Page {} of {}",
                    self.print_state.current_page + 1,
                    page_count
                ));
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
                ui.toggle(&mut self.print_state.show_guides, "Guides");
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
                let aspects: Vec<(u32, u32)> = photos.iter().map(|p| p.dimensions()).collect();
                self.paint_print_guides(ui, rect, display_size, &aspects);
            }
        });
    }

    /// Draw margin and cell borders on the preview.
    fn paint_print_guides(
        &self,
        ui: &mut egui::Ui,
        rect: egui::Rect,
        display_size: Vec2,
        photo_aspects: &[(u32, u32)],
    ) {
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

        // Cell borders for the current layout.
        let pages = compute_placements(&settings.template, &settings.setup, photo_aspects);
        let Some(placements) = pages.first() else {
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
            .add_filter("PDF", &["pdf"])
            .save_file()
        else {
            return;
        };
        let shown = path.display().to_string();
        let args = MessageArgs::new().with("path", shown.as_str());
        let done = self.print_message(MessageId::StatusPrintSaved, &args);
        self.start_print(ctx, photos, PrintTarget::Pdf(path), done);
    }

    /// Send the pages at full print resolution to the selected printer.
    fn submit_print_job(&mut self, ctx: &egui::Context, photos: &[PrintPhoto]) {
        let Some(printer_index) = self.print_state.selected_printer else {
            self.print_state.status = Some(StatusMessage::legacy(
                &self.localization,
                "Choose a printer first.".to_string(),
                true,
            ));
            return;
        };
        let Some(printer) = self.print_state.printers.get(printer_index) else {
            self.print_state.status = Some(StatusMessage::legacy(
                &self.localization,
                "The printer is gone. Choose another.".to_string(),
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
) -> Option<PrintPresetAction> {
    let mut action = None;
    let size = egui::vec2(ui.available_width(), ui.spacing().interact_size.y);
    let layout = egui::Layout::right_to_left(egui::Align::Center);
    ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.menu_button("…", |ui| {
            let update = egui::Button::new("Update with current settings");
            if ui.add_enabled(!is_used, update).clicked() {
                action = Some(PrintPresetAction::Update);
            }
            if ui.button("Rename…").clicked() {
                action = Some(PrintPresetAction::Rename);
            }
            if ui.button("Delete").clicked() {
                action = Some(PrintPresetAction::Delete);
            }
        });
        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
            let mut text = preset.name.clone();
            if is_last && !is_used {
                text.insert_str(0, "* ");
            }
            let label = ui.add(egui::Button::selectable(is_used, text).truncate());
            if label
                .on_hover_text(if is_last && !is_used {
                    "The settings changed since. Click to use the preset again."
                } else {
                    "Click to apply this preset"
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
}
