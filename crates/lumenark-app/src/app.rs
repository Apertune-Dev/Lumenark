//! Main application state and UI layout.
//!
//! This module only handles widgets, dialogs, and status messages. Workflows
//! live in `lumenark-services` so other frontends can share them.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::{egui, egui_wgpu};
use egui_dock::{DockArea, TabViewer};
use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::{AdjustmentKind, ImageFormat, ImageId, ImageRef};
use lumenark_services::{
    ExportJob, ExportOutcome, ImageSession, OverwritePolicy, Place, Renderer, ServiceError,
    Thumbnails, load_photo, open_loaded,
};
use tracing::{error, warn};

use crate::adjustments_panel::AdjustmentTools;
use crate::canvas::ImageCanvas;
use crate::histogram::HistogramView;
use crate::import_dialog::Import;
use crate::layers_panel::LayerSelection;
use crate::library_view::LibraryView;
use crate::mask_tools::{MaskTools, picked_position};
use crate::preview::PreviewTexture;
use crate::settings::{Screen, Settings, SettingsFile, Tab, default_dock};
use crate::tasks::{TaskResult, Tasks};
use crate::theme::{self, ThemePreset};
use crate::thumbnail_textures::ThumbnailTextures;

/// Seconds until edits that could not be saved are saved again.
const SAVE_RETRY_SECONDS: f64 = 5.0;

/// A main view, chosen with the module switcher.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Module {
    Library,
    Develop,
    Layers,
    Export,
}

/// Tab viewer that renders dockable panels.
///
/// Holds a mutable reference to the app. The dock state is taken out of
/// the app before creating the viewer, so there is no borrow conflict.
struct AppTabViewer<'a> {
    app: &'a mut LumenarkApp,
}

impl TabViewer for AppTabViewer<'_> {
    type Tab = Tab;

    fn id(&mut self, tab: &mut Tab) -> egui::Id {
        #[allow(deprecated)] // Id::new(hash) is the pattern recommended by egui_dock docs
        egui::Id::new(tab)
    }

    fn title(&mut self, tab: &mut Tab) -> egui::WidgetText {
        match tab {
            Tab::Tools => "Tools".into(),
            Tab::Layers => "Layers".into(),
        }
    }

    /// Nothing could bring a closed panel back.
    fn is_closeable(&self, _tab: &Tab) -> bool {
        false
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        match tab {
            Tab::Tools => {
                ui.add_space(8.0);
                ui.set_min_width(ui.available_width());
                match self.app.module {
                    Module::Develop => self.app.ui_develop_panel(ui),
                    Module::Layers => self.app.ui_layer_module(ui),
                    Module::Export => self.app.ui_export_panel(ui),
                    // It has panels of its own.
                    Module::Library => {}
                }
            }
            Tab::Layers => {
                self.app.ui_layers_panel(ui);
            }
        }
    }
}

/// Main application state.
pub struct LumenarkApp {
    /// The catalog database. `None` if it could not be opened.
    pub(crate) catalog: Option<Catalog>,
    /// The Library module.
    pub(crate) library: LibraryView,
    pub(crate) import: Import,
    /// The image being edited.
    pub(crate) session: Option<ImageSession>,
    /// Whether the session has edits that are not in the catalog yet.
    unsaved_edits: bool,
    /// When to try again after saving failed, in seconds since the start.
    save_retry_at: Option<f64>,
    /// The open photo and its virtual copies. Empty without a catalog.
    variants: Vec<ImageRef>,
    /// Number of images in the catalog.
    image_count: usize,
    /// The active module.
    module: Module,
    /// Renders previews and exports.
    pub(crate) renderer: Arc<Renderer>,
    /// The rendered preview of the session.
    preview: PreviewTexture,
    /// Histogram of the session.
    histogram: HistogramView,
    /// Zoom and pan of the canvas.
    canvas: ImageCanvas,
    /// Status message shown in the status bar.
    status_message: String,
    /// Whether a status message is an error.
    status_is_error: bool,
    pub(crate) settings: Settings,
    settings_file: SettingsFile,
    /// Whether the settings panel is open.
    settings_open: bool,
    /// Loads and exports photos in the background (ADR-006).
    pub(crate) tasks: Tasks,
    /// Number of the latest request to open a photo.
    latest_request: u64,
    /// The virtual copy to open with this request.
    requested_variant: Option<ImageId>,
    /// Selected layers in the layer stack.
    pub(crate) selection: LayerSelection,
    /// Controls for adjustments.
    pub(crate) adjustment_tools: AdjustmentTools,
    /// Tools for editing masks on the canvas.
    pub(crate) mask_tools: MaskTools,
    /// Whether to show the mask overlay on the canvas (hold `\`).
    show_mask_overlay: bool,
}

