//! Main application state and UI layout.
//!
//! This module only handles widgets, dialogs, and status messages. Workflows
//! live in `lumenark-services` so other frontends can share them.

use std::path::PathBuf;
use std::sync::Arc;

use eframe::{egui, egui_wgpu};
use egui_dock::{DockArea, TabViewer};
use lumenark_catalog::Catalog;
use lumenark_core::{Adjustments, ImageFormat, ImageId, ImageRef, LayerId, LayerType};
use lumenark_services::{
    AddOns, AppFiles, History, ImageSession, ImportReport, LoadedPhoto, Place, Renderer,
    ServiceError, Shown, Thumbnails, open_loaded, photo_path, use_starting_detail,
    use_starting_lens,
};
use serde::{Deserialize, Serialize};
use tracing::{error, warn};

use crate::backup_window::BackupWindow;
use crate::develop::adjustments_panel::AdjustmentTools;
use crate::develop::canvas::ImageCanvas;
use crate::develop::crop_tool::CropTool;
use crate::develop::filmstrip;
use crate::develop::focus_mode::{FocusMode, show_panel};
use crate::develop::focus_points::FocusPoints;
use crate::develop::histogram::HistogramView;
use crate::develop::layer_templates::LayerTemplates;
use crate::develop::layers_panel::LayerSelection;
use crate::develop::lens_panel::LensPanel;
use crate::develop::look_panel::LookPanel;
use crate::develop::loupe::Loupe;
use crate::develop::mask_tools::{CanvasTool, MaskTools, picked_position};
use crate::develop::people_tool::PeopleTool;
use crate::develop::preview::PreviewTexture;
use crate::develop::repair_search::RepairSharing;
use crate::develop::repair_tool::RepairTool;
use crate::develop::tabs::DevelopTab;
use crate::import::Import;
use crate::import::watch::Watch;
use crate::library::description_editor::DescriptionReader;
use crate::library::missing_files::MissingFiles;
use crate::library::sidecar_writer::SidecarWriter;
use crate::library::similar_photos::SimilarPhotos;
use crate::library::view::LibraryView;
use crate::pen::is_finger;
use crate::pen::tablet_keys::TabletInput;
use crate::plugin_window::PluginWindow;
use crate::screens::colors::WindowScreen;
use crate::screens::hdr::WindowHdr;
use crate::screens::map::ScreenMap;
use crate::screens::second_screen::SecondScreens;
use crate::screens::second_window::SecondWindow;
use crate::settings::ai_settings::AiCheck;
use crate::settings::profiles::SettingsProfiles;
use crate::settings::theme_settings::ThemeSettings;
use crate::settings::window::{SettingsPage, centered};
use crate::settings::{Settings, SettingsFile, Tab, default_dock};
use crate::shortcuts::{ShortcutAction, take_pressed};
use crate::tasks::{TaskError, TaskResult, Tasks};
use crate::tether::Tether;
use crate::theme;
use crate::thumbnail_textures::ThumbnailTextures;

/// Seconds until edits that could not be saved are saved again.
const SAVE_RETRY_SECONDS: f64 = 5.0;

/// A main view, chosen with the module switcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Module {
    Library,
    Develop,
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
            Tab::Tools => self.app.develop_tab().name().into(),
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
                self.app.ui_adjustments(ui);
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
    pub(crate) watch: Watch,
    pub(crate) tether: Tether,
    pub(crate) backup_window: BackupWindow,
    pub(crate) sidecars: SidecarWriter,
    pub(crate) missing_files: MissingFiles,
    pub(crate) similar: SimilarPhotos,
    pub(crate) description_reader: DescriptionReader,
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
    pub(crate) module: Module,
    /// Renders previews and exports.
    pub(crate) renderer: Arc<Renderer>,
    /// Registry of AI providers for routing capabilities.
    pub(crate) ai_registry: lumenark_ai::ProviderRegistry,
    /// The rendered preview of the session.
    pub(crate) preview: PreviewTexture,
    /// The unedited preview, for before/after comparison.
    pub(crate) preview_before: PreviewTexture,
    /// A part of the photo at 100%.
    pub(crate) loupe: Loupe,
    /// Histogram of the session.
    histogram: HistogramView,
    /// Zoom and pan of the canvas.
    pub(crate) canvas: ImageCanvas,
    /// Status message shown in the status bar.
    status_message: String,
    /// Whether a status message is an error.
    status_is_error: bool,
    pub(crate) settings: Settings,
    settings_file: SettingsFile,
    pub(crate) step_names: crate::develop::tabs::StepNames,
    pub(crate) settings_window: crate::settings::window::SettingsWindow,
    pub(crate) ai_check: AiCheck,
    /// AI providers get one photo at a time.
    pub(crate) ai_queue: std::sync::Arc<tokio::sync::Semaphore>,
    /// Whether the About dialog is open.
    about_open: bool,
    /// The hamburger icon of the app menu, loaded on first use.
    menu_icon: Option<egui::TextureHandle>,
    /// Loads and exports photos in the background (ADR-006).
    pub(crate) tasks: Tasks,
    /// Whether a photo is being loaded.
    pub(crate) is_loading: bool,
    /// Photos that are ready before the user opens them.
    pub(crate) next_photos: crate::develop::ready_photos::NextPhotos,
    /// Whether the user went back to the open photo while another one was loading.
    is_outdated_load: bool,
    /// The photo to load after that. Only the latest one counts, so that stepping
    /// through photos quickly does not load all of them.
    pub(crate) waiting: Option<OpenRequest>,
    /// The virtual copy to open when loading has finished.
    requested_variant: Option<ImageId>,
    /// The photo of the library that the user chose, until it is shown.
    pub(crate) opening: Option<ImageId>,
    /// The photo that the filmstrip has scrolled to.
    pub(crate) shown_in_filmstrip: Option<ImageId>,
    /// Selected layers in the layer stack.
    pub(crate) selection: LayerSelection,
    /// Cached thumbnails for the layer stack panel.
    pub(crate) layer_thumbnails: crate::develop::layer_thumbnails::LayerThumbnailCache,
    /// Camera profiles and creative looks.
    pub(crate) look_panel: LookPanel,
    /// Controls for adjustments.
    pub(crate) adjustment_tools: AdjustmentTools,
    /// Tools for editing masks on the canvas.
    pub(crate) mask_tools: MaskTools,
    pub(crate) people: PeopleTool,
    pub(crate) pen_trial: crate::pen::settings::PenTrial,
    /// Crop and rotation of the photo.
    pub(crate) crop_tool: CropTool,
    pub(crate) repair_tool: RepairTool,
    pub(crate) repair_sharing: RepairSharing,
    /// Choosing the lens.
    pub(crate) lens_panel: LensPanel,
    /// State of the Export module: the queue and the destination.
    pub(crate) export_state: crate::export::run::ExportState,
    /// Adjustments copied from a photo, ready to paste.
    pub(crate) copied_adjustments: Option<lumenark_services::CopiedEdits>,
    /// Saved develop presets.
    pub(crate) preset_store: lumenark_services::PresetStore<lumenark_services::DevelopPreset>,
    pub(crate) export_presets: lumenark_services::PresetStore<lumenark_services::ExportPreset>,
    pub(crate) import_presets: lumenark_services::PresetStore<lumenark_services::ImportPreset>,
    pub(crate) layer_templates: LayerTemplates,
    /// The dialog for develop presets.
    pub(crate) preset_window: Option<crate::develop::edit_presets::PresetWindow>,
    /// Whether to show the photo without edits.
    pub(crate) show_before: bool,
    /// Whether the Library module shows a large loupe view instead of the grid.
    pub(crate) loupe_active: bool,
    /// Whether the Library module shows two photos side by side for comparison.
    pub(crate) compare_active: bool,
    /// The photo shown on the right side of the compare view (the candidate).
    pub(crate) compare_photo_id: Option<ImageId>,
    /// The session for the right side of the compare view.
    pub(crate) compare_session: Option<ImageSession>,
    /// Whether the right-side compare photo is still loading.
    pub(crate) compare_loading: bool,
    /// The canvas for the right side of the compare view.
    pub(crate) compare_canvas: ImageCanvas,
    /// The preview texture for the right side of the compare view.
    pub(crate) compare_preview: PreviewTexture,
    /// Last known zoom of the left canvas, for change detection.
    pub(crate) compare_last_left_view: (f32, egui::Vec2),
    /// Last known zoom of the right canvas, for change detection.
    pub(crate) compare_last_right_view: (f32, egui::Vec2),
    /// The name typed for a new snapshot in the history panel.
    pub(crate) snapshot_name: String,
    pub(crate) focus_points: FocusPoints,
    /// Exists while only the photo is shown.
    pub(crate) focus_mode: Option<FocusMode>,
    pub(crate) second_window: SecondWindow,
    pub(crate) second_screens: SecondScreens,
    pub(crate) tablet_input: TabletInput,
    pub(crate) main_screen: WindowScreen,
    pub(crate) main_hdr: WindowHdr,
    /// Whether the layers are also shown as nodes.
    pub(crate) node_view_open: bool,
    pub(crate) settings_profiles: SettingsProfiles,
    pub(crate) theme_settings: ThemeSettings,
    pub(crate) plugin_window: PluginWindow,
}

