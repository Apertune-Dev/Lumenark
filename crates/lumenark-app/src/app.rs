//! Main application state and UI layout.
//!
//! This module only handles widgets, dialogs, and status messages. Workflows
//! live in `lumenark-services` so other frontends can share them.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use eframe::{egui, egui_wgpu};
use egui_dock::{DockArea, DockState, TabViewer};
use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::{
    BaseAdjustments, BlendMode, BrushStroke, ColorTag, Layer, LayerId, LayerType, MaskCombine,
    MaskShape,
};
use lumenark_services::{
    ImageSession, Renderer, add_brush_stroke, add_layer, add_mask_component, clear_brush_strokes,
    duplicate_layer, export_image, group_layers, open_image, remove_layer, remove_mask_component,
    rename_layer, reorder_layer, set_layer_blend_mode, set_layer_color_tag, set_layer_enabled,
    set_layer_exposure, set_layer_opacity, set_mask_component_combine, set_mask_density,
    set_mask_feather, set_mask_inverted, ungroup_layers,
};
use tracing::error;

use crate::canvas::ImageCanvas;
use crate::histogram::HistogramView;
use crate::preview::PreviewTexture;
use crate::tasks::{TaskManager, TaskResult};
use crate::theme::{self, ThemePreset};

/// A main view, chosen with the module switcher.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Module {
    Develop,
    Layers,
    Export,
}

