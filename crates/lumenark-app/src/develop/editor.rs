//! The Develop module on the screen: the photo with the tools on it, and the panels beside it.

use eframe::egui::{self, Color32};
use egui_dock::{DockArea, DockState, TabViewer};
use lumenark_core::{Adjustments, ImageRef, LayerId, LayerType};
use lumenark_services::{ServiceError, Shown, missing_add_ons, read_edits};

use crate::app::{LumenarkApp, Module};
use crate::controls::paint_arrow;
use crate::develop::canvas::ImageCanvas;
use crate::develop::color_tools::mixer_color_key;
use crate::develop::enlarge_tool::paint_enlarging;
use crate::develop::filmstrip;
use crate::develop::focus_mode::show_panel;
use crate::develop::mask_tools::{CanvasTool, picked_position};
use crate::develop::tabs::DevelopTab;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::pen::is_finger;
use crate::screens::map::ScreenMap;
use crate::settings::{Tab, default_dock};

/// Tab viewer that renders dockable panels.
///
/// Holds a mutable reference to the app. The dock state is taken out of
/// the app before creating the viewer, so there is no borrow conflict.
struct AppTabViewer<'a> {
    app: &'a mut LumenarkApp,
    /// The panel whose title was clicked.
    clicked: Option<Tab>,
    /// The dock does not tell its panels that they are disabled.
    is_enabled: bool,
    /// The first tab of each panel, and whether it is collapsed.
    first: Vec<(Tab, bool)>,
}