/// A photo that the user wants to open.
pub(crate) struct OpenRequest {
    pub path: PathBuf,
    pub variant: Option<ImageId>,
}

impl LumenarkApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> std::io::Result<Self> {
        let (settings_file, settings) = SettingsFile::load(settings_path());
        let settings_profiles = SettingsProfiles::load(settings_profiles_path());
        let settings = settings_profiles.at_start(settings);
        theme::apply(&cc.egui_ctx, &settings.theme);

        crate::pen::install(cc);
        let main_screen = WindowScreen::new(cc);
        let main_hdr = WindowHdr::new(cc);
        let mut app = Self {
            catalog: None,
            library: LibraryView::new(ThumbnailTextures::new(Thumbnails::new(thumbnail_path()))),
            import: Import::default(),
            watch: Watch::default(),
            tether: Tether::default(),
            backup_window: BackupWindow::default(),
            sidecars: SidecarWriter::default(),
            missing_files: MissingFiles::default(),
            similar: SimilarPhotos::default(),
            description_reader: DescriptionReader::default(),
            session: None,
            unsaved_edits: false,
            save_retry_at: None,
            variants: Vec::new(),
            image_count: 0,
            module: match settings.start_module {
                // There is nothing to export yet.
                Module::Export => Module::Library,
                module => module,
            },
            renderer: Arc::new(create_renderer(&cc.egui_ctx, cc.wgpu_render_state.as_ref())),
            ai_registry: settings.ai.registry(),
            preview: PreviewTexture::new(cc.wgpu_render_state.clone()),
            preview_before: PreviewTexture::new(cc.wgpu_render_state.clone()),
            loupe: Loupe::new(cc.wgpu_render_state.clone()),
            histogram: HistogramView::default(),
            canvas: ImageCanvas::default(),
            status_message: "Ready".to_string(),
            status_is_error: false,
            settings,
            settings_file,
            step_names: Default::default(),
            settings_window: Default::default(),
            ai_check: AiCheck::default(),
            ai_queue: std::sync::Arc::new(tokio::sync::Semaphore::new(1)),
            about_open: false,
            menu_icon: None,
            tasks: Tasks::new()?,
            is_loading: false,
            next_photos: Default::default(),
            is_outdated_load: false,
            waiting: None,
            requested_variant: None,
            opening: None,
            shown_in_filmstrip: None,
            selection: LayerSelection::default(),
            layer_thumbnails: crate::develop::layer_thumbnails::LayerThumbnailCache::new(),
            adjustment_tools: AdjustmentTools::default(),
            mask_tools: MaskTools::default(),
            people: PeopleTool::default(),
            pen_trial: Default::default(),
            crop_tool: CropTool::default(),
            repair_tool: RepairTool::default(),
            repair_sharing: RepairSharing::default(),
            lens_panel: LensPanel::load(lens_profiles_path()),
            export_state: crate::export::run::ExportState::default(),
            copied_adjustments: None,
            preset_store: lumenark_services::PresetStore::load(presets_path()),
            export_presets: lumenark_services::PresetStore::load(export_presets_path()),
            import_presets: lumenark_services::PresetStore::load(import_presets_path()),
            layer_templates: LayerTemplates::load(),
            preset_window: None,
            show_before: false,
            loupe_active: false,
            compare_active: false,
            compare_photo_id: None,
            compare_session: None,
            compare_loading: false,
            compare_canvas: ImageCanvas::default(),
            compare_preview: PreviewTexture::new(cc.wgpu_render_state.clone()),
            compare_last_left_view: ImageCanvas::default().view(),
            compare_last_right_view: ImageCanvas::default().view(),
            snapshot_name: String::new(),
            focus_points: FocusPoints::default(),
            focus_mode: None,
            settings_profiles,
            theme_settings: ThemeSettings::load(themes_path()),
            plugin_window: PluginWindow::load(plugins_path()),
            look_panel: LookPanel::load(looks_path()),
            node_view_open: false,
            second_screens: SecondScreens::default(),
            tablet_input: TabletInput::default(),
            second_window: SecondWindow::new(
                cc.wgpu_render_state.clone(),
                main_screen.another(),
                main_hdr.another(),
            ),
            main_screen,
            main_hdr,
        };

