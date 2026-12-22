//! Main application state and UI layout.

use std::path::PathBuf;

use apertune_catalog::Catalog;
use apertune_core::{EditGraph, ImageFormat, ImageRef, Layer};
use apertune_image::{apply_edit_graph, decode_image, encode_image};
use eframe::egui;
use tracing::{error, info};

use crate::canvas::ImageCanvas;

/// Main application state.
pub struct ApertuneApp {
    /// The catalog database.
    catalog: Option<Catalog>,
    /// Currently loaded image (decoded pixels).
    current_image: Option<image::RgbaImage>,
    /// Reference to the current image in the catalog.
    current_image_ref: Option<ImageRef>,
    /// Edit graph for the current image.
    current_edit_graph: Option<EditGraph>,
    /// The image canvas widget.
    canvas: ImageCanvas,
    /// Current exposure value (for the slider).
    exposure_ev: f32,
    /// Status message shown in the status bar.
    status_message: String,
    /// Whether a status message is an error.
    status_is_error: bool,
    /// Export quality setting.
    export_quality: u8,
}

impl ApertuneApp {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        // Determine catalog path in user data directory
        let catalog_path = directories::ProjectDirs::from("dev", "apertune", "apertune")
            .map(|dirs| dirs.data_dir().join("default.apcat"))
            .unwrap_or_else(|| PathBuf::from("apertune.apcat"));

        // Try to open existing catalog, or create a new one
        let catalog = match Catalog::open(&catalog_path) {
            Ok(c) => {
                info!(path = %catalog_path.display(), "Opened existing catalog");
                Some(c)
            }
            Err(_) => match Catalog::create(&catalog_path) {
                Ok(c) => {
                    info!(path = %catalog_path.display(), "Created new catalog");
                    Some(c)
                }
                Err(e) => {
                    error!(error = %e, "Failed to create catalog");
                    None
                }
            },
        };