impl TabViewer for AppTabViewer<'_> {
    type Tab = Tab;

    fn id(&mut self, tab: &mut Tab) -> egui::Id {
        #[allow(deprecated)] // Id::new(hash) is the pattern recommended by egui_dock docs
        egui::Id::new(tab)
    }

    fn title(&mut self, tab: &mut Tab) -> egui::WidgetText {
        // The titles are localized display text; the dock identity above uses
        // the stable Tab enum, never these titles.
        match tab {
            Tab::Tools => self.app.develop_tab().label(&self.app.localization).into(),
            Tab::Layers => self
                .app
                .localization
                .text(MessageId::DevelopDockLayers)
                .into(),
        }
    }

    /// Nothing could bring a closed panel back.
    fn is_closeable(&self, _tab: &Tab) -> bool {
        false
    }

    fn on_tab_button(&mut self, tab: &mut Tab, response: &egui::Response) {
        if response.clicked() {
            self.clicked = Some(*tab);
        }
        // The same arrow as in front of sections, at the place of the button that collapses.
        let is_first = |(first, _): &&(Tab, bool)| first == tab;
        if let Some((_, is_collapsed)) = self.first.iter().find(is_first) {
            let center = egui::pos2(response.rect.left() - 13.0, response.rect.center().y);
            let style = response.ctx.global_style();
            let color = style.visuals.strong_text_color();
            let painter = response.ctx.layer_painter(response.layer_id);
            let openness = if *is_collapsed { 0.0 } else { 1.0 };
            paint_arrow(&painter, center, openness, color);
        }
    }

    fn ui(&mut self, ui: &mut egui::Ui, tab: &mut Tab) {
        if !self.is_enabled {
            ui.disable();
        }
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
        let localization = self.localization.clone();

        let name = |image: &ImageRef| copy_name(&localization, image.variant);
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
            let hint = localization.text(MessageId::DevelopVariantNewCopyHint);
            let button = localization.text(MessageId::DevelopVariantNewCopy);
            if ui.button(button).on_hover_text(hint).clicked() {
                self.create_variant();
            }
        });
        ui.add_space(4.0);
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
                // The variant number is a raw value and stays verbatim.
                let number = new_ref.variant.to_string();
                let args = MessageArgs::new().with("number", number.as_str());
                self.show_message(MessageId::DevelopStatusVariantCreated, &args);
                self.switch_variant(new_ref.id);
            }
            Err(e) => {
                self.show_service_error(
                    MessageId::DevelopErrorVariantCreate,
                    &ServiceError::from(e),
                );
            }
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

        match read_edits(catalog, id) {
            Ok((image_ref, graph, history)) => {
                let variant = image_ref.variant;
                session.replace_graph(image_ref, graph, history);
                // The status keeps only the stable kind and the raw variant
                // number, never a preformatted name, so it rerenders in a new
                // catalog after a language change.
                let number = variant.to_string();
                let args = MessageArgs::new()
                    .with("kind", variant_kind_key(variant))
                    .with("number", number.as_str());
                self.show_message(MessageId::DevelopStatusVariantShown, &args);
                // The photo is the same, so there is no need to load it again.
                self.show_other_edits();
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorVariantOpen, &e),
        }
    }

    /// Render the histogram with a separator below.
    fn ui_histogram(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        if let Some(session) = &self.session
            && let Err(e) = self.histogram.update(ui.ctx(), &self.renderer, session)
        {
            self.show_task_error(MessageId::DevelopErrorHistogram, &*e);
        }
        self.histogram
            .ui(ui, &localization, &mut self.settings.histogram_style);
        ui.add_space(4.0);
    }

    /// Render the settings of the selected layer, or of the background.
    fn ui_adjustments(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let Some(session) = &self.session else {
            ui.weak(localization.text(MessageId::DevelopNoPhotoOpen));
            return;
        };
        if self.selection.primary().is_some() {
            self.ui_layer_settings(ui);
            return;
        }
        if self.is_dodging() && self.develop_tab() == DevelopTab::Mask {
            // Its layer comes with the first stroke.
            self.ui_dodge_burn(ui);
            return;
        }
        let kinds = self.develop_tab().adjustments();
        let mut adjustments = session.graph().base.clone();
        let start = session.graph().start.adjustments();
        let repair_count = session.graph().repairs.len();
        let is_detail = self.develop_tab() == DevelopTab::Detail;
        ui.strong(localization.text(MessageId::DevelopBackgroundTitle));
        ui.weak(localization.text(MessageId::DevelopBackgroundHint));
        if self.develop_tab() == DevelopTab::Mask {
            self.ui_background_mask(ui);
            return;
        }
        ui.add_space(4.0);
        if is_detail {
            self.ui_denoise(ui);
            self.ui_enlargement(ui);
        }
        let tool = &mut self.mask_tools.tool;
        if self.adjustment_tools.ui_localized(
            ui,
            &localization,
            None,
            kinds,
            (&mut adjustments, &start),
            tool,
        ) && let Some(session) = &mut self.session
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
            let args = MessageArgs::new().with("count", repair_count);
            let text = self
                .localization
                .format(MessageId::DevelopDustRepairCount, &args);
            ui.weak(text);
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
            if ImageCanvas::ui_empty(ui, &self.localization) {
                self.set_module(Module::Library);
            }
            return;
        };

        let area = ui.available_rect_before_wrap();
        let fingers_move = self.settings.second_window.fingers_move;
        self.canvas.fingers_move = fingers_move && self.mask_tools.tool.paints();
        let photo_size = session.photo_size();
        let image_size = geometry.output_size(photo_size);
        let enlarged_size = session.enlarged(image_size);
        let ctx = ui.ctx().clone();
        let enlargement = session.graph().enlargement;
        self.canvas
            .set_enlargement(enlargement, &ctx, area, image_size);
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
            self.show_task_error(MessageId::DevelopErrorPreviewUpdate, &*e);
        }
        if let Err(e) = result_before {
            self.show_task_error(MessageId::DevelopErrorPreviewBeforeUpdate, &*e);
        }

        paint_enlarging(ui, area, &self.preview, &self.localization);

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
        self.canvas
            .ui_zoom_localized(ui, &self.localization, area, enlarged_size);
    }

    /// Render and use the tools for the selected layer's mask, or for picking a color.
    pub(crate) fn ui_canvas_tools(&mut self, ui: &mut egui::Ui, area: egui::Rect, map: &ScreenMap) {
        if self.is_open_photo_locked() {
            return;
        }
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
        } else if matches!(
            self.mask_tools.tool,
            CanvasTool::PickRangeColor | CanvasTool::PickBrushColor
        ) {
            if let Some(position) = picked_position(ui, area, map) {
                self.pick_range_color(position, ui.input(|i| i.modifiers.shift));
                ui.ctx().request_repaint();
            }
        } else if self.mask_tools.tool == CanvasTool::PickHue {
            if let Some(position) = picked_position(ui, area, map) {
                self.pick_hue(position);
                ui.ctx().request_repaint();
            }
        } else if self.mask_tools.tool == CanvasTool::PickGrey {
            self.ui_pick_grey(ui, area, map);
        } else if self.mask_tools.tool == CanvasTool::PickMixerColor {
            if let Some(position) = picked_position(ui, area, map) {
                self.pick_mixer_color(position);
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
                Err(e) => self.show_service_error(MessageId::DevelopErrorMaskEdit, &e),
            }
        }
    }

    /// Choose the color at a position in the color mixer.
    fn pick_mixer_color(&mut self, position: [f32; 2]) {
        let Some(session) = &self.session else { return };
        let color = match session.mixer_color_at(position, self.selection.primary()) {
            Ok(Some(color)) => color,
            Ok(None) => {
                self.show_message(MessageId::DevelopStatusNoMixerColor, &MessageArgs::new());
                return;
            }
            Err(e) => {
                self.show_service_error(MessageId::DevelopErrorMixerColorPick, &e);
                return;
            }
        };
        self.adjustment_tools.color.mixer_color = color;
        self.mask_tools.tool = CanvasTool::None;
        let args = MessageArgs::new().with("color", mixer_color_key(color));
        self.show_message(MessageId::DevelopStatusMixerColorChosen, &args);
    }

    /// Render the photo with the panels for editing it.
    pub(crate) fn ui_editor(&mut self, ui: &mut egui::Ui) {
        let is_shown = !self.is_focused();
        // The panels still belong to the photo before it.
        let is_opening = self.shown_opening().is_some();
        let is_locked = self.is_open_photo_locked();
        if is_locked {
            self.mask_tools.tool = CanvasTool::None;
        }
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
            if self.develop_tab() == DevelopTab::Detail
                && self.mask_tools.tool != CanvasTool::Repair
                && self.session.is_some()
            {
                self.ui_loupe(ui);
            } else {
                self.ui_histogram(ui);
            }
            if let Some(session) = &self.session {
                self.ui_newer_edits(ui, session.image_ref().id);
                let missing = missing_add_ons(session.graph());
                if !missing.is_empty() {
                    // The add-on names are raw values, joined only at render.
                    let names = missing.join(", ");
                    let args = MessageArgs::new().with("names", names.as_str());
                    let text = self
                        .localization
                        .format(MessageId::DevelopMissingAddOnsWarning, &args);
                    ui.colored_label(ui.visuals().warn_fg_color, text);
                }
            }
            if let Some(session) = &self.session {
                self.ui_limits(ui, session.image_ref().id);
            }
            self.ui_variant_selector(ui);
            // What is known about the file stays readable, and can be scrolled.
            if is_locked && self.develop_tab() != DevelopTab::History {
                ui.disable();
            }
            self.ui_develop_tab(ui, is_locked);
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
    fn ui_develop_tab(&mut self, ui: &mut egui::Ui, is_locked: bool) {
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
            ui.weak(self.localization.text(MessageId::DevelopNoPhotoOpen));
            return;
        }
        egui::ScrollArea::vertical()
            // The scroll identity uses the stable key, never the translated label.
            .id_salt(tab.key())
            .auto_shrink(false)
            .show(ui, |ui| match tab {
                DevelopTab::Looks => {
                    self.ui_look_section(ui);
                    self.ui_presets(ui);
                }
                DevelopTab::Lens => self.ui_lens(ui),
                DevelopTab::Crop => self.ui_crop_settings(ui),
                _ => self.ui_history(ui, is_locked),
            });
    }

    /// Render the panels that the user can arrange.
    fn ui_dock(&mut self, ui: &mut egui::Ui) {
        let mut dock_state = std::mem::replace(&mut self.settings.dock, default_dock());
        let first = dock_state.iter_leaves();
        let first = first.filter_map(|(_, leaf)| Some((*leaf.tabs.first()?, leaf.collapsed)));
        let first = first.collect();
        let mut viewer = AppTabViewer {
            app: self,
            clicked: None,
            is_enabled: ui.is_enabled(),
            first,
        };
        DockArea::new(&mut dock_state)
            .style(dock_style(ui.style()))
            .show_close_buttons(false)
            .show_leaf_close_all_buttons(false)
            .show_inside(ui, &mut viewer);
        if let Some(tab) = viewer.clicked {
            toggle_panel(&mut dock_state, tab);
        }
        self.settings.dock = dock_state;
    }
}

