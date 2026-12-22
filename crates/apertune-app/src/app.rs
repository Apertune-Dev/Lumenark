//! Main application state and UI layout.
//!
//! This module only handles widgets, dialogs, and status messages. Workflows
//! live in `apertune-services` so other frontends can share them.

use std::path::{Path, PathBuf};

use apertune_catalog::Catalog;
use apertune_services::{ImageSession, export_image, open_image};
use eframe::egui;
use tracing::error;

use crate::canvas::ImageCanvas;

/// Main application state.
pub struct ApertuneApp {
    /// The catalog database. `None` if it could not be opened.
    catalog: Option<Catalog>,
    /// The image being edited.
    session: Option<ImageSession>,
    /// The image canvas widget.
    canvas: ImageCanvas,
    /// Status message shown in the status bar.
    status_message: String,
    /// Whether a status message is an error.
    status_is_error: bool,
    /// Export quality setting.
    export_quality: u8,
}

impl ApertuneApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        let mut app = Self {
            catalog: None,
            session: None,
            canvas: ImageCanvas::new(),
            status_message: "Ready".to_string(),
            status_is_error: false,
            export_quality: 90,
        };

        match Catalog::open_or_create(&catalog_path()) {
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
        match open_image(self.catalog.as_ref(), path) {
            Ok(session) => {
                let info = session.image_ref();
                self.show_status(format!(
                    "Loaded: {} ({}x{})",
                    info.filename, info.width, info.height
                ));
                self.canvas.set_image(session.render());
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
        let saved = session.set_exposure(self.catalog.as_ref(), ev);
        self.canvas.update_image(session.render());

        if let Err(e) = saved {
            self.show_error("Failed to save edits", &e);
        }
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

        match export_image(self.catalog.as_ref(), session, &path, self.export_quality) {
            Ok(()) => self.show_status(format!("Exported: {}", path.display())),
            Err(e) => self.show_error("Export failed", &e),
        }
    }

    /// Render the toolbar.
    fn ui_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Apertune");
            ui.separator();

            if ui.button("Open…").clicked() {
                self.open_with_dialog();
            }

            ui.add_enabled_ui(self.session.is_some(), |ui| {
                if ui.button("Export…").clicked() {
                    self.export_with_dialog();
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(format!("v{}", env!("CARGO_PKG_VERSION")));
            });
        });
    }

    /// Render the right panel with adjustment controls.
    fn ui_right_panel(&mut self, ui: &mut egui::Ui) {
        ui.heading("Adjustments");
        ui.separator();

        let mut ev = self
            .session
            .as_ref()
            .map_or(0.0, |session| session.graph().total_exposure_ev());

        ui.add_enabled_ui(self.session.is_some(), |ui| {
            ui.label("Exposure");
            let response = ui.add(
                egui::Slider::new(&mut ev, -2.0..=2.0)
                    .step_by(0.01)
                    .suffix(" EV")
                    .show_value(true),
            );

            if response.changed() {
                self.set_exposure(ev);
            }

            ui.add_space(8.0);

            // Show current EV value
            ui.horizontal(|ui| {
                ui.label("Current:");
                ui.monospace(format!("{ev:+.2} EV"));
            });

            if ui.button("Reset").clicked() {
                self.set_exposure(0.0);
            }
        });

        ui.separator();
        ui.heading("Export");
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Quality:");
                ui.add(egui::Slider::new(&mut self.export_quality, 1..=100).suffix("%"));
            });
        });

        // Image info
        if let Some(session) = &self.session {
            let image_ref = session.image_ref();
            ui.separator();
            ui.heading("Info");
            ui.label(format!("File: {}", image_ref.filename));
            ui.label(format!("Size: {}×{}", image_ref.width, image_ref.height));
            ui.label(format!("Format: {}", image_ref.format));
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

/// Location of the default catalog in the user's data directory.
fn catalog_path() -> PathBuf {
    directories::ProjectDirs::from("dev", "apertune", "apertune")
        .map(|dirs| dirs.data_dir().join("default.apcat"))
        .unwrap_or_else(|| PathBuf::from("apertune.apcat"))
}

impl eframe::App for ApertuneApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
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

        // Right panel with adjustments
        egui::SidePanel::right("adjustments")
            .default_width(250.0)
            .show(ctx, |ui| {
                ui.add_space(8.0);
                self.ui_right_panel(ui);
            });

        // Central canvas
        egui::CentralPanel::default().show(ctx, |ui| {
            self.canvas.ui(ui);
        });
    }
}