/// Dockable panel tabs. Canvas is NOT a dock tab — it is a fixed central panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Tab {
    Tools,
    Layers,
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

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        match tab {
            Tab::Tools => {
                ui.add_space(8.0);
                ui.set_min_width(ui.available_width());
                match self.app.module {
                    Module::Develop => self.app.ui_develop_panel(ui),
                    Module::Layers => self.app.ui_develop_panel(ui),
                    Module::Export => self.app.ui_export_panel(ui),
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
    /// Active theme preset.
    theme_preset: ThemePreset,
    /// Whether the settings panel is open.
    settings_open: bool,
    /// Background task manager (ADR-006).
    tasks: TaskManager,
    /// Dockable panel layout state.
    dock_state: DockState<Tab>,
    /// Currently selected layer in the layer stack, if any.
    /// This is the "primary" selection used for properties and canvas overlays.
    selected_layer: Option<LayerId>,
    /// All selected layers for multi-select operations (group, delete, duplicate).
    selected_layers: Vec<LayerId>,
    /// Name being edited inline (layer rename).
    renaming_layer: Option<LayerId>,
    /// Buffer for inline rename text field.
    rename_buffer: String,
    /// Active canvas tool (brush painting mode).
    canvas_tool: CanvasTool,
    /// Brush size as a fraction of image width (0.01–0.5).
    brush_size: f32,
    /// Current brush stroke being painted (accumulates points during drag).
    current_stroke: Vec<[f32; 2]>,
    /// Whether to show the mask overlay on the canvas (hold `\`).
    show_mask_overlay: bool,
}

/// Active canvas interaction mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum CanvasTool {
    /// Default: pan and zoom only.
    #[default]
    None,
    /// Painting brush strokes on the canvas.
    BrushPaint,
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
            theme_preset: ThemePreset::default(),
            settings_open: false,
            tasks: TaskManager::new(),
            dock_state: create_default_dock_state(),
            selected_layer: None,
            selected_layers: Vec::new(),
            renaming_layer: None,
            rename_buffer: String::new(),
            canvas_tool: CanvasTool::None,
            brush_size: 0.05,
            current_stroke: Vec::new(),
            show_mask_overlay: false,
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
    ///
    /// Decoding stays synchronous — JPEG/PNG decode is fast. Export is the
    /// blocking operation that benefits from background threads (ADR-006).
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

    /// Poll background tasks and handle results. Call every frame.
    fn poll_tasks(&mut self) {
        for result in self.tasks.poll() {
            match result {
                TaskResult::Exported { path, result } => match result {
                    Ok(()) => self.show_status(format!("Exported: {}", path.display())),
                    Err(e) => {
                        self.status_message = format!("Export failed: {e}");
                        self.status_is_error = true;
                    }
                },
                TaskResult::Failed { context, error } => {
                    self.status_message = format!("{context}: {error}");
                    self.status_is_error = true;
                }
                TaskResult::Decoded { .. } => {
                    // Decode is synchronous; this variant is reserved for future use.
                }
            }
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
            Ok(written_path) => self.show_status(format!("Exported: {}", written_path.display())),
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
                if ui.button("⚙").on_hover_text("Settings").clicked() {
                    self.settings_open = !self.settings_open;
                }
                ui.selectable_value(&mut self.module, Module::Export, "Export");
                ui.selectable_value(&mut self.module, Module::Layers, "Layers");
                ui.selectable_value(&mut self.module, Module::Develop, "Develop");
                ui_planned_module(ui, "Library");
            });
        });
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
                            .selectable_label(self.theme_preset == *preset, preset.name())
                            .clicked()
                        {
                            self.theme_preset = *preset;
                            theme::apply_preset(ui.ctx(), *preset);
                        }
                    }
                });

                ui.separator();
                ui.strong("Export");
                ui.horizontal(|ui| {
                    ui.label("JPEG quality");
                    ui.add(egui::Slider::new(&mut self.export_quality, 1..=100));
                });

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
        let Some(catalog) = &self.catalog else {
            return;
        };

        let path = session.image_ref().path.clone();
        let current_id = session.image_ref().id;

        let variants = match catalog.list_variants(&path) {
            Ok(v) => v,
            Err(e) => {
                self.show_error("Failed to list variants", &e);
                return;
            }
        };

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
        self.save_edits();
        let Some(session) = &self.session else {
            return;
        };
        let Some(catalog) = &self.catalog else {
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
        self.save_edits();
        let Some(catalog) = &self.catalog else {
            return;
        };

        match catalog.get_image(id) {
            Ok((image_ref, graph)) => {
                // Re-open the image file and apply the variant's edit graph
                let path = image_ref.path.clone();
                match open_image(Some(catalog), &self.renderer, &path) {
                    Ok(mut session) => {
                        // Replace the session's graph and ref with the variant's
                        session.replace_graph(image_ref.clone(), graph);
                        self.canvas.reset_view();
                        self.histogram.reset();
                        self.preview.invalidate();
                        self.session = Some(session);
                        self.show_status(format!("Switched to variant #{}", image_ref.variant));
                    }
                    Err(e) => self.show_error("Failed to switch variant", &e),
                }
            }
            Err(e) => self.show_error("Failed to load variant", &e),
        }
    }

    /// Render the Develop panel.
    fn ui_develop_panel(&mut self, ui: &mut egui::Ui) {
        // Variant selector — shown when the image has virtual copies
        self.ui_variant_selector(ui);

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

        // Layer properties — shown when a layer is selected in the Layers panel.
        if let Some(layer_id) = self.selected_layer {
            ui.separator();
            self.ui_layer_properties(ui, layer_id);
        }
    }

    /// Render properties of the selected layer in the Tools panel.
    fn ui_layer_properties(&mut self, ui: &mut egui::Ui, layer_id: LayerId) {
        let Some(session) = &self.session else { return };

        // Find the layer (clone to avoid borrow issues).
        let layer = session
            .graph()
            .layers
            .iter()
            .find(|l| l.id == layer_id)
            .cloned();
        let Some(layer) = layer else {
            self.selected_layer = None;
            return;
        };

        ui.strong(format!("Layer: {}", layer.name));
        ui.add_space(4.0);

        // Opacity slider.
        let mut opacity = layer.opacity;
        ui.horizontal(|ui| {
            ui.label("Opacity");
            if ui
                .add(egui::Slider::new(&mut opacity, 0.0..=1.0).step_by(0.01))
                .changed()
            {
                self.set_selected_layer_opacity(layer_id, opacity);
            }
        });

        // Blend mode dropdown.
        let mut blend_mode = layer.blend_mode;
        ui.horizontal(|ui| {
            ui.label("Blend Mode");
            egui::ComboBox::from_id_salt("blend_mode")
                .selected_text(format!("{:?}", blend_mode))
                .show_ui(ui, |ui| {
                    for mode in [
                        BlendMode::Normal,
                        BlendMode::Multiply,
                        BlendMode::Screen,
                        BlendMode::Overlay,
                        BlendMode::SoftLight,
                        BlendMode::HardLight,
                        BlendMode::Color,
                        BlendMode::Luminosity,
                        BlendMode::Hue,
                        BlendMode::Saturation,
                        BlendMode::Difference,
                        BlendMode::LighterColor,
                        BlendMode::DarkerColor,
                    ] {
                        if ui
                            .selectable_label(blend_mode == mode, format!("{:?}", mode))
                            .clicked()
                        {
                            blend_mode = mode;
                            self.set_selected_layer_blend_mode(layer_id, mode);
                        }
                    }
                });
        });

        // Layer-type-specific controls.
        match &layer.layer_type {
            LayerType::Exposure { ev } => {
                let mut layer_ev = *ev;
                ui.horizontal(|ui| {
                    ui.label("Exposure");
                    if ui
                        .add(
                            egui::Slider::new(&mut layer_ev, BaseAdjustments::EXPOSURE_RANGE)
                                .step_by(0.05)
                                .custom_formatter(|v, _| format!("{v:+.2}")),
                        )
                        .changed()
                    {
                        self.set_selected_layer_exposure(layer_id, layer_ev);
                    }
                });
            }
            LayerType::Group { layers } => {
                ui.label(format!("Group with {} layer(s)", layers.len()));
                if ui.small_button("Ungroup").clicked() {
                    self.ungroup_selected_layer(layer_id);
                }
            }
        }

        // Mask section.
        ui.separator();
        ui.strong("Mask");
        self.ui_mask_section(ui, layer_id, &layer);
    }

    /// Render the mask editing section for a layer.
    fn ui_mask_section(&mut self, ui: &mut egui::Ui, layer_id: LayerId, layer: &Layer) {
        // Add mask dropdown.
        ui.horizontal(|ui| {
            egui::ComboBox::from_id_salt("add_mask")
                .selected_text("+ Add Mask")
                .show_ui(ui, |ui| {
                    if ui.selectable_label(false, "Linear Gradient").clicked() {
                        self.add_mask_to_layer(
                            layer_id,
                            MaskShape::LinearGradient {
                                start: [0.5, 0.0],
                                end: [0.5, 0.5],
                            },
                        );
                    }
                    if ui.selectable_label(false, "Radial Gradient").clicked() {
                        self.add_mask_to_layer(
                            layer_id,
                            MaskShape::RadialGradient {
                                center: [0.5, 0.5],
                                radius: [0.3, 0.3],
                                rotation_degrees: 0.0,
                            },
                        );
                    }
                    if ui.selectable_label(false, "Brush").clicked() {
                        self.add_mask_to_layer(layer_id, MaskShape::Brush { strokes: vec![] });
                    }
                    if ui.selectable_label(false, "Luminance Range").clicked() {
                        self.add_mask_to_layer(
                            layer_id,
                            MaskShape::LuminanceRange {
                                min: 0.0,
                                max: 1.0,
                                smoothness: 0.1,
                            },
                        );
                    }
                });
        });

        let Some(mask) = &layer.mask else {
            ui.label("No mask — layer applies everywhere");
            return;
        };

        ui.add_space(4.0);

        // Mask components list.
        for (idx, component) in mask.components.iter().enumerate() {
            ui.horizontal(|ui| {
                let shape_name = match &component.shape {
                    MaskShape::LinearGradient { .. } => "Linear Gradient",
                    MaskShape::RadialGradient { .. } => "Radial Gradient",
                    MaskShape::LuminanceRange { .. } => "Luminance Range",
                    MaskShape::ColorRange { .. } => "Color Range",
                    MaskShape::Brush { strokes } => &format!("Brush ({} strokes)", strokes.len()),
                    MaskShape::AiSubject { .. } => "AI Subject",
                    MaskShape::AiSky { .. } => "AI Sky",
                };
                ui.label(shape_name);

                // Combine mode.
                let mut combine = component.combine;
                egui::ComboBox::from_id_salt(format!("combine_{}", idx))
                    .selected_text(format!("{:?}", combine))
                    .show_ui(ui, |ui| {
                        for mode in [
                            MaskCombine::Add,
                            MaskCombine::Subtract,
                            MaskCombine::Intersect,
                        ] {
                            if ui
                                .selectable_label(combine == mode, format!("{:?}", mode))
                                .clicked()
                            {
                                combine = mode;
                                self.set_mask_combine(layer_id, idx, mode);
                            }
                        }
                    });

                if ui.small_button("✕").clicked() {
                    self.remove_mask_component(layer_id, idx);
                }
            });
        }

        ui.add_space(4.0);

        // Brush tool controls — shown when a brush mask component exists.
        let has_brush = mask
            .components
            .iter()
            .any(|c| matches!(c.shape, MaskShape::Brush { .. }));
        if has_brush {
            self.ui_brush_tool_controls(ui, layer_id);
        }

        // Mask-level controls.
        let mut feather = mask.feather;
        ui.horizontal(|ui| {
            ui.label("Feather");
            if ui
                .add(egui::Slider::new(&mut feather, 0.0..=1.0).step_by(0.01))
                .changed()
            {
                self.set_mask_feather(layer_id, feather);
            }
        });

        let mut density = mask.density;
        ui.horizontal(|ui| {
            ui.label("Density");
            if ui
                .add(egui::Slider::new(&mut density, 0.0..=1.0).step_by(0.01))
                .changed()
            {
                self.set_mask_density(layer_id, density);
            }
        });

        let mut inverted = mask.inverted;
        if ui.checkbox(&mut inverted, "Invert").changed() {
            self.set_mask_inverted(layer_id, inverted);
        }
    }

    /// Render brush tool activation and size controls.
    fn ui_brush_tool_controls(&mut self, ui: &mut egui::Ui, layer_id: LayerId) {
        ui.separator();
        ui.horizontal(|ui| {
            let painting = self.canvas_tool == CanvasTool::BrushPaint;
            if ui
                .selectable_label(
                    painting,
                    if painting {
                        "⏹ Stop Painting"
                    } else {
                        "🖌 Paint"
                    },
                )
                .clicked()
            {
                self.canvas_tool = if painting {
                    CanvasTool::None
                } else {
                    CanvasTool::BrushPaint
                };
            }
            if painting {
                ui.label("Size");
                let mut size = self.brush_size;
                if ui
                    .add(egui::Slider::new(&mut size, 0.01..=0.5).step_by(0.01))
                    .changed()
                {
                    self.brush_size = size;
                }
                if ui.small_button("Clear").clicked() {
                    let Some(session) = &mut self.session else {
                        return;
                    };
                    if let Err(e) = clear_brush_strokes(session, layer_id) {
                        self.show_error("Failed to clear strokes", &e);
                    } else {
                        self.mark_edits_dirty();
                    }
                }
            }
        });
        if self.canvas_tool == CanvasTool::BrushPaint {
            ui.label(
                egui::RichText::new(
                    "Click-drag on the image to paint. Hold Alt to erase. [ / ] adjust size.",
                )
                .weak()
                .small(),
            );
        }
    }

    // ─── Layer property helpers ────────────────────────────────────────

    fn set_selected_layer_opacity(&mut self, id: LayerId, opacity: f32) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_layer_opacity(session, id, opacity) {
            self.show_error("Failed to set opacity", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn set_selected_layer_blend_mode(&mut self, id: LayerId, mode: BlendMode) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_layer_blend_mode(session, id, mode) {
            self.show_error("Failed to set blend mode", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn set_selected_layer_exposure(&mut self, id: LayerId, ev: f32) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_layer_exposure(session, id, ev) {
            self.show_error("Failed to set exposure", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn ungroup_selected_layer(&mut self, id: LayerId) {
        let Some(session) = &mut self.session else {
            return;
        };
        match ungroup_layers(session, id) {
            Ok(child_ids) => {
                self.selected_layer = child_ids.first().copied();
                self.selected_layers = child_ids;
                self.mark_edits_dirty();
                self.show_status("Group dissolved");
            }
            Err(e) => self.show_error("Failed to ungroup", &e),
        }
    }

    fn add_mask_to_layer(&mut self, layer_id: LayerId, shape: MaskShape) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = add_mask_component(session, layer_id, MaskCombine::Add, shape) {
            self.show_error("Failed to add mask", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn remove_mask_component(&mut self, layer_id: LayerId, index: usize) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = remove_mask_component(session, layer_id, index) {
            self.show_error("Failed to remove mask", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn set_mask_combine(&mut self, layer_id: LayerId, index: usize, combine: MaskCombine) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_mask_component_combine(session, layer_id, index, combine) {
            self.show_error("Failed to set combine mode", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn set_mask_feather(&mut self, layer_id: LayerId, feather: f32) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_mask_feather(session, layer_id, feather) {
            self.show_error("Failed to set feather", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn set_mask_density(&mut self, layer_id: LayerId, density: f32) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_mask_density(session, layer_id, density) {
            self.show_error("Failed to set density", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn set_mask_inverted(&mut self, layer_id: LayerId, inverted: bool) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_mask_inverted(session, layer_id, inverted) {
            self.show_error("Failed to invert mask", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    /// Render the Layers panel — the layer stack for the current image.
    fn ui_layers_panel(&mut self, ui: &mut egui::Ui) {
        ui.add_space(4.0);

        // Toolbar: Add Layer, Group, Duplicate, Delete
        ui.horizontal(|ui| {
            ui.add_enabled_ui(self.session.is_some(), |ui| {
                // Add Layer dropdown
                egui::ComboBox::from_id_salt("add_layer")
                    .selected_text("+ Layer")
                    .show_ui(ui, |ui| {
                        if ui.selectable_label(false, "Exposure").clicked() {
                            self.add_exposure_layer();
                        }
                    });

                if ui
                    .small_button("Group")
                    .on_hover_text("Group selected layers (Ctrl+G)")
                    .clicked()
                {
                    self.group_selected_layers();
                }

                if ui
                    .small_button("Dup")
                    .on_hover_text("Duplicate selected layer (Ctrl+J)")
                    .clicked()
                {
                    self.duplicate_selected_layer();
                }

                if ui
                    .small_button("Del")
                    .on_hover_text("Delete selected layer (Delete)")
                    .clicked()
                {
                    self.delete_selected_layer();
                }
            });
        });
        ui.separator();

        let Some(session) = &self.session else {
            ui.label("No image open");
            return;
        };

        // Clone layer data to avoid borrow conflicts during rendering.
        let layers = session.graph().layers.clone();
        let base_exposure = session.graph().base.exposure;
        let selected = self.selected_layer;

        egui::ScrollArea::vertical().show(ui, |ui| {
            // Render layers top-to-bottom (reverse of storage order).
            for (index, layer) in layers.iter().enumerate().rev() {
                self.ui_layer_row(ui, layer, index, selected);
            }

            ui.separator();

            // Background row (not deletable, not selectable as a layer).
            ui.horizontal(|ui| {
                ui.add_space(20.0); // indent to align with layer rows
                ui.label("🔒");
                ui.strong("Background");
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.label(format!("{:+.2} EV", base_exposure));
                });
            });
        });
    }

    /// Render a single layer row in the layer stack.
    fn ui_layer_row(
        &mut self,
        ui: &mut egui::Ui,
        layer: &Layer,
        index: usize,
        selected: Option<LayerId>,
    ) {
        let is_selected = selected == Some(layer.id) || self.selected_layers.contains(&layer.id);
        let is_renaming = self.renaming_layer == Some(layer.id);
        let is_group = matches!(layer.layer_type, LayerType::Group { .. });

        ui.horizontal(|ui| {
            // Drag handle for reordering.
            let (drag_rect, drag_response) =
                ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::drag());
            ui.painter().text(
                drag_rect.center(),
                egui::Align2::CENTER_CENTER,
                "⠿",
                egui::FontId::proportional(12.0),
                ui.visuals().weak_text_color(),
            );
            drag_response.dnd_set_drag_payload(layer.id);

            // Drop target: check if another layer is being dropped here.
            if let Some(dragged_id) = drag_response.dnd_release_payload::<LayerId>() {
                let dragged = *dragged_id;
                if dragged != layer.id {
                    self.reorder_layer_to(dragged, index);
                }
            }
            // Highlight when a drag hovers over this row.
            if drag_response.dnd_hover_payload::<LayerId>().is_some() {
                ui.painter().rect_stroke(
                    drag_rect,
                    0.0,
                    egui::Stroke::new(1.0, ui.visuals().selection.bg_fill),
                    egui::StrokeKind::Inside,
                );
            }

            // Selection highlight background.
            if is_selected {
                ui.visuals_mut().selection.bg_fill = ui.visuals().selection.bg_fill;
            }

            // Visibility toggle.
            let mut enabled = layer.enabled;
            if ui
                .selectable_label(enabled, if enabled { "👁" } else { "  " })
                .clicked()
            {
                enabled = !enabled;
                self.toggle_layer_enabled(layer.id, enabled);
            }

            // Color tag dot.
            let tag_color = match layer.color_tag {
                Some(ColorTag::Gray) => egui::Color32::GRAY,
                Some(ColorTag::Red) => egui::Color32::RED,
                Some(ColorTag::Orange) => egui::Color32::from_rgb(255, 165, 0),
                Some(ColorTag::Green) => egui::Color32::GREEN,
                Some(ColorTag::Blue) => egui::Color32::BLUE,
                Some(ColorTag::Purple) => egui::Color32::from_rgb(128, 0, 128),
                None => egui::Color32::TRANSPARENT,
            };
            let (rect, response) =
                ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::click());
            if response.clicked() {
                self.cycle_color_tag(layer.id, layer.color_tag);
            }
            ui.painter().circle_filled(
                rect.center(),
                5.0,
                if tag_color == egui::Color32::TRANSPARENT {
                    ui.visuals().widgets.noninteractive.bg_stroke.color
                } else {
                    tag_color
                },
            );
            ui.painter().circle_stroke(
                rect.center(),
                5.0,
                egui::Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color),
            );

            // Layer name (or rename field).
            if is_renaming {
                let response = ui.text_edit_singleline(&mut self.rename_buffer);
                if response.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    self.finish_rename(layer.id);
                }
                if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    self.renaming_layer = None;
                }
            } else {
                let label = if is_group {
                    format!("📁 {}", layer.name)
                } else {
                    layer.name.clone()
                };
                let response = ui.selectable_label(is_selected, &label);
                if response.clicked() {
                    let ctrl = ui.input(|i| i.modifiers.ctrl || i.modifiers.command);
                    let shift = ui.input(|i| i.modifiers.shift);
                    self.handle_layer_click(layer.id, ctrl, shift);
                }
                if response.double_clicked() {
                    self.renaming_layer = Some(layer.id);
                    self.rename_buffer = layer.name.clone();
                }
            }

            // Layer type indicator on the right.
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let type_label = match &layer.layer_type {
                    LayerType::Exposure { ev } => format!("{:+.2}", ev),
                    LayerType::Group { layers } => format!("({})", layers.len()),
                };
                ui.label(type_label);

                // Opacity indicator if not 100%.
                if layer.opacity < 1.0 {
                    ui.label(format!("{:.0}%", layer.opacity * 100.0));
                }

                // Reorder buttons.
                if ui.small_button("▲").on_hover_text("Move up").clicked() {
                    self.move_layer(layer.id, index + 1);
                }
                if ui.small_button("▼").on_hover_text("Move down").clicked() && index > 0 {
                    self.move_layer(layer.id, index - 1);
                }
            });
        });

        // Render group children indented.
        if is_group && let LayerType::Group { layers } = &layer.layer_type {
            for child in layers.iter().rev() {
                ui.horizontal(|ui| {
                    ui.add_space(24.0);
                    self.ui_layer_row(ui, child, index, selected);
                });
            }
        }
    }

    // ─── Layer operation helpers ───────────────────────────────────────

    /// Handle a click on a layer row, supporting Ctrl+click (toggle) and
    /// Shift+click (range select).
    fn handle_layer_click(&mut self, id: LayerId, ctrl: bool, shift: bool) {
        if ctrl {
            // Toggle selection.
            if self.selected_layers.contains(&id) {
                self.selected_layers.retain(|&x| x != id);
            } else {
                self.selected_layers.push(id);
            }
            self.selected_layer = Some(id);
        } else if shift {
            // Range select from primary to clicked.
            let Some(session) = &self.session else { return };
            let layers = &session.graph().layers;
            let primary_idx = self
                .selected_layer
                .and_then(|pid| layers.iter().position(|l| l.id == pid));
            let clicked_idx = layers.iter().position(|l| l.id == id);
            if let (Some(a), Some(b)) = (primary_idx, clicked_idx) {
                let (start, end) = if a <= b { (a, b) } else { (b, a) };
                self.selected_layers = layers[start..=end].iter().map(|l| l.id).collect();
            }
            self.selected_layer = Some(id);
        } else {
            // Single select.
            self.selected_layer = Some(id);
            self.selected_layers = vec![id];
        }
    }

    fn add_exposure_layer(&mut self) {
        let Some(session) = &mut self.session else {
            return;
        };
        let layer = Layer::exposure(0.0);
        let id = add_layer(session, layer);
        self.selected_layer = Some(id);
        self.selected_layers = vec![id];
        self.mark_edits_dirty();
        self.show_status("Added exposure layer");
    }

    fn delete_selected_layer(&mut self) {
        if self.selected_layers.is_empty() {
            return;
        }
        let Some(session) = &mut self.session else {
            return;
        };
        let ids = self.selected_layers.clone();
        let mut deleted = 0;
        for id in &ids {
            if remove_layer(session, *id).is_ok() {
                deleted += 1;
            }
        }
        self.selected_layer = None;
        self.selected_layers.clear();
        self.mark_edits_dirty();
        self.show_status(format!(
            "Deleted {} layer{}",
            deleted,
            if deleted == 1 { "" } else { "s" }
        ));
    }

    fn duplicate_selected_layer(&mut self) {
        if self.selected_layers.is_empty() {
            return;
        }
        let Some(session) = &mut self.session else {
            return;
        };
        let ids = self.selected_layers.clone();
        let mut new_ids = Vec::new();
        for id in &ids {
            match duplicate_layer(session, *id) {
                Ok(new_id) => new_ids.push(new_id),
                Err(e) => {
                    self.show_error("Failed to duplicate layer", &e);
                    return;
                }
            }
        }
        self.selected_layer = new_ids.last().copied();
        self.selected_layers = new_ids;
        self.mark_edits_dirty();
        self.show_status("Layer(s) duplicated");
    }

    fn group_selected_layers(&mut self) {
        if self.selected_layers.is_empty() {
            return;
        }
        let Some(session) = &mut self.session else {
            return;
        };
        let ids = self.selected_layers.clone();
        match group_layers(session, &ids, "Group") {
            Ok(group_id) => {
                self.selected_layer = Some(group_id);
                self.selected_layers = vec![group_id];
                self.mark_edits_dirty();
                self.show_status(format!(
                    "Grouped {} layer{}",
                    ids.len(),
                    if ids.len() == 1 { "" } else { "s" }
                ));
            }
            Err(e) => self.show_error("Failed to group layers", &e),
        }
    }

    fn toggle_layer_enabled(&mut self, id: LayerId, enabled: bool) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_layer_enabled(session, id, enabled) {
            self.show_error("Failed to toggle layer", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn cycle_color_tag(&mut self, id: LayerId, current: Option<ColorTag>) {
        let next = match current {
            None => Some(ColorTag::Red),
            Some(ColorTag::Red) => Some(ColorTag::Orange),
            Some(ColorTag::Orange) => Some(ColorTag::Green),
            Some(ColorTag::Green) => Some(ColorTag::Blue),
            Some(ColorTag::Blue) => Some(ColorTag::Purple),
            Some(ColorTag::Purple) => Some(ColorTag::Gray),
            Some(ColorTag::Gray) => None,
        };
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = set_layer_color_tag(session, id, next) {
            self.show_error("Failed to set color tag", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn finish_rename(&mut self, id: LayerId) {
        let name = self.rename_buffer.clone();
        self.renaming_layer = None;
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = rename_layer(session, id, &name) {
            self.show_error("Failed to rename layer", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    fn move_layer(&mut self, id: LayerId, new_index: usize) {
        let Some(session) = &mut self.session else {
            return;
        };
        if let Err(e) = reorder_layer(session, id, new_index) {
            self.show_error("Failed to reorder layer", &e);
        } else {
            self.mark_edits_dirty();
        }
    }

    /// Reorder a dragged layer to the target index (used by drag-and-drop).
    fn reorder_layer_to(&mut self, dragged_id: LayerId, target_index: usize) {
        self.move_layer(dragged_id, target_index);
    }

    fn mark_edits_dirty(&mut self) {
        self.unsaved_edits = true;
        self.preview.invalidate();
        self.histogram.invalidate();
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

    /// Handle global keyboard shortcuts.
    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        // Mask overlay: hold `\` to show, release to hide.
        self.show_mask_overlay = ctx.input(|i| i.key_down(egui::Key::Backslash));

        // Don't trigger shortcuts while typing in a text field.
        if ctx.memory(|m| m.focused().is_some()) {
            return;
        }

        ctx.input(|i| {
            let ctrl = i.modifiers.ctrl || i.modifiers.command;
            let shift = i.modifiers.shift;

            if ctrl && shift && i.key_pressed(egui::Key::N) {
                self.add_exposure_layer();
            } else if ctrl && shift && i.key_pressed(egui::Key::G) {
                if let Some(id) = self.selected_layer {
                    self.ungroup_selected_layer(id);
                }
            } else if ctrl && i.key_pressed(egui::Key::G) {
                self.group_selected_layers();
            } else if ctrl && i.key_pressed(egui::Key::J) {
                self.duplicate_selected_layer();
            } else if i.key_pressed(egui::Key::Delete) {
                self.delete_selected_layer();
            } else if i.key_pressed(egui::Key::OpenBracket) {
                self.brush_size = (self.brush_size - 0.01).max(0.01);
            } else if i.key_pressed(egui::Key::CloseBracket) {
                self.brush_size = (self.brush_size + 0.01).min(0.5);
            }
        });
    }

    /// Render the canvas with the visible part of the image.
    /// Also handles gradient mask handles and brush painting overlays.
    fn ui_canvas(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else {
            ImageCanvas::ui_empty(ui);
            return;
        };

        let area = ui.available_rect_before_wrap();
        let image_size = session.size();

        // Clone data needed for overlay decisions (avoids borrow conflicts).
        let selected_layer_data = self.selected_layer.and_then(|id| {
            session
                .graph()
                .layers
                .iter()
                .find(|l| l.id == id)
                .map(|l| (l.id, l.mask.clone()))
        });

        // Find the first gradient mask component on the selected layer.
        let gradient_mask = selected_layer_data.as_ref().and_then(|(_, mask)| {
            mask.as_ref().and_then(|m| {
                m.components
                    .iter()
                    .enumerate()
                    .find(|(_, c)| {
                        matches!(
                            c.shape,
                            MaskShape::LinearGradient { .. } | MaskShape::RadialGradient { .. }
                        )
                    })
                    .map(|(idx, c)| (idx, c.shape.clone()))
            })
        });

        let brush_active = self.canvas_tool == CanvasTool::BrushPaint;
        let overlay_active = gradient_mask.is_some() || brush_active;

        // Handle overlay pointer input before rendering.
        if overlay_active {
            self.handle_overlay_input(ui, area, image_size, &gradient_mask);
        }

        // Render the canvas. When an overlay tool is active, suppress pan/zoom
        // so pointer events go to the overlay instead.
        let ctx = ui.ctx().clone();
        let mut result = Ok(());
        let Some(session_ref) = self.session.as_ref() else {
            return;
        };
        let render_fn = |view| {
            result = self.preview.update(&ctx, &self.renderer, session_ref, view);
            self.preview.texture()
        };

        if overlay_active {
            self.canvas.ui_no_input(ui, image_size, render_fn);
        } else {
            self.canvas.ui(ui, image_size, render_fn);
        }

        if let Err(e) = result {
            self.show_error("Failed to update preview", &e);
        }

        // Draw overlays on top of the rendered image.
        if let Some((idx, shape)) = &gradient_mask {
            self.draw_gradient_handles(ui, area, image_size, *idx, shape);
        }
        if brush_active {
            self.draw_brush_cursor(ui, area, image_size);
        }
        if self.show_mask_overlay {
            self.draw_mask_overlay(ui, area, image_size, &selected_layer_data);
        }
    }

    /// Draw a visual overlay showing where the selected layer's mask is active.
    /// Uses simplified shape rendering (not per-pixel mask computation).
    fn draw_mask_overlay(
        &self,
        ui: &mut egui::Ui,
        area: egui::Rect,
        image_size: [u32; 2],
        selected_layer_data: &Option<(LayerId, Option<lumenark_core::Mask>)>,
    ) {
        let Some((_, Some(mask))) = selected_layer_data else {
            return;
        };

        let painter = ui.painter_at(area);
        let overlay_color = egui::Color32::from_rgba_unmultiplied(255, 50, 50, 80);
        let outline_color = egui::Color32::from_rgba_unmultiplied(255, 100, 100, 200);

        for component in &mask.components {
            match &component.shape {
                MaskShape::LinearGradient { start, end } => {
                    let start_screen = self.canvas.image_to_screen(area, image_size, *start);
                    let end_screen = self.canvas.image_to_screen(area, image_size, *end);

                    // Draw a thick semi-transparent line showing the gradient axis.
                    painter.line_segment(
                        [start_screen, end_screen],
                        egui::Stroke::new(40.0, overlay_color),
                    );
                    painter.line_segment(
                        [start_screen, end_screen],
                        egui::Stroke::new(2.0, outline_color),
                    );

                    // Draw perpendicular lines at start and end.
                    let dir = (end_screen - start_screen).normalized();
                    let perp = egui::vec2(-dir.y, dir.x) * 30.0;
                    painter.line_segment(
                        [start_screen - perp, start_screen + perp],
                        egui::Stroke::new(2.0, outline_color),
                    );
                    painter.line_segment(
                        [end_screen - perp, end_screen + perp],
                        egui::Stroke::new(2.0, outline_color),
                    );
                }
                MaskShape::RadialGradient {
                    center,
                    radius,
                    rotation_degrees,
                } => {
                    let center_screen = self.canvas.image_to_screen(area, image_size, *center);
                    let image_rect = self.canvas.image_rect_pub(area, image_size);
                    let rx = radius[0] * image_rect.width();
                    let ry = radius[1] * image_rect.height();

                    // Draw ellipse outline.
                    let points: Vec<egui::Pos2> = (0..64)
                        .map(|i| {
                            let angle = (i as f32 / 64.0) * std::f32::consts::TAU
                                + rotation_degrees.to_radians();
                            center_screen + egui::vec2(angle.cos() * rx, angle.sin() * ry)
                        })
                        .collect();
                    painter.add(egui::Shape::convex_polygon(
                        points,
                        overlay_color,
                        egui::Stroke::new(2.0, outline_color),
                    ));
                }
                MaskShape::Brush { strokes } => {
                    for stroke in strokes {
                        if stroke.points.len() < 2 {
                            continue;
                        }
                        let screen_points: Vec<egui::Pos2> = stroke
                            .points
                            .iter()
                            .map(|uv| self.canvas.image_to_screen(area, image_size, *uv))
                            .collect();
                        let image_rect = self.canvas.image_rect_pub(area, image_size);
                        let width = stroke.radius * image_rect.width() * 2.0;
                        let color = if stroke.erase {
                            egui::Color32::from_rgba_unmultiplied(50, 50, 255, 80)
                        } else {
                            overlay_color
                        };
                        painter.add(egui::Shape::line(
                            screen_points,
                            egui::Stroke::new(width, color),
                        ));
                    }
                }
                MaskShape::LuminanceRange { .. } | MaskShape::ColorRange { .. } => {
                    // These are pixel-dependent; show a badge instead.
                    let image_rect = self.canvas.image_rect_pub(area, image_size);
                    painter.text(
                        image_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "◐ Range Mask Active",
                        egui::FontId::proportional(16.0),
                        outline_color,
                    );
                }
                MaskShape::AiSubject { .. } | MaskShape::AiSky { .. } => {
                    let image_rect = self.canvas.image_rect_pub(area, image_size);
                    painter.text(
                        image_rect.center(),
                        egui::Align2::CENTER_CENTER,
                        "✦ AI Mask Active",
                        egui::FontId::proportional(16.0),
                        outline_color,
                    );
                }
            }
        }
    }

    /// Handle pointer input for canvas overlays (gradient handles, brush).
    fn handle_overlay_input(
        &mut self,
        ui: &mut egui::Ui,
        area: egui::Rect,
        image_size: [u32; 2],
        gradient_mask: &Option<(usize, MaskShape)>,
    ) {
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let Some(pointer) = pointer else { return };

        // Gradient handle dragging.
        if let Some((idx, shape)) = gradient_mask {
            self.handle_gradient_drag(ui, area, image_size, *idx, shape, pointer);
        }

        // Brush painting.
        if self.canvas_tool == CanvasTool::BrushPaint {
            self.handle_brush_input(ui, area, image_size, pointer);
        }
    }

    /// Handle dragging of gradient mask handles.
    fn handle_gradient_drag(
        &mut self,
        ui: &mut egui::Ui,
        area: egui::Rect,
        image_size: [u32; 2],
        component_idx: usize,
        shape: &MaskShape,
        pointer: egui::Pos2,
    ) {
        const HANDLE_RADIUS: f32 = 10.0;

        let Some(layer_id) = self.selected_layer else {
            return;
        };

        match shape {
            MaskShape::LinearGradient { start, end } => {
                let start_screen = self.canvas.image_to_screen(area, image_size, *start);
                let end_screen = self.canvas.image_to_screen(area, image_size, *end);

                let near_start = pointer.distance(start_screen) < HANDLE_RADIUS;
                let near_end = pointer.distance(end_screen) < HANDLE_RADIUS;

                if ui.input(|i| i.pointer.primary_down())
                    && (near_start || near_end)
                    && let Some(uv) = self.canvas.screen_to_image(area, image_size, pointer)
                {
                    let Some(session) = &mut self.session else {
                        return;
                    };
                    let Some(layer) = session
                        .graph_mut()
                        .layers
                        .iter_mut()
                        .find(|l| l.id == layer_id)
                    else {
                        return;
                    };
                    let Some(mask) = &mut layer.mask else { return };
                    let Some(comp) = mask.components.get_mut(component_idx) else {
                        return;
                    };
                    if let MaskShape::LinearGradient { start, end } = &mut comp.shape {
                        if near_start {
                            *start = uv;
                        } else {
                            *end = uv;
                        }
                        self.mark_edits_dirty();
                    }
                }
            }
            MaskShape::RadialGradient {
                center,
                radius,
                rotation_degrees: _,
            } => {
                let center_screen = self.canvas.image_to_screen(area, image_size, *center);
                // Radius handle is at center + radius on the X axis (before rotation).
                let radius_uv = [center[0] + radius[0], center[1]];
                let radius_screen = self.canvas.image_to_screen(area, image_size, radius_uv);

                let near_center = pointer.distance(center_screen) < HANDLE_RADIUS;
                let near_radius = pointer.distance(radius_screen) < HANDLE_RADIUS;

                if ui.input(|i| i.pointer.primary_down())
                    && (near_center || near_radius)
                    && let Some(uv) = self.canvas.screen_to_image(area, image_size, pointer)
                {
                    let Some(session) = &mut self.session else {
                        return;
                    };
                    let Some(layer) = session
                        .graph_mut()
                        .layers
                        .iter_mut()
                        .find(|l| l.id == layer_id)
                    else {
                        return;
                    };
                    let Some(mask) = &mut layer.mask else { return };
                    let Some(comp) = mask.components.get_mut(component_idx) else {
                        return;
                    };
                    if let MaskShape::RadialGradient {
                        center,
                        radius,
                        rotation_degrees: _,
                    } = &mut comp.shape
                    {
                        if near_center {
                            *center = uv;
                        } else {
                            let dx = (uv[0] - center[0]).abs();
                            let dy = (uv[1] - center[1]).abs();
                            radius[0] = dx.max(0.01);
                            radius[1] = dy.max(0.01);
                        }
                        self.mark_edits_dirty();
                    }
                }
            }
            _ => {}
        }
    }

    /// Handle brush painting input on the canvas.
    fn handle_brush_input(
        &mut self,
        ui: &mut egui::Ui,
        area: egui::Rect,
        image_size: [u32; 2],
        pointer: egui::Pos2,
    ) {
        let Some(layer_id) = self.selected_layer else {
            return;
        };

        let primary_down = ui.input(|i| i.pointer.primary_down());
        let primary_released = ui.input(|i| i.pointer.primary_released());
        let alt_down = ui.input(|i| i.modifiers.alt);

        if primary_down && let Some(uv) = self.canvas.screen_to_image(area, image_size, pointer) {
            self.current_stroke.push(uv);
        }

        if primary_released && !self.current_stroke.is_empty() {
            let stroke = BrushStroke {
                points: std::mem::take(&mut self.current_stroke),
                radius: self.brush_size,
                hardness: 0.5,
                strength: 1.0,
                erase: alt_down,
            };
            let Some(session) = &mut self.session else {
                return;
            };
            if let Err(e) = add_brush_stroke(session, layer_id, stroke) {
                self.show_error("Failed to add brush stroke", &e);
            } else {
                self.mark_edits_dirty();
            }
        }
    }

    /// Draw gradient mask handles on the canvas.
    fn draw_gradient_handles(
        &self,
        ui: &mut egui::Ui,
        area: egui::Rect,
        image_size: [u32; 2],
        _component_idx: usize,
        shape: &MaskShape,
    ) {
        let painter = ui.painter_at(area);
        let handle_radius = 6.0_f32;
        let green = egui::Color32::from_rgb(0, 200, 0);
        let red = egui::Color32::from_rgb(220, 50, 50);
        let white = egui::Color32::WHITE;

        match shape {
            MaskShape::LinearGradient { start, end } => {
                let start_screen = self.canvas.image_to_screen(area, image_size, *start);
                let end_screen = self.canvas.image_to_screen(area, image_size, *end);

                // Dashed line between handles.
                painter.line_segment([start_screen, end_screen], egui::Stroke::new(1.5, white));

                // Start handle (green).
                painter.circle_filled(start_screen, handle_radius, green);
                painter.circle_stroke(start_screen, handle_radius, egui::Stroke::new(2.0, white));

                // End handle (red).
                painter.circle_filled(end_screen, handle_radius, red);
                painter.circle_stroke(end_screen, handle_radius, egui::Stroke::new(2.0, white));
            }
            MaskShape::RadialGradient {
                center,
                radius,
                rotation_degrees: _,
            } => {
                let center_screen = self.canvas.image_to_screen(area, image_size, *center);
                let radius_uv = [center[0] + radius[0], center[1]];
                let radius_screen = self.canvas.image_to_screen(area, image_size, radius_uv);

                // Line from center to radius handle.
                painter.line_segment(
                    [center_screen, radius_screen],
                    egui::Stroke::new(1.5, white),
                );

                // Center handle (green).
                painter.circle_filled(center_screen, handle_radius, green);
                painter.circle_stroke(center_screen, handle_radius, egui::Stroke::new(2.0, white));

                // Radius handle (red).
                painter.circle_filled(radius_screen, handle_radius, red);
                painter.circle_stroke(radius_screen, handle_radius, egui::Stroke::new(2.0, white));
            }
            _ => {}
        }
    }

    /// Draw the brush cursor circle at the pointer position.
    fn draw_brush_cursor(&self, ui: &mut egui::Ui, area: egui::Rect, image_size: [u32; 2]) {
        let Some(pointer) = ui.input(|i| i.pointer.interact_pos()) else {
            return;
        };
        if !area.contains(pointer) {
            return;
        }

        let image_rect = self.canvas.image_rect_pub(area, image_size);
        // Brush size is a fraction of image width; convert to screen points.
        let brush_screen_radius = self.brush_size * image_rect.width();

        let painter = ui.painter_at(area);
        painter.circle_stroke(
            pointer,
            brush_screen_radius,
            egui::Stroke::new(1.5, egui::Color32::WHITE),
        );
        painter.circle_stroke(
            pointer,
            brush_screen_radius + 1.0,
            egui::Stroke::new(1.0, egui::Color32::BLACK),
        );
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

/// Show a module that is designed but not built yet.
fn ui_planned_module(ui: &mut egui::Ui, name: &str) {
    ui.add_enabled(false, egui::Button::selectable(false, name))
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

/// Create the default dock layout: Tools and Layers as tabs in the side dock.
/// Canvas is NOT part of the dock — it is a fixed central panel.
fn create_default_dock_state() -> DockState<Tab> {
    DockState::new(vec![Tab::Tools, Tab::Layers])
}

/// Location of an app's default catalog in the user's data directory.
fn catalog_path(app: &str, extension: &str) -> PathBuf {
    directories::ProjectDirs::from("dev", app, app)
        .map(|dirs| dirs.data_dir().join(format!("default.{extension}")))
        .unwrap_or_else(|| PathBuf::from(format!("{app}.{extension}")))
}

impl eframe::App for LumenarkApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = &ui.ctx().clone();

        // Poll background tasks (ADR-006)
        self.poll_tasks();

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

        // Right side dock: Tools and Layers panels (resizable, dockable within).
        egui::Panel::right("side_dock")
            .default_size(300.0)
            .size_range(200.0..=500.0)
            .resizable(true)
            .show(ui, |ui| {
                let mut dock_state =
                    std::mem::replace(&mut self.dock_state, DockState::new(vec![Tab::Tools]));
                {
                    let mut viewer = AppTabViewer { app: self };
                    DockArea::new(&mut dock_state).show_inside(ui, &mut viewer);
                }
                self.dock_state = dock_state;
            });

        // Central panel: the image canvas. Fixed — never moves or closes.
        // Must be added LAST, after all other panels.
        egui::CentralPanel::default().show(ui, |ui| {
            self.ui_canvas(ui);
        });

        // Settings overlay window
        self.ui_settings(ctx);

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

    fn on_exit(&mut self) {
        self.save_edits();
    }
}

impl Drop for LumenarkApp {
    /// Save edits even if the app ends because of a panic.
    fn drop(&mut self) {
        self.save_edits();
    }
}