        Self {
            catalog,
            current_image: None,
            current_image_ref: None,
            current_edit_graph: None,
            canvas: ImageCanvas::new(),
            exposure_ev: 0.0,
            status_message: "Ready".to_string(),
            status_is_error: false,
            export_quality: 90,
        }
    }

    /// Set a status message.
    fn set_status(&mut self, message: impl Into<String>, is_error: bool) {
        self.status_message = message.into();
        self.status_is_error = is_error;
    }

    /// Open a file dialog and import the selected image.
    fn open_image(&mut self) {
        let file = rfd::FileDialog::new()
            .add_filter("Images", &["jpg", "jpeg", "png"])
            .pick_file();

        if let Some(path) = file {
            self.import_image(&path);
        }
    }

    /// Import an image from a file path.
    fn import_image(&mut self, path: &std::path::Path) {
        info!(path = %path.display(), "Importing image");

        // Decode the image
        let img = match decode_image(path) {
            Ok(img) => img,
            Err(e) => {
                error!(error = %e, "Failed to decode image");
                self.set_status(format!("Failed to decode: {}", e), true);
                return;
            }
        };

        let (width, height) = (img.width(), img.height());

        // Detect format from extension
        let format = path
            .extension()
            .and_then(|e| e.to_str())
            .and_then(ImageFormat::from_extension)
            .unwrap_or(ImageFormat::Jpeg);

        // Compute a simple hash (filename + dimensions for M1)
        let file_hash = format!("{}:{}:{}", path.display(), width, height);

        // Create image reference
        let image_ref = ImageRef::new(path.to_path_buf(), width, height, format, file_hash);
        let image_id = image_ref.id;

        // Insert into catalog
        if let Some(catalog) = &self.catalog {
            // Check if already imported
            match catalog.find_by_path(path) {
                Ok(Some(existing)) => {
                    info!(id = %existing.id, "Image already in catalog, loading existing");
                    // Load existing edit graph
                    if let Ok((_, graph)) = catalog.get_image(existing.id) {
                        self.exposure_ev = graph.total_exposure_ev();
                        self.current_edit_graph = Some(graph);
                    }
                    self.current_image_ref = Some(existing);
                }
                Ok(None) => {
                    if let Err(e) = catalog.insert_image(&image_ref) {
                        error!(error = %e, "Failed to insert image into catalog");
                        self.set_status(format!("Catalog error: {}", e), true);
                        return;
                    }
                    self.current_edit_graph = Some(EditGraph::new(image_id));
                    self.current_image_ref = Some(image_ref);
                    self.exposure_ev = 0.0;
                }
                Err(e) => {
                    error!(error = %e, "Catalog lookup failed");
                    self.set_status(format!("Catalog error: {}", e), true);
                    return;
                }
            }
        } else {
            // No catalog — still allow viewing
            self.current_image_ref = Some(image_ref);
            self.current_edit_graph = Some(EditGraph::new(image_id));
            self.exposure_ev = 0.0;
        }

        // Store the decoded image and update canvas
        self.canvas.set_image(img.clone());
        self.current_image = Some(img);

        let filename = path
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_default();
        self.set_status(
            format!("Loaded: {} ({}x{})", filename, width, height),
            false,
        );
    }

    /// Handle exposure slider change.
    fn on_exposure_changed(&mut self, new_ev: f32) {
        self.exposure_ev = new_ev;

        // Update the edit graph
        if let Some(graph) = &mut self.current_edit_graph {
            // For M1, we keep a single exposure layer and update it
            if graph.layers.is_empty() {
                graph.add_layer(Layer::exposure(new_ev));
            } else if let Some(layer) = graph.layers.first_mut() {
                layer.layer_type = apertune_core::LayerType::Exposure { ev: new_ev };
            }

            // Persist to catalog
            if let (Some(catalog), Some(image_ref)) = (&self.catalog, &self.current_image_ref)
                && let Err(e) = catalog.update_edit_graph(image_ref.id, graph)
            {
                error!(error = %e, "Failed to save edit graph");
            }
        }

        // Re-render the preview
        self.update_preview();
    }

    /// Re-render the preview with current edit graph applied.
    fn update_preview(&mut self) {
        if let (Some(original), Some(graph)) = (&self.current_image, &self.current_edit_graph) {
            let mut processed = original.clone();
            apply_edit_graph(&mut processed, graph);
            self.canvas.set_image(processed);
        }
    }

    /// Export the current image with edits applied.
    fn export_image(&mut self) {
        let (Some(img), Some(graph), Some(image_ref)) = (
            &self.current_image,
            &self.current_edit_graph,
            &self.current_image_ref,
        ) else {
            self.set_status("No image loaded", true);
            return;
        };

        let default_name = format!(
            "{}_edited.jpg",
            image_ref
                .filename
                .rsplit_once('.')
                .map(|(name, _)| name)
                .unwrap_or(&image_ref.filename)
        );

        let file = rfd::FileDialog::new()
            .add_filter("JPEG", &["jpg", "jpeg"])
            .add_filter("PNG", &["png"])
            .set_file_name(&default_name)
            .save_file();

        let Some(path) = file else { return };

        info!(path = %path.display(), "Exporting image");

        // Apply edits to a copy
        let mut processed = img.clone();
        apply_edit_graph(&mut processed, graph);

        // Encode
        match encode_image(&processed, &path, self.export_quality) {
            Ok(()) => {
                info!(path = %path.display(), "Export successful");
                self.set_status(format!("Exported: {}", path.display()), false);
            }
            Err(e) => {
                error!(error = %e, "Export failed");
                self.set_status(format!("Export failed: {}", e), true);
            }
        }
    }

    /// Render the toolbar.
    fn ui_toolbar(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.heading("Apertune");
            ui.separator();

            if ui.button("Open…").clicked() {
                self.open_image();
            }

            ui.add_enabled_ui(self.current_image.is_some(), |ui| {
                if ui.button("Export…").clicked() {
                    self.export_image();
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

        ui.add_enabled_ui(self.current_image.is_some(), |ui| {
            ui.label("Exposure");
            let response = ui.add(
                egui::Slider::new(&mut self.exposure_ev, -2.0..=2.0)
                    .step_by(0.01)
                    .suffix(" EV")
                    .show_value(true),
            );

            if response.changed() {
                let ev = self.exposure_ev;
                self.on_exposure_changed(ev);
            }

            ui.add_space(8.0);

            // Show current EV value
            ui.horizontal(|ui| {
                ui.label("Current:");
                ui.monospace(format!("{:+.2} EV", self.exposure_ev));
            });

            if ui.button("Reset").clicked() {
                self.on_exposure_changed(0.0);
            }
        });

        ui.separator();
        ui.heading("Export");
        ui.add_enabled_ui(self.current_image.is_some(), |ui| {
            ui.horizontal(|ui| {
                ui.label("Quality:");
                ui.add(egui::Slider::new(&mut self.export_quality, 1..=100).suffix("%"));
            });
        });

        // Image info
        if let Some(image_ref) = &self.current_image_ref {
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