/// Panels look like the sections in them instead of like the tabs of a browser.
fn dock_style(style: &egui::Style) -> egui_dock::Style {
    let visuals = &style.visuals;
    let mut dock = egui_dock::Style::from_egui(style);
    let bar = visuals.widgets.inactive.weak_bg_fill;
    dock.tab_bar.bg_fill = bar;
    dock.tab_bar.height = style.spacing.interact_size.y + 8.0;
    dock.tab_bar.corner_radius = egui::CornerRadius::same(4);
    dock.tab_bar.hline_color = Color32::TRANSPARENT;
    dock.buttons.collapse_tabs_color = Color32::TRANSPARENT;
    dock.buttons.collapse_tabs_active_color = Color32::TRANSPARENT;
    dock.buttons.collapse_tabs_bg_fill = Color32::TRANSPARENT;
    dock.buttons.collapse_tabs_border_color = Color32::TRANSPARENT;
    dock.separator.color_idle = Color32::TRANSPARENT;
    dock.separator.extra_interact_width = 4.0;
    dock.tab.tab_body.stroke = egui::Stroke::NONE;
    dock.tab.tab_body.inner_margin = egui::Margin::symmetric(2, 6);
    let tab = &mut dock.tab;
    for (state, is_shown) in [
        (&mut tab.active, true),
        (&mut tab.focused, true),
        (&mut tab.hovered, true),
        (&mut tab.active_with_kb_focus, true),
        (&mut tab.focused_with_kb_focus, true),
        (&mut tab.inactive, false),
        (&mut tab.inactive_with_kb_focus, false),
    ] {
        state.bg_fill = Color32::TRANSPARENT;
        state.outline_color = Color32::TRANSPARENT;
        state.text_color = if is_shown {
            visuals.strong_text_color()
        } else {
            visuals.weak_text_color()
        };
    }
    dock
}

