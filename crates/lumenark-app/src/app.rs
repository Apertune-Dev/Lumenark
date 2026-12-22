//! Main application state and UI layout.
//!
//! This module only handles widgets, dialogs, and status messages. Workflows
//! live in `lumenark-services` so other frontends can share them.

use std::path::{Path, PathBuf};

use eframe::{egui, egui_wgpu};
use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::BaseAdjustments;
use lumenark_services::{ImageSession, Renderer, export_image, open_image};
use tracing::error;

use crate::canvas::ImageCanvas;
use crate::histogram::HistogramView;
use crate::preview::PreviewTexture;
use crate::theme;

/// A main view, chosen with the module switcher.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Module {
    Develop,
    Export,
}

/// Main application state.
pub struct LumenarkApp {
    /// The catalog database. `None` if it could not be opened.
    catalog: Option<Catalog>,
    /// The image being edited.
    session: Option<ImageSession>,
    /// Whether the session has edits that are not in the catalog yet.
    unsaved_edits: bool,
    /// The active module.
    module: Module,
    /// Renders previews and exports.
    renderer: Renderer,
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
    /// Export quality setting.
    export_quality: u8,
}

impl LumenarkApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::apply(&cc.egui_ctx);

        let mut app = Self {
            catalog: None,
            session: None,
            unsaved_edits: false,
            module: Module::Develop,
            renderer: create_renderer(&cc.egui_ctx, cc.wgpu_render_state.as_ref()),
            preview: PreviewTexture::new(cc.wgpu_render_state.clone()),
            histogram: HistogramView::default(),
            canvas: ImageCanvas::default(),
            status_message: "Ready".to_string(),
            status_is_error: false,
            export_quality: 90,
        };

        match open_default_catalog() {
            Ok(catalog) => app.catalog = Some(catalog),
            Err(e) => app.show_error("Catalog unavailable, edits will not be saved", &e),
        }
        app
    }

    fn show_status(&mut self, message: impl Into<String>) {
        self.status_message = message.into();
        self.status_is_error = false;
    }

    /// Log an error and show it in the status bar.
    fn show_error(&mut self, context: &str, e: &dyn std::error::Error) {
        error!(error = %e, "{context}");
        self.status_message = format!("{context}: {e}");
        self.status_is_error = true;
    }

    /// Ask for an image file and open it.
    fn open_with_dialog(&mut self) {
        let file = rfd::FileDialog::new()
            .add_filter("Images", &["jpg", "jpeg", "png"])
            .pick_file();

        if let Some(path) = file {
            self.open(&path);
        }
    }

    /// Open an image. On failure the current image stays open.
    fn open(&mut self, path: &Path) {
        self.save_edits();

        match open_image(self.catalog.as_ref(), &self.renderer, path) {
            Ok(session) => {
                let info = session.image_ref();
                self.show_status(format!(
                    "Loaded: {} ({}x{})",
                    info.filename, info.width, info.height
                ));
                self.canvas.reset_view();
                self.histogram.reset();
                self.preview.invalidate();
                self.session = Some(session);
            }
            Err(e) => self.show_error("Failed to open image", &e),
        }
    }

    /// Apply a new exposure value and refresh the preview.
    fn set_exposure(&mut self, ev: f32) {
        let Some(session) = &mut self.session else {
            return;
        };
        session.set_exposure(ev);
        self.unsaved_edits = true;
        self.preview.invalidate();
        self.histogram.invalidate();
    }

    /// Write pending edits to the catalog. A failure is reported once, not retried.
    ///
    /// Returns `false` if there are edits that could not be saved.
    fn save_edits(&mut self) -> bool {
        if !std::mem::take(&mut self.unsaved_edits) {
            return true;
        }
        if let (Some(catalog), Some(session)) = (&self.catalog, &self.session)
            && let Err(e) = session.save(catalog)
        {
            self.show_error("Failed to save edits", &e);
            return false;
        }
        self.catalog.is_some()
    }

    /// Save edits, tell the user, and exit, because the window cannot be drawn.
    fn exit_after_device_loss(&mut self) -> ! {
        let saved = if self.save_edits() {
            "Your edits are saved."
        } else {
            "Your latest edits could not be saved."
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
    fn export_with_dialog(&mut self) {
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
            .set_file_name(format!("{stem}_edited.jpg"))
            .save_file();
        let Some(path) = file else { return };

        let result = export_image(
            self.catalog.as_ref(),
            &self.renderer,
            session,
            &path,
            self.export_quality,
        );
        match result {
            Ok(()) => self.show_status(format!("Exported: {}", path.display())),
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
                self.open_with_dialog();
            }

            // Right to left, so the last module comes first.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.selectable_value(&mut self.module, Module::Export, "Export");
                ui_planned_module(ui, "Layers");
                ui.selectable_value(&mut self.module, Module::Develop, "Develop");
                ui_planned_module(ui, "Library");
            });
        });
    }

    /// Render the Develop panel.
    fn ui_develop_panel(&mut self, ui: &mut egui::Ui) {
        if let Some(session) = &self.session
            && let Err(e) = self.histogram.update(ui.ctx(), &self.renderer, session)
        {
            self.show_error("Failed to calculate histogram", &e);
        }
        self.histogram.ui(ui);
        ui.separator();

        let mut ev = self
            .session
            .as_ref()
            .map_or(0.0, |session| session.graph().base.exposure);

        ui.add_enabled_ui(self.session.is_some(), |ui| {
            let mut reset = false;
            ui.horizontal(|ui| {
                ui.strong("Exposure");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    reset |= ui.small_button("Reset").clicked();
                });
            });

            ui.horizontal(|ui| {
                reset |= ui
                    .add(egui::Label::new("Exposure").sense(egui::Sense::click()))
                    .on_hover_text("Double-click to reset")
                    .double_clicked();

                let slider = egui::Slider::new(&mut ev, BaseAdjustments::EXPOSURE_RANGE)
                    .step_by(0.05)
                    .custom_formatter(|value, _| format!("{value:+.2}"));
                if ui.add(slider).changed() {
                    self.set_exposure(ev);
                }
            });

            if reset {
                self.set_exposure(0.0);
            }
        });

        if let Some(session) = &self.session {
            let image_ref = session.image_ref();
            ui.separator();
            ui.strong("Info");
            ui.label(format!("File: {}", image_ref.filename));
            ui.label(format!("Size: {}×{}", image_ref.width, image_ref.height));
            ui.label(format!("Format: {}", image_ref.format));
        }
    }

    /// Render the Export panel.
    fn ui_export_panel(&mut self, ui: &mut egui::Ui) {
        ui.strong("File");
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            ui.horizontal(|ui| {
                ui.label("JPEG quality");
                ui.add(egui::Slider::new(&mut self.export_quality, 1..=100));
            });
            ui.add_space(8.0);
            if ui.button("Export…").clicked() {
                self.export_with_dialog();
            }
        });
    }

    /// Render the canvas with the visible part of the image.
    fn ui_canvas(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else {
            ImageCanvas::ui_empty(ui);
            return;
        };

        let ctx = ui.ctx().clone();
        let mut result = Ok(());
        self.canvas.ui(ui, session.size(), |view| {
            result = self.preview.update(&ctx, &self.renderer, session, view);
            self.preview.texture()
        });
        if let Err(e) = result {
            self.show_error("Failed to update preview", &e);
        }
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
                if let Some(catalog) = &self.catalog
                    && let Ok(count) = catalog.count()
                {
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
        .on_uncaptured_error(Box::new(|e| error!(error = %e, "Graphics error")));

    let ctx = ctx.clone();
    Renderer::for_window(
        &state.adapter.get_info(),
        state.device.clone(),
        state.queue.clone(),
        // Run `update` soon, which handles the loss.
        move || ctx.request_repaint(),
    )
}

/// Show a module that is designed but not built yet.
fn ui_planned_module(ui: &mut egui::Ui, name: &str) {
    ui.add_enabled(false, egui::SelectableLabel::new(false, name))
        .on_disabled_hover_text("Not available yet");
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

impl eframe::App for LumenarkApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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
        egui::TopBottomPanel::top("toolbar").show(ctx, |ui| {
            ui.add_space(4.0);
            self.ui_toolbar(ui);
            ui.add_space(4.0);
        });

        // Status bar at bottom
        egui::TopBottomPanel::bottom("status").show(ctx, |ui| {
            ui.add_space(2.0);
            self.ui_status_bar(ui);
            ui.add_space(2.0);
        });

        // Tools of the active module
        egui::SidePanel::right("tools")
            .default_width(304.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                ui.set_min_width(ui.available_width()); // same panel width in every module
                match self.module {
                    Module::Develop => self.ui_develop_panel(ui),
                    Module::Export => self.ui_export_panel(ui),
                }
            });

        // Central canvas
        egui::CentralPanel::default().show(ctx, |ui| {
            self.ui_canvas(ui);
        });

        if self.renderer.is_device_lost() {
            self.exit_after_device_loss();
        }
        if let Some(notice) = self.renderer.take_notice() {
            self.status_message = format!("{} — {notice}", self.status_message);
        }

        // Save when the user lets go, not on every step of a drag.
        if !ctx.input(|i| i.pointer.any_down()) {
            self.save_edits();
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_edits();
    }
}

impl Drop for LumenarkApp {
    /// Save edits even if the app ends because of a panic.
    fn drop(&mut self) {
        self.save_edits();
    }
}