impl LumenarkApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> std::io::Result<Self> {
        let (settings_file, settings) = SettingsFile::load(settings_path());
        theme::apply_preset(&cc.egui_ctx, settings.theme);

        let mut app = Self {
            catalog: None,
            library: LibraryView::new(ThumbnailTextures::new(Thumbnails::new(thumbnail_path()))),
            import: Import::default(),
            session: None,
            unsaved_edits: false,
            save_retry_at: None,
            variants: Vec::new(),
            image_count: 0,
            module: Module::Library,
            renderer: Arc::new(create_renderer(&cc.egui_ctx, cc.wgpu_render_state.as_ref())),
            preview: PreviewTexture::new(cc.wgpu_render_state.clone()),
            histogram: HistogramView::default(),
            canvas: ImageCanvas::default(),
            status_message: "Ready".to_string(),
            status_is_error: false,
            settings,
            settings_file,
            settings_open: false,
            tasks: Tasks::new()?,
            latest_request: 0,
            requested_variant: None,
            selection: LayerSelection::default(),
            adjustment_tools: AdjustmentTools::default(),
            mask_tools: MaskTools::default(),
            show_mask_overlay: false,
        };

        match open_default_catalog() {
            Ok(catalog) => app.catalog = Some(catalog),
            Err(e) => app.show_error("Catalog unavailable, edits will not be saved", &e),
        }
        app.refresh_catalog_info();
        app.apply_screen();
        Ok(app)
    }

    /// Show photos with the colors of the screen that the user chose.
    fn apply_screen(&mut self) {
        let display = self.settings.screen.display().unwrap_or_else(|e| {
            self.show_error("Colors are shown as sRGB", &e);
            self.settings.screen = Screen::default();
            Default::default()
        });
        self.renderer.set_display(display);
        self.preview.invalidate();
        self.library.thumbnails.invalidate_all();
    }

    pub(crate) fn show_status(&mut self, message: impl Into<String>) {
        self.status_message = message.into();
        self.status_is_error = false;
    }

    /// Log an error and show it in the status bar.
    pub(crate) fn show_error(&mut self, context: &str, e: &dyn std::error::Error) {
        error!(error = %e, "{context}");
        self.status_message = format!("{context}: {e}");
        self.status_is_error = true;
    }

    /// Ask for an image file and open it.
    fn open_with_dialog(&mut self, ctx: &egui::Context) {
        // Some systems tell upper and lower case apart. Cameras use upper case.
        let lower = ImageFormat::SUPPORTED_EXTENSIONS.map(String::from);
        let upper = lower.clone().map(|extension| extension.to_uppercase());
        let extensions = [lower, upper].concat();
        let file = rfd::FileDialog::new()
            .add_filter("Photos", &extensions)
            .pick_file();

        if let Some(path) = file {
            self.open(ctx, path, None);
        }
    }

    /// Load an image in the background and show it when it is ready. Until then,
    /// and if it fails, the current image stays open. `variant` chooses one of its
    /// virtual copies.
    pub(crate) fn open(&mut self, ctx: &egui::Context, path: PathBuf, variant: Option<ImageId>) {
        self.latest_request += 1;
        if let Some(open) = self.session.as_ref().map(ImageSession::image_ref)
            && open.path == path
            && variant == Some(open.id)
        {
            self.set_module(Module::Develop);
            return;
        }
        self.requested_variant = variant;
        let request = self.latest_request;
        self.show_status(format!("Opening {}…", path.display()));

        let renderer = Arc::clone(&self.renderer);
        self.tasks.run(
            ctx,
            move || load_photo(&renderer, &path).map(Box::new),
            move |result| TaskResult::Loaded { request, result },
        );
    }

    /// Show results of background tasks.
    fn handle_finished_tasks(&mut self, ctx: &egui::Context) {
        while let Some(result) = self.tasks.next_result() {
            match result {
                // The user opened another photo in the meantime.
                TaskResult::Loaded { request, .. } if request != self.latest_request => {}
                TaskResult::Loaded {
                    result: Ok(photo), ..
                } => {
                    // Saves edits first, in case it is the same photo.
                    if !self.may_close_session() {
                        self.show_status("Ready");
                        continue;
                    }
                    match open_loaded(self.catalog.as_ref(), *photo, self.requested_variant) {
                        Ok(session) => {
                            let info = session.image_ref();
                            self.show_status(format!(
                                "Loaded: {} ({}x{})",
                                info.filename, info.width, info.height
                            ));
                            self.show_session(session);
                            if self.module == Module::Library {
                                self.set_module(Module::Develop);
                            }
                        }
                        Err(e) => self.show_error("Failed to open image", &e),
                    }
                }
                TaskResult::Loaded { result: Err(e), .. } => {
                    self.show_error("Failed to open image", e.as_ref());
                }
                TaskResult::Exported(Ok(outcome)) => self.show_status(match outcome {
                    ExportOutcome::Written(path) => format!("Exported: {}", path.display()),
                    ExportOutcome::Skipped(path) => {
                        format!("Not exported, file exists: {}", path.display())
                    }
                }),
                TaskResult::Exported(Err(e)) => self.show_error("Export failed", e.as_ref()),
                TaskResult::Imported(result) => self.finish_import(result),
                TaskResult::Devices(result) => self.show_devices(result),
                TaskResult::Thumbnail { id, result } => {
                    self.library.thumbnails.finish(ctx, id, result);
                }
            }
        }
    }

    /// Replace the open image.
    fn show_session(&mut self, session: ImageSession) {
        self.canvas.reset_view();
        self.histogram.reset();
        self.session = Some(session);
        self.show_other_edits();
    }

    /// Close the open photo if it was removed from the library. Its edits are gone.
    pub(crate) fn close_removed_photo(&mut self, removed: &[ImageId]) {
        let is_removed = |s: &ImageSession| removed.contains(&s.image_ref().id);
        if self.session.as_ref().is_some_and(is_removed) {
            self.session = None;
            self.unsaved_edits = false;
            self.histogram.reset();
            self.show_other_edits();
        }
    }

    /// Update everything that depends on the edits of the previous image or variant.
    fn show_other_edits(&mut self) {
        self.preview.invalidate();
        self.histogram.invalidate();
        self.select_layers(Vec::new());
        self.refresh_catalog_info();
    }

    /// Read what the UI shows about the catalog. Not needed in every frame.
    pub(crate) fn refresh_catalog_info(&mut self) {
        self.library.is_outdated = true;
        let Some(catalog) = &self.catalog else { return };
        let path = self.session.as_ref().map(|s| s.image_ref().path.clone());
        let variants = path.map_or(Ok(Vec::new()), |path| catalog.list_variants(&path));
        let result = variants.and_then(|variants| {
            self.variants = variants;
            self.image_count = catalog.count()?;
            Ok(())
        });
        if let Err(e) = result {
            self.show_error("Failed to read the catalog", &e);
        }
    }

    /// Switch to another module and bring the panel it is about to the front.
    pub(crate) fn set_module(&mut self, module: Module) {
        self.module = module;
        self.adjustment_tools.picks_grey = false;
        let tab = match module {
            Module::Library => return,
            Module::Layers => Tab::Layers,
            Module::Develop | Module::Export => Tab::Tools,
        };
        if let Some(path) = self.settings.dock.find_tab(&tab) {
            // Fails only for a tab that does not exist.
            let _ = self.settings.dock.set_active_tab(path);
        }
    }

    /// Write pending edits to the catalog. On failure they stay pending.
    fn save_edits(&mut self) -> Result<(), ServiceError> {
        if self.unsaved_edits
            && let (Some(catalog), Some(session)) = (&self.catalog, &self.session)
        {
            session.save(catalog)?;
            self.library.thumbnails.invalidate(session.image_ref().id);
            self.unsaved_edits = false;
        }
        Ok(())
    }

    /// Save after an edit. If that fails, tell the user and try again later.
    fn save_automatically(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        if self.save_retry_at.is_some_and(|time| now < time) {
            return;
        }
        let failed_before = self.save_retry_at.take().is_some();
        match self.save_edits() {
            Ok(()) if failed_before => self.show_status("Edits are saved again"),
            Ok(()) => {}
            Err(e) => {
                self.save_retry_at = Some(now + SAVE_RETRY_SECONDS);
                ctx.request_repaint_after(std::time::Duration::from_secs_f64(SAVE_RETRY_SECONDS));
                if !failed_before {
                    self.show_error("Failed to save edits, trying again", &e);
                }
            }
        }
    }

    /// Save edits before other ones are shown. If that fails, ask the user whether
    /// to lose them. Returns `false` if they must stay open.
    fn may_close_session(&mut self) -> bool {
        let Err(e) = self.save_edits() else {
            return true;
        };
        error!(error = %e, "Failed to save edits");
        let answer = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title("Lumenark")
            .set_description(format!(
                "Your latest edits could not be saved: {e}\n\nContinue and lose them?"
            ))
            .set_buttons(rfd::MessageButtons::YesNo)
            .show();
        let may_close = answer == rfd::MessageDialogResult::Yes;
        self.unsaved_edits = !may_close;
        may_close
    }

    /// Save edits, tell the user, and exit, because the window cannot be drawn.
    fn exit_after_device_loss(&mut self) -> ! {
        let saved = match self.save_edits() {
            Ok(()) if !self.unsaved_edits => "Your edits are saved.",
            _ => "Your latest edits could not be saved.",
        };
        // Drawn by the system, so it works without the graphics device.
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Lumenark")
            .set_description(format!(
                "The graphics card stopped responding, and Lumenark must close. \
                 {saved} Please start Lumenark again."
            ))
            .show();
        // A normal exit would draw another frame first, which can crash.
        std::process::exit(1)
    }

    /// Ask for a destination and export the image with edits applied.
    fn export_with_dialog(&mut self, ctx: &egui::Context) {
        let Some(session) = &self.session else {
            return;
        };

        let stem = Path::new(&session.image_ref().filename)
            .file_stem()
            .unwrap_or_default()
            .to_string_lossy();
        let file = rfd::FileDialog::new()
            .add_filter("JPEG", &["jpg", "jpeg"])
            .add_filter("PNG", &["png"])
            .add_filter("TIFF", &["tif", "tiff"])
            .set_file_name(format!("{stem}_edited.jpg"))
            .save_file();
        let Some(path) = file else { return };

        // The file dialog asks before replacing a file.
        let job = ExportJob::new(
            self.catalog.as_ref(),
            session,
            &path,
            self.settings.encode_options(),
            OverwritePolicy::Overwrite,
        );
        match job {
            Ok(job) => {
                self.show_status(format!("Exporting {}…", path.display()));
                let renderer = Arc::clone(&self.renderer);
                self.tasks
                    .run(ctx, move || job.run(&renderer), TaskResult::Exported);
            }
            Err(e) => self.show_error("Export failed", &e),
        }
    }

    /// Render the toolbar with the module switcher on the right.
    fn ui_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Lumenark")
                .on_hover_text(concat!("Version ", env!("CARGO_PKG_VERSION")));
            ui.separator();

            if ui.button("Open…").clicked() {
                self.open_with_dialog(ui.ctx());
            }

            let command = ui.ctx().format_modifiers(egui::Modifiers::COMMAND);
            // In the library, the user would not see what changes.
            let session = self.session.as_ref();
            let session = session.filter(|_| self.module != Module::Library);
            let can_undo = session.is_some_and(ImageSession::can_undo);
            let can_redo = session.is_some_and(ImageSession::can_redo);
            if ui
                .add_enabled(can_undo, egui::Button::new("Undo"))
                .on_hover_text(format!("{command}+Z"))
                .clicked()
            {
                self.travel(ImageSession::undo);
            }
            if ui
                .add_enabled(can_redo, egui::Button::new("Redo"))
                .on_hover_text(format!("{command}+Shift+Z"))
                .clicked()
            {
                self.travel(ImageSession::redo);
            }

            // Right to left, so the last module comes first.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("⚙").on_hover_text("Settings").clicked() {
                    self.settings_open = !self.settings_open;
                }
                for (module, name) in [
                    (Module::Export, "Export"),
                    (Module::Layers, "Layers"),
                    (Module::Develop, "Develop"),
                    (Module::Library, "Library"),
                ] {
                    if ui.selectable_label(self.module == module, name).clicked() {
                        self.set_module(module);
                    }
                }
            });
        });
    }

    fn save_settings(&mut self) {
        if let Err(e) = self.settings_file.save(&self.settings) {
            // Not worth a message on every click.
            warn!(error = %e, "Failed to save settings");
        }
    }

    /// Render the settings panel as an overlay window.
    fn ui_settings(&mut self, ctx: &egui::Context) {
        if !self.settings_open {
            return;
        }

        let mut open = self.settings_open;
        egui::Window::new("Settings")
            .open(&mut open)
            .collapsible(false)
            .resizable(false)
            .show(ctx, |ui| {
                ui.strong("Theme");
                ui.horizontal(|ui| {
                    for preset in ThemePreset::all() {
                        if ui
                            .selectable_label(self.settings.theme == *preset, preset.name())
                            .clicked()
                        {
                            self.settings.theme = *preset;
                            theme::apply_preset(ui.ctx(), *preset);
                        }
                    }
                });

                ui.separator();
                ui.strong("Export");
                self.settings.ui_export(ui, "settings");

                ui.separator();
                ui.strong("Screen");
                if self.settings.ui_screen(ui) {
                    self.apply_screen();
                }

                ui.separator();
                ui.strong("Panels");
                if ui.button("Restore layout").clicked() {
                    self.settings.dock = default_dock();
                }

                ui.separator();
                ui.label(format!("Version {}", env!("CARGO_PKG_VERSION")));
            });
        self.settings_open = open;
    }

    /// Render the variant (virtual copy) selector.
    ///
    /// Shows a dropdown when the current image has multiple variants,
    /// plus a button to create a new variant.
    fn ui_variant_selector(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else {
            return;
        };
        if self.catalog.is_none() {
            return;
        }
        let current_id = session.image_ref().id;
        let variants = self.variants.clone();

        if variants.len() <= 1 {
            // Only one variant — just show a "create copy" button
            ui.horizontal(|ui| {
                if ui
                    .small_button("+ Variant")
                    .on_hover_text("Create a virtual copy")
                    .clicked()
                {
                    self.create_variant();
                }
            });
            ui.separator();
            return;
        }

        ui.horizontal(|ui| {
            ui.strong("Variant");
            let current_label = variants
                .iter()
                .find(|v| v.id == current_id)
                .map(|v| format!("#{}", v.variant))
                .unwrap_or_else(|| "#0".to_string());

            egui::ComboBox::from_id_salt("variant_selector")
                .selected_text(&current_label)
                .show_ui(ui, |ui| {
                    for variant in &variants {
                        let label = if variant.variant == 0 {
                            "Original".to_string()
                        } else {
                            format!("Copy {}", variant.variant)
                        };
                        if ui
                            .selectable_label(variant.id == current_id, &label)
                            .clicked()
                            && variant.id != current_id
                        {
                            self.switch_variant(variant.id);
                        }
                    }
                });

            if ui
                .small_button("+")
                .on_hover_text("Create a virtual copy")
                .clicked()
            {
                self.create_variant();
            }
        });
        ui.separator();
    }

    /// Create a new virtual copy of the current image.
    fn create_variant(&mut self) {
        if !self.may_close_session() {
            return;
        }
        let (Some(session), Some(catalog)) = (&self.session, &self.catalog) else {
            return;
        };

        match catalog.create_variant(session.image_ref().id) {
            Ok(new_ref) => {
                self.show_status(format!("Created variant #{}", new_ref.variant));
                self.switch_variant(new_ref.id);
            }
            Err(e) => self.show_error("Failed to create variant", &e),
        }
    }

    /// Switch to a different variant of the current image.
    fn switch_variant(&mut self, id: lumenark_core::ImageId) {
        if !self.may_close_session() {
            return;
        }
        let (Some(session), Some(catalog)) = (&mut self.session, &self.catalog) else {
            return;
        };

        match catalog.get_image(id) {
            Ok((image_ref, graph)) => {
                self.status_message = format!("Switched to variant #{}", image_ref.variant);
                self.status_is_error = false;
                // The photo is the same, so there is no need to load it again.
                session.replace_graph(image_ref, graph);
                self.show_other_edits();
            }
            Err(e) => self.show_error("Failed to load variant", &e),
        }
    }

    /// Render the histogram with a separator below.
    fn ui_histogram(&mut self, ui: &mut egui::Ui) {
        if let Some(session) = &self.session
            && let Err(e) = self.histogram.update(ui.ctx(), &self.renderer, session)
        {
            self.show_error("Failed to calculate histogram", &e);
        }
        self.histogram.ui(ui);
        ui.separator();
    }

    /// Render the tools of the Layers module: everything about the selected layer.
    fn ui_layer_module(&mut self, ui: &mut egui::Ui) {
        self.ui_histogram(ui);
        self.ui_layer_settings(ui);
    }

    /// Render the Develop panel: adjustments to the whole image.
    fn ui_develop_panel(&mut self, ui: &mut egui::Ui) {
        // Variant selector — shown when the image has virtual copies
        self.ui_variant_selector(ui);

        self.ui_histogram(ui);

        if let Some(session) = &mut self.session {
            let mut adjustments = session.graph().base.clone();
            if self.adjustment_tools.ui_background(ui, &mut adjustments) {
                session.set_adjustments(adjustments);
                self.mark_edits_dirty();
            }
        }

        if let Some(session) = &self.session {
            let image_ref = session.image_ref();
            ui.separator();
            ui.strong("Info");
            ui.label(format!("File: {}", image_ref.filename));
            ui.label(format!("Size: {}×{}", image_ref.width, image_ref.height));
            ui.label(format!("Format: {}", image_ref.format));
        }
    }

    /// Undo or redo. `step` returns whether it changed anything.
    fn travel(&mut self, step: impl FnOnce(&mut ImageSession) -> bool) {
        if let Some(session) = &mut self.session
            && step(session)
        {
            self.selection.retain_existing(session);
            self.mark_edits_dirty();
        }
    }

    pub(crate) fn mark_edits_dirty(&mut self) {
        self.unsaved_edits = true;
        self.preview.invalidate();
        self.histogram.invalidate();
    }

    /// Render the Export panel.
    fn ui_export_panel(&mut self, ui: &mut egui::Ui) {
        ui.strong("File");
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            self.settings.ui_export(ui, "panel");
            ui.add_space(8.0);
            if ui.button("Export…").clicked() {
                self.export_with_dialog(ui.ctx());
            }
        });
    }

    /// Handle global keyboard shortcuts.
    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        // Letters belong to a text field while the user types in it.
        if ctx.text_edit_focused() {
            self.show_mask_overlay = false;
            return;
        }
        // Keys must not change photos behind a dialog.
        if ctx.memory(|memory| memory.top_modal_layer().is_some()) {
            return;
        }
        if self.module == Module::Library {
            self.handle_library_shortcuts(ctx);
            return;
        }
        self.show_mask_overlay = ctx.input(|i| i.key_down(egui::Key::Backslash));

        let shift = egui::Modifiers::COMMAND | egui::Modifiers::SHIFT;
        let command = egui::Modifiers::COMMAND;
        let none = egui::Modifiers::NONE;
        let pressed = |modifiers, key| ctx.input_mut(|i| i.consume_key(modifiers, key));

        // Extra modifiers are ignored, so the ones with Shift come first.
        if pressed(shift, egui::Key::Z) || pressed(command, egui::Key::Y) {
            self.travel(ImageSession::redo);
        } else if pressed(command, egui::Key::Z) {
            self.travel(ImageSession::undo);
        } else if pressed(shift, egui::Key::N) {
            self.add_adjustment_layer(AdjustmentKind::Light);
        }

        // Elsewhere, the selected layers may not be visible.
        if self.module != Module::Layers {
            return;
        }
        // Apple keyboards have Backspace where others have Delete.
        let is_mac = ctx.os() == egui::os::OperatingSystem::Mac;
        if pressed(shift, egui::Key::G) {
            self.ungroup_selected_layers();
        } else if pressed(command, egui::Key::G) {
            self.group_selected_layers();
        } else if pressed(command, egui::Key::J) {
            self.duplicate_selected_layers();
        } else if pressed(none, egui::Key::Delete)
            || (is_mac && pressed(none, egui::Key::Backspace))
        {
            self.delete_selected_layers();
        } else if pressed(none, egui::Key::OpenBracket) {
            self.mask_tools.brush.change_size(-0.01);
        } else if pressed(none, egui::Key::CloseBracket) {
            self.mask_tools.brush.change_size(0.01);
        }
    }

    /// Render the canvas with the visible part of the image, and the tools for
    /// the selected layer's mask on top.
    fn ui_canvas(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else {
            ImageCanvas::ui_empty(ui);
            return;
        };

        let area = ui.available_rect_before_wrap();
        let image_size = session.size();
        let edited_layer = match self.module {
            Module::Layers => self.selection.primary(),
            Module::Library | Module::Develop | Module::Export => None,
        };
        let shown_mask =
            edited_layer.filter(|_| self.show_mask_overlay || self.mask_tools.show_mask);

        let ctx = ui.ctx().clone();
        let mut result = Ok(());
        self.canvas.ui(ui, image_size, |view| {
            result = self
                .preview
                .update(&ctx, &self.renderer, session, view, shown_mask);
            self.preview.texture()
        });
        if let Err(e) = result {
            self.show_error("Failed to update preview", &e);
        }

        let photo = self.canvas.image_rect(area, image_size);
        if let Some((session, layer)) = self.session.as_mut().zip(edited_layer) {
            match self.mask_tools.ui(ui, area, photo, session, layer) {
                Ok(outcome) => {
                    self.canvas.pan_by(outcome.pan);
                    if outcome.changed {
                        self.mark_edits_dirty();
                        // The photo was drawn before the change.
                        ctx.request_repaint();
                    }
                }
                Err(e) => self.show_error("Failed to edit mask", &e),
            }
        }
        if self.module == Module::Develop
            && self.adjustment_tools.picks_grey
            && let Some(position) = picked_position(ui, area, photo)
        {
            self.pick_white_balance(position);
            ctx.request_repaint();
        }
        self.canvas.ui_zoom(ui, area, image_size);
    }

    fn pick_white_balance(&mut self, position: [f32; 2]) {
        let Some(session) = &mut self.session else {
            return;
        };
        if session.pick_white_balance(position) {
            self.adjustment_tools.picks_grey = false;
            self.mark_edits_dirty();
            self.show_status("White balance set");
        } else {
            self.show_status("Too dark to see a color there. Click on a brighter grey");
        }
    }

    /// Render the photo with the panels for editing it.
    fn ui_editor(&mut self, ui: &mut egui::Ui) {
        // Right side dock: Tools and Layers panels (resizable, dockable within).
        egui::Panel::right("side_dock")
            .default_size(300.0)
            .size_range(200.0..=500.0)
            .resizable(true)
            .show(ui, |ui| {
                let mut dock_state = std::mem::replace(&mut self.settings.dock, default_dock());
                {
                    let mut viewer = AppTabViewer { app: self };
                    DockArea::new(&mut dock_state)
                        .show_close_buttons(false)
                        .show_leaf_close_all_buttons(false)
                        .show_inside(ui, &mut viewer);
                }
                self.settings.dock = dock_state;
            });

        // Central panel: the image canvas. Fixed — never moves or closes.
        // Must be added LAST, after all other panels.
        egui::CentralPanel::default().show(ui, |ui| {
            self.ui_canvas(ui);
        });
    }

    /// Render the status bar.
    fn ui_status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let color = if self.status_is_error {
                egui::Color32::RED
            } else {
                ui.visuals().weak_text_color()
            };
            ui.colored_label(color, &self.status_message);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.tasks.is_busy() {
                    ui.spinner();
                }
                self.ui_import_progress(ui);
                if self.catalog.is_some() {
                    let count = self
                        .image_count
                        .max(self.library.library.count(Place::AllPhotos));
                    ui.label(format!(
                        "{} image{}",
                        count,
                        if count == 1 { "" } else { "s" }
                    ));
                }
            });
        });
    }
}