        app.library.layer_templates = app.layer_templates.names();
        app.open_catalog();
        app.apply_screen();
        app.apply_soft_proof();
        use_starting_detail(app.settings.sharpens_new_raw);
        use_starting_lens(app.settings.corrects_lens_of_new_raw);
        Ok(app)
    }

    /// Apply or clear the soft proof transform on the renderer.
    pub(crate) fn apply_soft_proof(&mut self) {
        let settings = &self.settings.soft_proof;
        if !settings.enabled {
            self.renderer.set_proof(None, false);
            self.invalidate_previews();
            return;
        }
        let Some(printer) = settings.printer() else {
            self.renderer.set_proof(None, false);
            return;
        };
        match lumenark_image::ProofTransform::new(&printer) {
            Ok(proof) => {
                self.renderer.set_proof(Some(proof), settings.gamut_warning);
            }
            Err(e) => {
                self.show_error("Soft proof is off", &e);
                self.settings.soft_proof.enabled = false;
                self.renderer.set_proof(None, false);
            }
        }
        self.invalidate_previews();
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

    /// The message in the status bar, if it is an error.
    pub(crate) fn shown_error(&self) -> Option<&str> {
        self.status_is_error.then_some(&self.status_message)
    }

    /// Ask for an image file and open it, for when there is no library.
    pub(crate) fn open_with_dialog(&mut self, ctx: &egui::Context) {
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
        self.second_window.stop_following();
        self.load(ctx, path, variant);
    }

    /// Like [`open`](Self::open). If only the second window shows the photo, the Library stays
    /// open.
    pub(crate) fn load(&mut self, ctx: &egui::Context, path: PathBuf, variant: Option<ImageId>) {
        self.waiting = None;
        let path = match &self.catalog {
            Some(catalog) if variant.is_none() => match photo_path(catalog, path) {
                Ok(path) => path,
                Err(e) => return self.show_error("Failed to open the photo", &e),
            },
            _ => path,
        };
        if let Some(open) = self.session.as_ref().map(ImageSession::image_ref)
            && open.path == path
            && variant == Some(open.id)
        {
            // Forget another photo that is still loading.
            self.opening = None;
            self.is_outdated_load = self.is_loading;
            if !self.loupe_active && !self.compare_active {
                self.set_module(Module::Develop);
            }
            return;
        }
        self.opening = variant;
        if self.is_loading {
            if variant.is_some() && variant == self.requested_variant {
                self.is_outdated_load = false;
                return;
            }
            self.waiting = Some(OpenRequest { path, variant });
            return;
        }
        self.is_loading = true;
        self.is_outdated_load = false;
        self.requested_variant = variant;
        self.next_photos.start_waiting(ctx);
        self.show_status(format!("Opening {}…", path.display()));

        self.start_loading(ctx, path);
    }

    /// Forget a photo that is still loading.
    pub(crate) fn cancel_opening(&mut self) {
        self.waiting = None;
        self.opening = None;
        self.requested_variant = None;
        self.is_outdated_load = self.is_loading;
        self.second_window.stop_following();
    }

    /// Invalidate queued load results after their catalog entries were removed.
    pub(crate) fn invalidate_pending_loads(&mut self) {
        self.cancel_opening();
        self.is_outdated_load = true;
        self.next_photos.cancel();
    }

    /// Load a photo into the compare view's right side (the candidate).
    ///
    /// Unlike [`open`](Self::open), this does not touch the main session
    /// and never switches modules.
    pub(crate) fn compare_open(&mut self, ctx: &egui::Context, id: ImageId) {
        let Some(image) = self.library.library.image(id) else {
            return;
        };
        let path = image.path.clone();
        self.compare_photo_id = Some(id);
        self.compare_session = None;
        self.compare_loading = true;
        self.compare_preview.invalidate();

        let work = self.loading_work(path);
        let to_result = move |result| TaskResult::CompareLoaded { id, result };
        self.tasks.run(ctx, work, to_result);
    }

    /// Show results of background tasks.
    fn handle_finished_tasks(&mut self, ctx: &egui::Context) {
        while let Some(result) = self.tasks.next_result() {
            match result {
                TaskResult::Loaded(result) => self.finish_loading(ctx, result),
                TaskResult::ReadAhead { path, result } => {
                    self.finish_reading_ahead(ctx, path, result);
                }
                TaskResult::VideoOpened(Ok(())) => {
                    self.show_status("The video is open in the default player");
                }
                TaskResult::VideoOpened(Err(e)) => {
                    self.show_error("Failed to play the video", e.as_ref());
                }
                TaskResult::CompareLoaded { id, result } => {
                    self.finish_compare_loading(ctx, id, result);
                }
                TaskResult::Exported(result) => self.finish_export(result),
                TaskResult::ImportStopped(result) => self.finish_import_job(ctx, result),
                TaskResult::ImportJobs(result) => self.show_import_jobs(result),
                TaskResult::FilesChecked(result) => self.finish_checking_files(result),
                TaskResult::SimilarFound(result) => self.finish_finding_similar(result),
                TaskResult::FilesFound(result) => self.finish_finding_files(ctx, result),
                TaskResult::BackedUp(result) => self.finish_backup(ctx, result),
                TaskResult::BackupList(result) => self.show_backup_list(result),
                TaskResult::Restored(result) => self.finish_restore(ctx, result),
                TaskResult::DescriptionsRead(result) => self.finish_reading_descriptions(result),
                TaskResult::SidecarsWritten(result) => self.finish_sidecars(ctx, result),
                TaskResult::SidecarsSaved(result) => self.finish_saving_sidecars(result),
                TaskResult::Devices(result) => self.show_devices(result),
                TaskResult::Subject { target, result } => self.finish_subject(target, result),
                TaskResult::People { image, result } => self.finish_people(ctx, image, result),
                TaskResult::Upright { id, result } => self.finish_upright(id, result),
                TaskResult::Repairs { id, result } => self.finish_repair_search(id, result),
                TaskResult::RepairsCopied(result) => self.finish_repair_copies(result),
                TaskResult::TemplatePlaced { id, result } => {
                    self.finish_placing_template(id, result);
                }
                TaskResult::TemplatesPlaced(result) => self.finish_placing_templates(result),
                TaskResult::Thumbnail { id, result } => {
                    if let Ok(loaded) = &result {
                        self.library.set_missing(id, loaded.is_missing);
                    }
                    if let Err(e) = self.library.thumbnails.finish(ctx, id, result) {
                        self.show_error("Failed to create thumbnail", &*e);
                    }
                }
                TaskResult::AiTagged { id, result } => {
                    self.finish_auto_tag(id, result);
                }
                TaskResult::PluginChecked(result) => self.finish_plugin_check(result),
                TaskResult::LooksRendered(result) => self.finish_look_previews(ctx, result),
                TaskResult::LookChecked(result) => self.finish_look_check(result),
                TaskResult::LensProfilesChecked(result) => self.finish_lens_profile_check(result),
                TaskResult::ProfileChecked { pending, fitting } => {
                    self.finish_profile_check(&pending, fitting);
                }
                TaskResult::AiChecked { config, result } => {
                    self.finish_ai_check(&config, result);
                }
            }
        }
    }

    /// Show a photo that was loaded, or load the one that the user chose meanwhile.
    fn finish_loading(&mut self, ctx: &egui::Context, result: Result<Box<LoadedPhoto>, TaskError>) {
        self.is_loading = false;
        if let Some(OpenRequest { path, variant }) = self.waiting.take() {
            self.load(ctx, path, variant);
            return;
        }
        if std::mem::take(&mut self.is_outdated_load) {
            self.show_status("Ready");
            return;
        }
        self.opening = None;
        let photo = match result {
            Ok(photo) => photo,
            Err(e) => return self.show_error("Failed to open image", e.as_ref()),
        };
        self.keep_for_later(&photo);
        // Saves edits first, in case it is the same photo.
        if !self.may_close_session() {
            self.show_status("Ready");
            return;
        }
        let foreign = self.catalog.as_ref().map(|c| photo.foreign_edits(c));
        let note = match foreign {
            Some(names) if !names.is_empty() => {
                format!(
                    ". Foreign edits found: {}. Supported global fields are imported when compatible",
                    names.join(", ")
                )
            }
            _ => String::new(),
        };
        match open_loaded(self.catalog.as_ref(), *photo, self.requested_variant) {
            Ok(session) => {
                let info = session.image_ref();
                if let Some(report) = session.develop_report() {
                    let applied = report.applicable && report.has_mapped_fields();
                    let summary = report.summary(info.id, applied);
                    self.import.show_report(
                        format!("Develop compatibility for {}", info.filename),
                        ImportReport {
                            develop: vec![summary],
                            ..Default::default()
                        },
                    );
                }
                self.show_status(format!(
                    "Loaded: {} ({}x{}){note}",
                    info.filename, info.width, info.height
                ));
                self.show_session(session);
                self.apply_project_develop_preset();
                if self.shows_in_develop(self.requested_variant) {
                    self.set_module(Module::Develop);
                }
            }
            Err(e) => self.show_error("Failed to open image", &e),
        }
    }

    /// The settings of the project that contains the currently selected
    /// library place, if any.
    pub(crate) fn current_project_settings(&self) -> Option<lumenark_core::ProjectSettings> {
        let catalog = self.catalog.as_ref()?;
        let place = self.library.place;
        self.library
            .library
            .project_settings_for_place(catalog, &place)
            .ok()
            .flatten()
    }

    /// The watermark of the project whose photos are exported. `None` without a project or a
    /// watermark, when the text is empty, or when it is damaged (a warning is logged).
    pub(crate) fn export_project_watermark(&self) -> Option<lumenark_core::WatermarkConfig> {
        let project = self.export_state.project?;
        let settings = self.catalog.as_ref()?.project_settings(project).ok()??;
        match serde_json::from_str::<lumenark_core::WatermarkConfig>(&settings.watermark?) {
            Ok(config) if !config.is_empty() => Some(config),
            Ok(_) => None,
            Err(e) => {
                tracing::warn!(error = %e, "Damaged project watermark JSON, ignoring");
                None
            }
        }
    }

    /// The watermark to apply on export: that of the project when it has one, otherwise the
    /// global watermark from the settings.
    pub(crate) fn export_watermark(&self) -> Option<lumenark_core::WatermarkConfig> {
        let project = self.export_project_watermark();
        crate::settings::resolve_watermark(project, &self.settings.watermark)
    }

    /// Apply the current project's default develop preset to a photo that has
    /// no edits yet. Does nothing outside a project, without a configured
    /// preset, when the preset name is unknown, or when the photo already
    /// has edits — existing edits always win.
    fn apply_project_develop_preset(&mut self) {
        let Some(preset_name) = self
            .current_project_settings()
            .and_then(|s| s.default_develop_preset)
        else {
            return;
        };
        let Some(preset) = self.preset_store.find(&preset_name).cloned() else {
            return;
        };
        let Some(session) = &mut self.session else {
            return;
        };
        let graph = session.graph();
        if !graph.edited_categories().is_empty() || graph.look.is_some() {
            return;
        }
        preset.apply_to_graph(session.graph_mut());
        session.finish_step();
        self.mark_edits_dirty();
        self.show_status(format!("Applied project preset \"{preset_name}\""));
    }

    /// Show a photo loaded for the compare view's right side.
    fn finish_compare_loading(
        &mut self,
        _ctx: &egui::Context,
        id: ImageId,
        result: Result<Box<LoadedPhoto>, TaskError>,
    ) {
        // Ignore results for a photo that is no longer the candidate.
        if self.compare_photo_id != Some(id) {
            return;
        }
        self.compare_loading = false;
        let photo = match result {
            Ok(photo) => photo,
            Err(e) => return self.show_error("Failed to open compare photo", e.as_ref()),
        };
        match open_loaded(self.catalog.as_ref(), *photo, Some(id)) {
            Ok(session) => {
                self.compare_canvas.reset_view();
                self.compare_session = Some(session);
            }
            Err(e) => self.show_error("Failed to open compare photo", &e),
        }
    }

    /// Replace the open image.
    fn show_session(&mut self, session: ImageSession) {
        self.canvas.reset_view();
        self.second_window.canvas.reset_view();
        self.histogram.reset();
        self.layer_thumbnails.clear();
        self.session = Some(session);
        self.show_other_edits();
    }

    /// Close the open photo if it was removed from the library. Its edits are gone.
    pub(crate) fn close_removed_photo(&mut self, removed: &[ImageId]) {
        self.export_state.remove(removed);
        let is_removed = |s: &ImageSession| removed.contains(&s.image_ref().id);
        if self.session.as_ref().is_some_and(is_removed) {
            self.session = None;
            self.unsaved_edits = false;
            self.histogram.reset();
            self.show_other_edits();
        }
    }

    /// Close all photos without saving, before the catalog is replaced.
    pub(crate) fn close_everything(&mut self) {
        self.export_state.clear();
        self.session = None;
        self.unsaved_edits = false;
        self.cancel_opening();
        self.next_photos.clear();
        self.compare_session = None;
        self.compare_photo_id = None;
        self.compare_loading = false;
        self.compare_active = false;
        self.loupe_active = false;
        self.variants.clear();
        self.similar.close();
        self.histogram.reset();
        self.show_other_edits();
        self.set_module(Module::Library);
    }

    /// Render everything that shows the photo again.
    pub(crate) fn invalidate_previews(&mut self) {
        self.preview.invalidate();
        self.preview_before.invalidate();
        self.second_window.preview.invalidate();
        self.loupe.texture.invalidate();
    }

    /// Render the open photos again, because the available effects changed.
    pub(crate) fn show_other_effects(&mut self) {
        self.invalidate_previews();
        self.compare_preview.invalidate();
        self.layer_thumbnails.clear();
        self.histogram.invalidate();
    }

    /// Update everything that depends on the edits of the previous image or variant.
    fn show_other_edits(&mut self) {
        self.invalidate_previews();
        self.histogram.invalidate();
        self.show_before = false;
        self.lens_panel.reset();
        self.repair_tool.select(None);
        self.crop_tool.guides.clear();
        self.select_layers(Vec::new());
        // Reading the whole library again takes long if it is large.
        let is_known = |id| self.library.library.image(id).is_some();
        let is_new = self
            .session
            .as_ref()
            .is_some_and(|s| !is_known(s.image_ref().id));
        let was_outdated = self.library.is_outdated;
        self.refresh_catalog_info();
        self.library.is_outdated = was_outdated || is_new;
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

    /// Switch to another module.
    pub(crate) fn set_module(&mut self, module: Module) {
        self.finish_descriptions(&[]);
        self.module = module;
        if module != Module::Develop {
            self.choose_tool(CanvasTool::None);
        }
        self.show_before = false;
    }

    /// Write pending edits to the catalog. On failure they stay pending.
    pub(crate) fn save_edits(&mut self) -> Result<(), ServiceError> {
        if self.unsaved_edits
            && let (Some(catalog), Some(session)) = (&self.catalog, &mut self.session)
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
    pub(crate) fn may_close_session(&mut self) -> bool {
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
        self.save_last_export_queue();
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

    /// Render the toolbar with the module switcher on the right.
    fn ui_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Lumenark")
                .on_hover_text(concat!("Version ", env!("CARGO_PKG_VERSION")));

            // Right to left, so the last module comes first.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let icon = self.menu_icon.get_or_insert_with(|| {
                    ui.ctx().load_texture(
                        "menu-icon",
                        crate::develop::tool_bar::menu_icon_image(),
                        egui::TextureOptions::LINEAR,
                    )
                });
                let image = egui::Image::from_texture(egui::load::SizedTexture::new(
                    icon.id(),
                    egui::vec2(18.0, 18.0),
                ))
                .tint(ui.visuals().text_color());
                let shortcuts = &self.settings.shortcuts;
                let settings_hint = shortcuts.hint("Settings", ShortcutAction::Settings);
                ui.menu_image_button(image, |ui| {
                    if ui
                        .button("Settings…")
                        .on_hover_text(settings_hint)
                        .clicked()
                    {
                        self.settings_window.open(None);
                    }
                    self.ui_profile_menu(ui);
                    if ui.button("Plugins…").clicked() {
                        self.settings_window.open(Some(SettingsPage::Plugins));
                    }
                    if ui.button("Import history…").clicked() {
                        self.import.history.open();
                    }
                    if ui.button("Catalog backup…").clicked() {
                        self.open_backups();
                    }
                    if ui.button("About…").clicked() {
                        self.about_open = true;
                    }
                    ui.separator();
                    if ui.button("Exit").clicked() {
                        // The normal window close, so on_exit saves settings
                        // and edits like the close button does.
                        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                })
                .response
                .on_hover_text("Menu");
                for (module, name) in [
                    (Module::Export, "Export"),
                    (Module::Develop, "Develop"),
                    (Module::Library, "Library"),
                ] {
                    let is_shown = self.module == module;
                    if module != Module::Export {
                        if ui.selectable_label(is_shown, name).clicked() {
                            self.set_module(module);
                        }
                        continue;
                    }
                    let button = egui::Button::selectable(is_shown, name);
                    let hint = if self.module == Module::Library {
                        "Select the photos to export first"
                    } else {
                        "Open a photo first"
                    };
                    let is_enabled = is_shown || self.can_export();
                    let button = ui.add_enabled(is_enabled, button);
                    if button.on_disabled_hover_text(hint).clicked() {
                        self.open_export();
                    }
                }
            });
        });
    }

    /// Use the looks, camera and lens profiles, and plugins that were restored from a backup.
    pub(crate) fn reload_add_ons(&mut self) {
        self.look_panel.reload(looks_path());
        self.lens_panel.reload(lens_profiles_path());
        self.plugin_window = PluginWindow::load(plugins_path());
        self.show_other_effects();
    }

    /// Use the settings and presets that were restored from a backup. Returns what does not work
    /// with them, for example if this computer does not have the color profile of the screen.
    pub(crate) fn reload_settings(&mut self, ctx: &egui::Context) -> Option<String> {
        let (file, settings) = SettingsFile::load(settings_path());
        let backup = std::mem::take(&mut self.settings.backup);
        self.settings_file = file;
        // The folder can be on another computer, and the user would not find the backups that
        // were created since.
        let settings = Settings { backup, ..settings };
        self.settings_profiles = SettingsProfiles::load(settings_profiles_path());
        self.theme_settings = ThemeSettings::load(themes_path());
        self.preset_store = lumenark_services::PresetStore::load(presets_path());
        self.export_presets = lumenark_services::PresetStore::load(export_presets_path());
        self.import_presets = lumenark_services::PresetStore::load(import_presets_path());
        self.layer_templates = LayerTemplates::load();
        self.library.layer_templates = self.layer_templates.names();
        self.use_settings(ctx, settings).1
    }

    /// Replace all settings. Returns the previous ones, and what does not work.
    pub(crate) fn use_settings(
        &mut self,
        ctx: &egui::Context,
        settings: Settings,
    ) -> (Settings, Option<String>) {
        let previous = std::mem::replace(&mut self.settings, settings);
        self.settings_window.shortcuts.cancel();
        self.ai_registry = self.settings.ai.registry();
        self.ai_check = AiCheck::default();
        theme::apply(ctx, &self.settings.theme);
        let before = std::mem::take(&mut self.status_message);
        let was_error = std::mem::replace(&mut self.status_is_error, false);
        self.apply_screen();
        self.apply_soft_proof();
        use_starting_detail(self.settings.sharpens_new_raw);
        use_starting_lens(self.settings.corrects_lens_of_new_raw);
        self.save_settings();
        let message = std::mem::replace(&mut self.status_message, before);
        let has_failed = std::mem::replace(&mut self.status_is_error, was_error);
        (previous, has_failed.then_some(message))
    }

    pub(crate) fn save_settings(&mut self) {
        if self.backup_window.is_restoring() {
            // It would replace the restored ones.
            return;
        }
        if let Err(e) = self.settings_file.save(&self.settings) {
            // Not worth a message on every click.
            warn!(error = %e, "Failed to save settings");
        }
    }

    /// Render the About dialog as an overlay window.
    fn ui_about(&mut self, ctx: &egui::Context) {
        if !self.about_open {
            return;
        }

        let mut open = self.about_open;
        let window = egui::Window::new("About Lumenark")
            .open(&mut open)
            .collapsible(false)
            .resizable(false);
        centered(window, ctx).show(ctx, |ui| {
            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.strong("Credits");
                for credit in crate::credits::credits() {
                    ui.horizontal(|ui| {
                        ui.strong(credit.name);
                        if !credit.version.is_empty() {
                            ui.weak(credit.version.as_str());
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 4.0;
                        ui.weak("License:");
                        ui.hyperlink_to(credit.license, credit.license_url);
                        if let Some(url) = credit.url {
                            ui.hyperlink_to("Home page", url);
                        }
                    });
                    ui.add_space(6.0);
                }
            });
        });
        self.about_open = open;
    }

    /// Render the variant (virtual copy) selector.
    ///
    /// Shows a dropdown when the current image has several, and a button to create another.
    fn ui_variant_selector(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else {
            return;
        };
        if self.catalog.is_none() {
            return;
        }
        let current_id = session.image_ref().id;
        let variants = self.variants.clone();

        let name = |image: &ImageRef| copy_name(image.variant);
        ui.horizontal(|ui| {
            if variants.len() > 1 {
                let current = variants.iter().find(|variant| variant.id == current_id);
                egui::ComboBox::from_id_salt("variant_selector")
                    .selected_text(current.map(name).unwrap_or_default())
                    .show_ui(ui, |ui| {
                        for variant in &variants {
                            let is_current = variant.id == current_id;
                            if ui.selectable_label(is_current, name(variant)).clicked()
                                && !is_current
                            {
                                self.switch_variant(variant.id);
                            }
                        }
                    });
            }
            let hint = "Edit the same photo in another way. The file is not copied";
            if ui.button("New virtual copy").on_hover_text(hint).clicked() {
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
                self.show_status(format!("Created virtual copy {}", new_ref.variant));
                self.switch_variant(new_ref.id);
            }
            Err(e) => self.show_error("Failed to create a virtual copy", &e),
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

        let result =
            catalog
                .get_image(id)
                .map_err(ServiceError::from)
                .and_then(|(image_ref, graph)| {
                    History::load_from(catalog, id, &graph)
                        .map(|history| (image_ref, graph, history))
                });
        match result {
            Ok((image_ref, graph, history)) => {
                let variant = image_ref.variant;
                session.replace_graph(image_ref, graph, history);
                self.status_message = format!("Shown: {}", copy_name(variant));
                self.status_is_error = false;
                // The photo is the same, so there is no need to load it again.
                self.show_other_edits();
            }
            Err(e) => self.show_error("Failed to open the copy", &e),
        }
    }

    /// Render the histogram with a separator below.
    fn ui_histogram(&mut self, ui: &mut egui::Ui) {
        if let Some(session) = &self.session
            && let Err(e) = self.histogram.update(ui.ctx(), &self.renderer, session)
        {
            self.show_error("Failed to calculate histogram", &*e);
        }
        self.histogram.ui(ui, &mut self.settings.histogram_style);
        ui.separator();
    }

    /// Render the settings of the selected layer, or of the background.
    fn ui_adjustments(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else {
            ui.weak("No photo is open");
            return;
        };
        if self.selection.primary().is_some() {
            self.ui_layer_settings(ui);
            return;
        }
        let kinds = self.develop_tab().adjustments();
        let mut adjustments = session.graph().base.clone();
        let start = session.graph().start.adjustments();
        let repair_count = session.graph().repairs.len();
        let is_detail = self.develop_tab() == DevelopTab::Detail;
        ui.strong("Background");
        ui.weak("Changes the whole photo. Add a layer to change a part of it.");
        if self.develop_tab() == DevelopTab::Mask {
            self.ui_background_mask(ui);
            return;
        }
        ui.add_space(4.0);
        let tool = &mut self.mask_tools.tool;
        if self
            .adjustment_tools
            .ui(ui, None, kinds, (&mut adjustments, &start), tool)
            && let Some(session) = &mut self.session
        {
            session.set_adjustments(adjustments);
            self.mark_edits_dirty();
        }

        // Dust removal, only in the Detail tab.
        if is_detail {
            self.ui_dust_removal(ui, repair_count);
        }
    }

    /// Render the dust removal section of the Detail tab.
    fn ui_dust_removal(&mut self, ui: &mut egui::Ui, repair_count: usize) {
        ui.add_space(12.0);
        ui.separator();
        ui.add_space(8.0);
        self.ui_dust(ui);
        if repair_count > 0 {
            ui.weak(format!(
                "{repair_count} repair{}",
                if repair_count == 1 { "" } else { "s" }
            ));
        }
    }

    /// Undo or redo. `step` returns whether it changed anything.
    pub(crate) fn travel(&mut self, step: impl FnOnce(&mut ImageSession) -> bool) {
        if let Some(session) = &mut self.session
            && step(session)
        {
            self.selection.retain_existing(session);
            self.repair_tool.select(None);
            if self.mask_tools.tool == CanvasTool::Brush {
                // Painting goes on. Without a mask, the next stroke creates one.
                self.mask_tools.stop_painting();
            } else if !self.mask_tools.tool.is_crop() && self.mask_tools.tool != CanvasTool::Repair
            {
                // The mask it edits may be gone.
                self.mask_tools.select(0);
            }
            self.mark_edits_dirty();
        }
    }

    pub(crate) fn mark_edits_dirty(&mut self) {
        self.unsaved_edits = true;
        self.show_before = false;
        self.invalidate_previews();
        self.histogram.invalidate();
    }

    pub(crate) fn are_shortcuts_blocked(&self, ctx: &egui::Context) -> bool {
        // Letters belong to a text field while the user types in it.
        ctx.text_edit_focused()
            // Keys must not change photos behind a dialog.
            || ctx.memory(|memory| memory.top_modal_layer().is_some())
            // Don't trigger shortcuts while rebinding in settings.
            || self.settings_window.shortcuts.is_listening()
    }

    /// Handle global keyboard shortcuts.
    pub(crate) fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        if self.are_shortcuts_blocked(ctx) {
            return;
        }
        let shortcuts = &self.settings.shortcuts;
        let has_window = self.settings_window.is_open() || self.about_open;
        if has_window
            && !egui::Popup::is_any_open(ctx)
            && shortcuts.consume(ShortcutAction::Cancel, ctx)
        {
            self.settings_window.close();
            self.about_open = false;
        }
        if shortcuts.consume(ShortcutAction::Settings, ctx) {
            self.settings_window.open(None);
        } else if shortcuts.consume(ShortcutAction::Export, ctx) {
            if self.can_export() {
                self.open_export();
            }
        } else if shortcuts.consume(ShortcutAction::Import, ctx) && self.catalog.is_some() {
            self.set_module(Module::Library);
            self.open_import_view(ctx, self.library.folder_for_import());
        }
        self.handle_capture_shortcut(ctx);
        self.handle_focus_points_shortcut(ctx);
        let shortcuts = &self.settings.shortcuts;
        if shortcuts.consume(ShortcutAction::ToggleSecondWindow, ctx) {
            self.toggle_second_window();
        }
        if self.handle_focus_mode_shortcuts(ctx) {
            return;
        }
        if self.module == Module::Library {
            self.handle_library_shortcuts(ctx);
            return;
        }

        if self.shown_opening().is_some() {
            // The others would change the photo before it.
            self.handle_neighbor_shortcuts(ctx);
            return;
        }

        let shortcuts = self.settings.shortcuts.clone();

        // Extra modifiers are ignored, so the ones with Shift come first.
        if shortcuts.consume(ShortcutAction::Redo, ctx) {
            self.travel(ImageSession::redo);
        } else if shortcuts.consume(ShortcutAction::Undo, ctx) {
            self.travel(ImageSession::undo);
        } else if shortcuts.consume(ShortcutAction::NewLayer, ctx) {
            self.set_module(Module::Develop);
            self.add_whole_layer();
        }

        // Elsewhere, the tools and the selected layers are not visible.
        if self.module == Module::Develop {
            self.handle_develop_shortcuts(ctx);
        }
    }

    fn handle_neighbor_shortcuts(&mut self, ctx: &egui::Context) {
        // On the keyboard, they change a slider that has the focus.
        let has_focus = ctx.memory(|memory| memory.focused().is_some());
        let shortcuts = &self.settings.shortcuts;
        let is_pressed =
            |action| take_pressed(action, ctx) || (!has_focus && shortcuts.consume(action, ctx));
        if is_pressed(ShortcutAction::PreviousPhoto) {
            self.open_neighbor(ctx, -1);
        } else if is_pressed(ShortcutAction::NextPhoto) {
            self.open_neighbor(ctx, 1);
        }
    }

    fn handle_develop_shortcuts(&mut self, ctx: &egui::Context) {
        self.handle_neighbor_shortcuts(ctx);
        let shortcuts = self.settings.shortcuts.clone();
        if let Some(id) = self.session.as_ref().map(|s| s.image_ref().id)
            && self.library.library.image(id).is_some()
        {
            self.handle_mark_shortcuts(ctx, &[id]);
        }
        if shortcuts.consume(ShortcutAction::UngroupLayers, ctx) {
            self.ungroup_selected_layers();
        } else if shortcuts.consume(ShortcutAction::GroupLayers, ctx) {
            self.group_selected_layers();
        } else if shortcuts.consume(ShortcutAction::DuplicateLayer, ctx) {
            self.duplicate_selected_layers();
        } else if shortcuts.consume(ShortcutAction::ToggleLayer, ctx) {
            self.toggle_selected_layers();
        } else if shortcuts.consume(ShortcutAction::Delete, ctx) {
            if self.mask_tools.tool == CanvasTool::Repair {
                self.remove_selected_repair();
            } else {
                self.delete_selected_layers();
            }
        } else if shortcuts.consume(ShortcutAction::CopyAdjustments, ctx) {
            self.copy_adjustments(ctx);
        } else if shortcuts.consume(ShortcutAction::PasteAdjustments, ctx) {
            self.paste_adjustments(ctx);
        } else if shortcuts.consume(ShortcutAction::BrushSizeDown, ctx) {
            self.change_brush_size(false);
        } else if shortcuts.consume(ShortcutAction::BrushSizeUp, ctx) {
            self.change_brush_size(true);
        } else if shortcuts.consume(ShortcutAction::ShowBefore, ctx) && self.session.is_some() {
            self.toggle_before();
        } else if shortcuts.consume(ShortcutAction::ToggleCompare, ctx) && self.session.is_some() {
            self.toggle_compare();
        } else if shortcuts.consume(ShortcutAction::ToggleMaskOverlay, ctx) {
            self.mask_tools.show_mask = !self.mask_tools.show_mask;
        } else if shortcuts.consume(ShortcutAction::ToggleFilmstrip, ctx) {
            self.settings.show_filmstrip = !self.settings.show_filmstrip;
            self.save_settings();
        } else if shortcuts.consume(ShortcutAction::ToolCrop, ctx) {
            self.choose_tool(CanvasTool::Crop);
        } else if shortcuts.consume(ShortcutAction::ToolBrush, ctx) {
            self.choose_tool(CanvasTool::Brush);
        } else if shortcuts.consume(ShortcutAction::ToolRepair, ctx) {
            self.choose_tool(CanvasTool::Repair);
        } else if shortcuts.consume(ShortcutAction::ToolCursor, ctx)
            || shortcuts.consume(ShortcutAction::Cancel, ctx)
            || (self.mask_tools.tool.is_crop() && shortcuts.consume(ShortcutAction::OpenPhoto, ctx))
        {
            self.choose_tool(CanvasTool::None);
        }
    }

    /// Change the size of the tool that is used.
    fn change_brush_size(&mut self, is_larger: bool) {
        if self.mask_tools.tool == CanvasTool::Repair {
            self.change_repair_size(is_larger);
        } else {
            let step = if is_larger { 0.01 } else { -0.01 };
            self.mask_tools.brush.change_size(step);
        }
    }

    /// Toggle the before/after comparison slider on the canvas.
    pub(crate) fn toggle_compare(&mut self) {
        self.canvas.compare_position = match self.canvas.compare_position {
            Some(_) => None,
            None => Some(0.5),
        };
        self.show_before = false;
        self.show_status(if self.canvas.compare_position.is_some() {
            "Before/after compare on — drag the divider"
        } else {
            "Before/after compare off"
        });
    }

    /// The layer whose mask is edited on the photo.
    fn edited_layer(&self) -> Option<LayerId> {
        let is_editing = self.module == Module::Develop && !self.show_before && !self.is_focused();
        self.selection.primary().filter(|_| is_editing)
    }

    /// The layer whose mask is colored red. This includes layers without any changes,
    /// because nobody could see where they are.
    fn shown_mask(&self) -> Option<LayerId> {
        self.shown_mask_of(self.edited_layer()?)
    }

    /// The same for a layer in one of the windows.
    pub(crate) fn shown_mask_of(&self, layer: LayerId) -> Option<LayerId> {
        let layer = self.session.as_ref()?.graph().layer(layer)?;
        let is_neutral =
            layer.layer_type == LayerType::Adjustments(Adjustments::default()) && layer.enabled;
        let is_shown = self.mask_tools.show_mask || is_neutral;
        (layer.mask.is_some() && is_shown && !self.mask_tools.tool.is_crop()).then_some(layer.id)
    }

    /// Render the canvas with the visible part of the image, and the tools on top.
    pub(crate) fn ui_canvas(&mut self, ui: &mut egui::Ui) {
        if self.ui_opening_photo(ui, ui.available_rect_before_wrap()) {
            return;
        }
        let (geometry, is_cropping) = self.shown_geometry();
        let comparing = self.canvas.compare_position.is_some()
            && !is_cropping
            && (self.module == Module::Develop || self.is_focused())
            && !self.show_before;
        let shown = Shown {
            geometry,
            mask: self.shown_mask(),
            is_unedited: self.show_before,
        };
        let shown_before = Shown {
            is_unedited: true,
            ..shown
        };
        let Some(session) = &self.session else {
            if ImageCanvas::ui_empty(ui) {
                self.set_module(Module::Library);
            }
            return;
        };

        let area = ui.available_rect_before_wrap();
        let fingers_move = self.settings.second_window.fingers_move;
        self.canvas.fingers_move = fingers_move && self.mask_tools.tool.paints();
        let photo_size = session.photo_size();
        let image_size = geometry.output_size(photo_size);
        let ctx = ui.ctx().clone();
        let mut result = Ok(());
        let mut result_before = Ok(());
        let mut has_preview = true;

        let clicked = if comparing {
            self.canvas.ui_compare(
                ui,
                image_size,
                |view| {
                    let frame;
                    (frame, result) =
                        self.preview
                            .update(&ctx, &self.renderer, session, view, shown);
                    frame
                },
                |view| {
                    let frame;
                    (frame, result_before) = self.preview_before.update(
                        &ctx,
                        &self.renderer,
                        session,
                        view,
                        shown_before,
                    );
                    frame
                },
            )
        } else {
            self.canvas.ui(ui, image_size, |view| {
                let frame;
                (frame, result) = self
                    .preview
                    .update(&ctx, &self.renderer, session, view, shown);
                has_preview = frame.is_some() || result.is_err();
                frame
            })
        };
        if let Err(e) = result {
            self.show_error("Failed to update preview", &*e);
        }
        if let Err(e) = result_before {
            self.show_error("Failed to update before preview", &*e);
        }

        let drawn = self.canvas.image_rect(area, image_size);
        if !has_preview && !is_cropping {
            self.paint_until_preview(ui, area, drawn);
        }
        let map = ScreenMap::new(drawn, &geometry, photo_size);
        self.paint_focus_points(ui, area, &map);
        self.show_pen_of_second_window(ui, area, &map);
        if self.is_focused() {
            return;
        }
        if is_cropping {
            self.ui_crop(ui, area, drawn, &map);
        } else if self.module == Module::Develop && !self.show_before && !comparing {
            self.ui_canvas_tools(ui, area, &map);
        }
        self.ui_loupe_on_canvas(ui, area, drawn, clicked);
        self.ui_canvas_note(ui, area);
        self.canvas.ui_zoom(ui, area, image_size);
    }

    /// Render and use the tools for the selected layer's mask, or for picking a color.
    pub(crate) fn ui_canvas_tools(&mut self, ui: &mut egui::Ui, area: egui::Rect, map: &ScreenMap) {
        let tool = self.mask_tools.tool;
        if tool.paints() && self.settings.second_window.fingers_move && is_finger(ui.ctx()) {
            // They move the photo.
            return;
        }
        if tool == CanvasTool::Brush {
            self.prepare_brush(ui, area);
        }
        if self.mask_tools.tool == CanvasTool::Repair {
            self.ui_repair(ui, area, map);
        } else if self.mask_tools.tool.draws_area() {
            self.ui_draw_area(ui, area, map);
        } else if self.mask_tools.tool == CanvasTool::PickRangeColor {
            if let Some(position) = picked_position(ui, area, map) {
                self.pick_range_color(position, ui.input(|i| i.modifiers.shift));
                ui.ctx().request_repaint();
            }
        } else if self.mask_tools.tool.is_for_color() {
            if let Some(position) = picked_position(ui, area, map) {
                if self.mask_tools.tool == CanvasTool::PickGrey {
                    self.pick_white_balance(position);
                } else {
                    self.pick_mixer_color(position);
                }
                ui.ctx().request_repaint();
            }
        } else if let Some((session, layer)) = self.session.as_mut().zip(self.selection.primary()) {
            match self
                .mask_tools
                .ui(ui, area, map, session, layer, &self.settings.pen)
            {
                Ok(outcome) => {
                    if outcome.changed {
                        self.mark_edits_dirty();
                        // The photo was drawn before the change.
                        ui.ctx().request_repaint();
                    }
                }
                Err(e) => self.show_error("Failed to edit mask", &e),
            }
        }
    }

    fn pick_white_balance(&mut self, position: [f32; 2]) {
        let layer = self.selection.primary();
        let Some(session) = &mut self.session else {
            return;
        };
        match session.pick_white_balance(position, layer) {
            Ok(true) => {
                self.mask_tools.tool = CanvasTool::None;
                self.mark_edits_dirty();
                self.show_status("White balance set");
            }
            Ok(false) => {
                self.show_status("Too dark to see a color there. Click on a brighter gray");
            }
            Err(e) => self.show_error("Failed to pick white balance", &e),
        }
    }

    /// Choose the color at a position in the color mixer.
    fn pick_mixer_color(&mut self, position: [f32; 2]) {
        let Some(session) = &self.session else { return };
        let color = match session.mixer_color_at(position, self.selection.primary()) {
            Ok(Some(color)) => color,
            Ok(None) => {
                self.show_status("There is no color to change. Click on something less gray");
                return;
            }
            Err(e) => {
                self.show_error("Failed to pick a mixer color", &e);
                return;
            }
        };
        self.adjustment_tools.color.mixer_color = color;
        self.mask_tools.tool = CanvasTool::None;
        self.show_status(format!("{} chosen in the color mixer", color.name()));
    }

    /// Render the photo with the panels for editing it.
    fn ui_editor(&mut self, ui: &mut egui::Ui) {
        let is_shown = !self.is_focused();
        // The panels still belong to the photo before it.
        let is_opening = self.shown_opening().is_some();
        let panel = egui::Panel::right("side_dock")
            .default_size(300.0)
            .size_range(240.0..=500.0)
            .resizable(true);
        show_panel(ui, panel, is_shown, |ui| {
            if is_opening {
                ui.disable();
            }
            ui.add_space(6.0);
            self.ui_develop_tabs(ui);
            self.ui_variant_selector(ui);
            self.ui_look_section(ui);
            self.ui_presets(ui);
            if self.develop_tab() == DevelopTab::Detail
                && self.mask_tools.tool != CanvasTool::Repair
                && self.session.is_some()
            {
                self.ui_loupe(ui);
            } else {
                self.ui_histogram(ui);
            }
            self.ui_develop_tab(ui);
        });
        show_panel(ui, egui::Panel::top("tool_bar"), is_shown, |ui| {
            if is_opening {
                ui.disable();
            }
            ui.add_space(3.0);
            self.ui_tool_bar(ui);
            ui.add_space(3.0);
        });
        let panel = egui::Panel::bottom("filmstrip")
            .resizable(false)
            .exact_size(filmstrip::height(ui.ctx()));
        show_panel(ui, panel, is_shown && self.settings.show_filmstrip, |ui| {
            ui.add_space(4.0);
            self.ui_filmstrip(ui);
            ui.add_space(4.0);
        });

        // The image canvas. It must be added last, after all other panels.
        if self.is_focused() {
            self.ui_focus_mode(ui);
            return;
        }
        egui::CentralPanel::default().show(ui, |ui| {
            self.ui_canvas(ui);
        });
    }

    /// Render the tools of the chosen tab.
    fn ui_develop_tab(&mut self, ui: &mut egui::Ui) {
        if self.mask_tools.tool == CanvasTool::Repair {
            self.ui_repair_settings(ui);
            return;
        }
        let tab = self.develop_tab();
        if tab.is_for_layers() {
            self.ui_dock(ui);
            return;
        }
        if self.session.is_none() {
            ui.weak("No photo is open");
            return;
        }
        egui::ScrollArea::vertical()
            .id_salt(tab.name())
            .auto_shrink(false)
            .show(ui, |ui| match tab {
                DevelopTab::Lens => self.ui_lens(ui),
                DevelopTab::Crop => self.ui_crop_settings(ui),
                DevelopTab::History => self.ui_history(ui),
                _ => self.ui_info(ui),
            });
    }

    /// Render the panels that the user can arrange.
    fn ui_dock(&mut self, ui: &mut egui::Ui) {
        let mut dock_state = std::mem::replace(&mut self.settings.dock, default_dock());
        let mut viewer = AppTabViewer { app: self };
        DockArea::new(&mut dock_state)
            .show_close_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_inside(ui, &mut viewer);
        self.settings.dock = dock_state;
    }

    /// Render the status bar.
    fn ui_status_bar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            let color = if self.status_is_error {
                ui.visuals().error_fg_color
            } else {
                ui.visuals().weak_text_color()
            };
            ui.colored_label(color, &self.status_message);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if self.tasks.is_busy() {
                    ui.spinner();
                }
                self.ui_import_progress(ui);
                self.ui_interrupted_import(ui);
                self.ui_watch_status(ui);
                self.ui_search_progress(ui);
                self.ui_similar_status(ui);
                self.ui_export_status(ui);
                if self.catalog.is_some() {
                    let count = self
                        .image_count
                        .max(self.library.library.count(Place::AllPhotos));
                    ui.label(format!(
                        "{} photo{}",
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

/// Files that backups contain in addition to the catalog.
pub(crate) fn backup_files() -> AppFiles {
    AppFiles {
        settings: settings_path(),
        presets: presets_path(),
        export_presets: export_presets_path(),
        import_presets: import_presets_path(),
        layer_templates: layer_templates_path(),
        settings_profiles: settings_profiles_path(),
        themes: themes_path(),
        add_ons: AddOns {
            looks: looks_path(),
            lens_profiles: lens_profiles_path(),
            plugins: plugins_path(),
        },
        color_profiles: default_catalog().with_file_name("color-profiles"),
    }
}

/// Location of the catalog.
pub(crate) fn default_catalog() -> PathBuf {
    catalog_path("lumenark", "lumcat")
}

/// Location of the photos that are not exported yet.
pub(crate) fn export_queue_path() -> PathBuf {
    default_catalog().with_file_name("export-queue.json")
}

/// The app was called Apertune before. Edits saved under that name are copied on the first
/// start.
pub(crate) fn previous_catalog() -> PathBuf {
    catalog_path("apertune", "apcat")
}

/// Location of an app's default catalog in the user's data directory.
fn catalog_path(app: &str, extension: &str) -> PathBuf {
    directories::ProjectDirs::from("dev", app, app)
        .map(|dirs| dirs.data_dir().join(format!("default.{extension}")))
        .unwrap_or_else(|| PathBuf::from(format!("{app}.{extension}")))
}

/// Folder with imported looks and camera profiles, next to the catalog.
fn looks_path() -> PathBuf {
    default_catalog().with_file_name("looks")
}

/// Folder with imported lens profiles, next to the catalog.
fn lens_profiles_path() -> PathBuf {
    default_catalog().with_file_name("lens-profiles")
}

/// Folder with the user's plugins, next to the catalog.
fn plugins_path() -> PathBuf {
    default_catalog().with_file_name("plugins")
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

/// Location of develop presets in the user's configuration directory.
fn presets_path() -> PathBuf {
    directories::ProjectDirs::from("dev", "lumenark", "lumenark")
        .map(|dirs| dirs.config_dir().join("presets.json"))
        .unwrap_or_else(|| PathBuf::from("lumenark-presets.json"))
}

/// Location of the user's export presets, next to the develop presets.
fn export_presets_path() -> PathBuf {
    presets_path().with_file_name("export-presets.json")
}

/// Location of the user's import presets.
fn import_presets_path() -> PathBuf {
    presets_path().with_file_name("import-presets.json")
}

/// Location of the user's settings profiles.
fn settings_profiles_path() -> PathBuf {
    presets_path().with_file_name("settings-profiles.json")
}

/// Location of the user's themes.
fn themes_path() -> PathBuf {
    presets_path().with_file_name("themes.json")
}

/// Location of the user's layer templates.
pub(crate) fn layer_templates_path() -> PathBuf {
    presets_path().with_file_name("layer-templates.json")
}

impl eframe::App for LumenarkApp {
    fn ui(&mut self, ui: &mut egui::Ui, frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();

        self.follow_second_screen(ctx, frame);

        self.follow_screen(ctx);

        self.follow_keyboard_zoom(ctx);
        self.handle_finished_tasks(ctx);
        self.handle_tethering(ctx);
        self.handle_watched_photos(ctx);

        // Keyboard shortcuts.
        self.handle_tablet_keys(ctx, false);
        self.handle_keyboard_shortcuts(ctx);

        #[cfg(debug_assertions)]
        {
            if self.renderer.reload_changed_shaders() {
                self.invalidate_previews();
                self.histogram.invalidate();
            }
            // Check again even without user input.
            ctx.request_repaint_after(std::time::Duration::from_secs(1));
        }

        // Toolbar at top
        self.check_focus_mode(ctx);
        let is_shown = !self.is_focused();
        show_panel(ui, egui::Panel::top("toolbar"), is_shown, |ui| {
            ui.add_space(4.0);
            self.ui_toolbar(ui);
            ui.add_space(4.0);
        });

        // Status bar at bottom
        show_panel(ui, egui::Panel::bottom("status"), is_shown, |ui| {
            ui.add_space(2.0);
            self.ui_status_bar(ui);
            ui.add_space(2.0);
        });

        match self.module {
            // The photo is shown there when it is ready.
            Module::Library if self.is_opening_in_develop() => self.ui_editor(ui),
            Module::Library => self.ui_library(ui),
            Module::Develop => self.ui_editor(ui),
            Module::Export => self.ui_export(ui),
        }
        self.update_import_history(ctx);
        self.ui_import_history(ctx);
        self.ui_import_report(ctx);
        self.ui_backups(ctx);
        self.ui_sidecar_questions(ctx);
        self.ui_pair_question(ctx);
        self.ui_description_question(ctx);
        self.ui_time_dialog(ctx);
        self.ui_template_dialog(ctx);
        self.ui_preset_window(ctx);
        self.ui_reset_photos(ctx);
        self.update_preset_names();
        self.ui_node_view(ctx);
        self.ui_watch_dialog(ctx);
        self.ui_tether_dialogs(ctx);
        self.ui_project_settings_dialog(ctx);

        // Settings overlay window
        self.ui_settings(ctx);
        self.ui_about(ctx);
        self.ui_second_window(ctx);

        if self.renderer.is_device_lost() {
            self.exit_after_device_loss();
        }
        if let Some(notice) = self.renderer.take_notice() {
            self.status_message = format!("{} — {notice}", self.status_message);
        }

        // Save when the user lets go, not on every step of a drag. That is also
        // what one undo step contains.
        if !self.is_any_pointer_down(ctx) {
            if let Some(session) = &mut self.session {
                session.finish_step();
            }
            self.save_automatically(ctx);
            self.write_sidecars_automatically(ctx);
            self.check_files(ctx);
            self.read_descriptions_automatically(ctx);
        }
        self.save_export_queue(ctx);
        self.read_ahead(ctx);
        // Every setting is changed with the mouse.
        if ctx.input(|i| i.pointer.any_released()) || self.second_window.is_released {
            self.save_settings();
        }
    }

    fn on_exit(&mut self) {
        // The app ends once all tasks have.
        self.import.interrupt();
        if !self.tether.is_running() {
            self.watch.stop();
        }
        self.missing_files.cancel();
        self.similar.cancel();
        self.description_reader.cancel();
        self.finish_descriptions(&[]);
        self.save_settings();
        if let Err(e) = self.save_edits() {
            error!(error = %e, "Failed to save edits");
            rfd::MessageDialog::new()
                .set_level(rfd::MessageLevel::Error)
                .set_title("Lumenark")
                .set_description(format!("Your latest edits could not be saved: {e}"))
                .show();
        }
        self.end_export();
        self.tether.end();
        self.watch.end();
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

/// What the user sees for a virtual copy.
fn copy_name(variant: u32) -> String {
    match variant {
        0 => "Original".to_string(),
        number => format!("Copy {number}"),
    }
}
