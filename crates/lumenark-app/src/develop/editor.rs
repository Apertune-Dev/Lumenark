//! The Develop module on the screen: the photo with the tools on it, and the panels beside it.

use eframe::egui;
use egui_dock::{DockArea, TabViewer};
use lumenark_core::{Adjustments, ImageRef, LayerId, LayerType};
use lumenark_services::{History, ServiceError, Shown};

use crate::app::{LumenarkApp, Module};
use crate::develop::canvas::ImageCanvas;
use crate::develop::filmstrip;
use crate::develop::focus_mode::show_panel;
use crate::develop::mask_tools::{CanvasTool, picked_position};
use crate::develop::tabs::DevelopTab;
use crate::pen::is_finger;
use crate::screens::map::ScreenMap;
use crate::settings::{Tab, default_dock};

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

impl LumenarkApp {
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
        if self.shows_camera_jpeg() {
            let area = ui.available_rect_before_wrap();
            self.ui_camera_jpeg(ui, area);
            self.ui_canvas_note(ui, area);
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
        if self.mask_tools.tool == CanvasTool::ColorChart {
            self.ui_chart_on_canvas(ui, area, map);
        } else if self.mask_tools.tool == CanvasTool::Repair {
            self.ui_repair(ui, area, map);
        } else if self.mask_tools.tool.draws_area() {
            self.ui_draw_area(ui, area, map);
        } else if self.mask_tools.tool == CanvasTool::PickRangeColor {
            if let Some(position) = picked_position(ui, area, map) {
                self.pick_range_color(position, ui.input(|i| i.modifiers.shift));
                ui.ctx().request_repaint();
            }
        } else if self.mask_tools.tool == CanvasTool::PickHue {
            if let Some(position) = picked_position(ui, area, map) {
                self.pick_hue(position);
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
    pub(crate) fn ui_editor(&mut self, ui: &mut egui::Ui) {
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
}

/// What the user sees for a virtual copy.
fn copy_name(variant: u32) -> String {
    match variant {
        0 => "Original".to_string(),
        number => format!("Copy {number}"),
    }
}