/// Render on the GPU that draws the window.
fn create_renderer(ctx: &egui::Context, state: Option<&egui_wgpu::RenderState>) -> Renderer {
    let Some(state) = state else {
        return Renderer::cpu();
    };
    // The default is to panic. After a device loss, that would happen before the
    // app can save edits and inform the user.
    state
        .device
        .on_uncaptured_error(Arc::new(|e| error!(error = %e, "Graphics error")));

    let ctx = ctx.clone();
    Renderer::for_window(
        &state.adapter.get_info(),
        state.device.clone(),
        state.queue.clone(),
        // Run `ui` soon, which handles the loss.
        move || ctx.request_repaint(),
    )
}

/// Open the default catalog. The app was called Apertune before, so edits saved
/// under that name are copied on the first start.
fn open_default_catalog() -> Result<Catalog, CatalogError> {
    Catalog::open_or_copy(
        &catalog_path("lumenark", "lumcat"),
        &catalog_path("apertune", "apcat"),
    )
}

/// Location of an app's default catalog in the user's data directory.
fn catalog_path(app: &str, extension: &str) -> PathBuf {
    directories::ProjectDirs::from("dev", app, app)
        .map(|dirs| dirs.data_dir().join(format!("default.{extension}")))
        .unwrap_or_else(|| PathBuf::from(format!("{app}.{extension}")))
}