/// Collapse or open a panel after a click on its title. If the user put both panels on top of
/// each other, the click chooses one instead, and the arrow collapses them.
fn toggle_panel(dock: &mut DockState<Tab>, tab: Tab) {
    let tree = dock.main_surface_mut();
    // Panels in their own windows only have the arrow.
    let Some((node, _)) = tree.find_tab(&tab) else {
        return;
    };
    if tree[node].tabs_count() != 1 {
        return;
    }
    let is_collapsed = !tree[node].is_collapsed();
    tree[node].set_collapsed(is_collapsed);
    let mut parent = node.parent();
    while let Some(index) = parent {
        let children = [&tree[index.left()], &tree[index.right()]];
        let [left, right] = children.map(egui_dock::Node::collapsed_leaf_count);
        let all = children.iter().all(|child| child.is_collapsed());
        let count = if tree[index].is_horizontal() {
            left.max(right)
        } else {
            left + right
        };
        tree[index].set_collapsed(all);
        tree[index].set_collapsed_leaf_count(count);
        parent = index.parent();
    }
}

/// What the user sees for a virtual copy. This is display-only text derived
/// from the variant number; the number itself is a raw value and stays
/// verbatim. Stored names are never localized.
fn copy_name(localization: &Localizer, variant: u32) -> String {
    match variant {
        0 => localization.text(MessageId::DevelopVariantOriginal),
        number => {
            let number = number.to_string();
            let args = MessageArgs::new().with("number", number.as_str());
            localization.format(MessageId::DevelopVariantCopy, &args)
        }
    }
}

/// The stable select key of a virtual copy for the shown status: `original`
/// for the first variant, `copy` for the others. This is a stable identifier,
/// not display text.
fn variant_kind_key(variant: u32) -> &'static str {
    if variant == 0 { "original" } else { "copy" }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::develop::edit_presets::tests_support::synthetic_localizer;
    use crate::localization::StatusMessage;
    use lumenark_core::MixerColor;

    #[test]
    fn exact_english_for_every_mixer_color_status() {
        let localization = Localizer::bootstrap();
        for color in MixerColor::ALL {
            let args = MessageArgs::new().with("color", mixer_color_key(color));
            let text = localization.format(MessageId::DevelopStatusMixerColorChosen, &args);
            // Byte-identical to the previous `format!("{} chosen in the color
            // mixer", color.name())` for all eight colors.
            assert_eq!(
                text,
                format!("{} chosen in the color mixer", color.name()),
                "{color:?}"
            );
        }
    }

    #[test]
    fn exact_english_for_virtual_copy_names() {
        let localization = Localizer::bootstrap();
        assert_eq!(copy_name(&localization, 0), "Original");
        assert_eq!(copy_name(&localization, 1), "Copy 1");
        assert_eq!(copy_name(&localization, 12), "Copy 12");
    }

    #[test]
    fn the_shown_status_rerenders_after_a_language_change() {
        // The shared synthetic fixture is token-only formatting data, not a
        // translation; its variant-shown entry was independently validated as
        // a formatting token on 2026-12-28.
        let english = Localizer::bootstrap();
        let synthetic = synthetic_localizer();
        // The cached status keeps only the stable kind and the raw variant
        // number, never a preformatted name.
        let shown = |localization: &Localizer, variant: u32| {
            let number = variant.to_string();
            let args = MessageArgs::new()
                .with("kind", variant_kind_key(variant))
                .with("number", number.as_str());
            StatusMessage::localized(
                localization,
                MessageId::DevelopStatusVariantShown,
                &args,
                false,
            )
        };
        let mut copy = shown(&english, 2);
        assert_eq!(copy.text(), "Shown: Copy 2");
        copy.reload(&synthetic);
        assert_eq!(copy.text(), "HV-copy:2");

        let mut original = shown(&english, 0);
        assert_eq!(original.text(), "Shown: Original");
        original.reload(&synthetic);
        assert_eq!(original.text(), "HV-original");
    }
}