/// Location of thumbnails in the user's cache directory.
fn thumbnail_path() -> PathBuf {
    directories::ProjectDirs::from("dev", "lumenark", "lumenark")
        .map(|dirs| dirs.cache_dir().join("thumbnails"))
        .unwrap_or_else(|| std::env::temp_dir().join("lumenark-thumbnails"))
}

/// Location of the settings in the user's configuration directory.
fn settings_path() -> PathBuf {
    directories::ProjectDirs::from("dev", "lumenark", "lumenark")
        .map(|dirs| dirs.config_dir().join("settings.json"))
        .unwrap_or_else(|| PathBuf::from("lumenark-settings.json"))
}

impl eframe::App for LumenarkApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();

        self.handle_finished_tasks(ctx);

        // Keyboard shortcuts.
        self.handle_keyboard_shortcuts(ctx);

        #[cfg(debug_assertions)]
        {
            if self.renderer.reload_changed_shaders() {
                self.preview.invalidate();
                self.histogram.invalidate();
            }
            // Check again even without user input.
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }

        // Toolbar at top
        egui::Panel::top("toolbar").show(ui, |ui| {
            ui.add_space(4.0);
            self.ui_toolbar(ui);
            ui.add_space(4.0);
        });

        // Status bar at bottom
        egui::Panel::bottom("status").show(ui, |ui| {
            ui.add_space(2.0);
            self.ui_status_bar(ui);
            ui.add_space(2.0);
        });

        if self.module == Module::Library {
            self.ui_library(ui);
        } else {
            self.ui_editor(ui);
        }
        self.ui_import(ctx);

        // Settings overlay window
        self.ui_settings(ctx);

        if self.renderer.is_device_lost() {
            self.exit_after_device_loss();
        }
        if let Some(notice) = self.renderer.take_notice() {
            self.status_message = format!("{} — {notice}", self.status_message);
        }

        // Save when the user lets go, not on every step of a drag. That is also
        // what one undo step contains.
        if !ctx.input(|i| i.pointer.any_down()) {
            if let Some(session) = &mut self.session {
                session.finish_step();
            }
            self.save_automatically(ctx);
        }
        // Every setting is changed with the mouse.
        if ctx.input(|i| i.pointer.any_released()) {
            self.save_settings();
        }
    }

    fn on_exit(&mut self) {
        // The app ends once all tasks have.
        self.import.cancel();
        self.save_settings();
        if let Err(e) = self.save_edits() {
            error!(error = %e, "Failed to save edits");
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Lumenark")
                .set_description(format!("Your latest edits could not be saved: {e}"))
                .show();
        }
    }
}

impl Drop for LumenarkApp {
    /// Save edits even if the app ends because of a panic.
    fn drop(&mut self) {
        if let Err(e) = self.save_edits() {
            error!(error = %e, "Failed to save edits");
        }
    }
}
