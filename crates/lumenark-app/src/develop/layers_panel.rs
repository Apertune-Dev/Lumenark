//! The Layers panel, and the settings of the selected layer and its mask.

use std::collections::HashSet;

use eframe::egui::{self, Color32};
use lumenark_core::{
    Adjustments, BlendMode, ColorTag, Layer, LayerId, LayerType, Mask, MaskCombine, MaskShape,
};
use lumenark_services::{
    EdgeSettings, ImageSession, ServiceError, SimilaritySettings, clear_brush_strokes,
    duplicate_layer, group_layers, move_layer_to, remove_layer, remove_mask_component,
    rename_layer, reorder_layer, set_edge_settings, set_layer_adjustments, set_layer_blend_mode,
    set_layer_color_tag, set_layer_enabled, set_layer_opacity, set_mask_component_combine,
    set_mask_component_shape, set_mask_density, set_mask_edge_smoothness, set_mask_feather,
    set_mask_inverted, ungroup_layers,
};

use crate::app::LumenarkApp;
use crate::controls::rail;
use crate::develop::area_tools::show_swatch;
use crate::develop::mask_tools::{BrushKind, BrushSettings, CanvasTool};
use crate::develop::people_tool::{parts_display_name, parts_name};
use crate::develop::tabs::DevelopTab;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::shortcuts::ShortcutAction;
use crate::toggle::ToggleUi;

/// Room for the names of sliders.
const LABEL_WIDTH: f32 = 104.0;
const BLEND_MODES: [BlendMode; 13] = [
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
];

/// Tools that choose the area of a layer, with their stable select keys for
/// the shared shape-name message.
const AREA_TOOLS: [(CanvasTool, &str); 7] = [
    (CanvasTool::Brush, "brush"),
    (CanvasTool::DrawLinear, "linear-gradient"),
    (CanvasTool::DrawRadial, "radial-gradient"),
    (CanvasTool::PickLuminance, "brightness-range"),
    (CanvasTool::PickRangeColor, "color-range"),
    (CanvasTool::PickHue, "color-wheel"),
    (CanvasTool::DrawSubject, "subject"),
];

/// Space for the name of a layer, and for each value behind it.
const MIN_NAME_WIDTH: f32 = 80.0;
const VALUE_WIDTH: f32 = 60.0;

const COLOR_TAGS: [Option<ColorTag>; 7] = [
    None,
    Some(ColorTag::Red),
    Some(ColorTag::Orange),
    Some(ColorTag::Green),
    Some(ColorTag::Blue),
    Some(ColorTag::Purple),
    Some(ColorTag::Gray),
];

/// Selection and name editing in the layer stack.
#[derive(Default)]
pub struct LayerSelection {
    /// Selected layers in the order they were clicked. The settings of the last
    /// one are shown.
    layers: Vec<LayerId>,
    /// Groups whose content is hidden in the panel.
    collapsed: HashSet<LayerId>,
    renaming: Option<Renaming>,
}

struct Renaming {
    layer: LayerId,
    name: String,
    /// Whether the text field got the keyboard focus already.
    has_focus: bool,
}

impl LayerSelection {
    /// The layer whose settings are shown.
    pub fn primary(&self) -> Option<LayerId> {
        self.layers.last().copied()
    }

    /// Forget layers that do not exist any more, for example after an undo.
    pub fn retain_existing(&mut self, session: &ImageSession) {
        let exists = |id: LayerId| session.graph().layer(id).is_some();
        self.layers.retain(|id| exists(*id));
        self.collapsed.retain(|id| exists(*id));
        self.renaming.take_if(|renaming| !exists(renaming.layer));
    }

    pub(crate) fn contains(&self, id: LayerId) -> bool {
        self.layers.contains(&id)
    }

    /// The visible layers from top to bottom, as shown in the panel.
    pub(crate) fn shown_order(&self, layers: &[Layer]) -> Vec<LayerId> {
        shown_order(layers, &self.collapsed)
    }

    /// Select by click. Ctrl adds or removes one layer, Shift selects all layers
    /// up to the clicked one. `visible` lists all layers in their shown order.
    pub(crate) fn click(&mut self, id: LayerId, ctrl: bool, shift: bool, visible: &[LayerId]) {
        let index_of = |id| visible.iter().position(|other| *other == id);
        if ctrl {
            let count = self.layers.len();
            self.layers.retain(|other| *other != id);
            if self.layers.len() == count {
                self.layers.push(id);
            }
        } else if shift
            && let Some(from) = self.primary().and_then(index_of)
            && let Some(to) = index_of(id)
        {
            self.layers = visible[from.min(to)..=from.max(to)].to_vec();
            // Keep the clicked layer last.
            self.layers.retain(|other| *other != id);
            self.layers.push(id);
        } else {
            self.layers = vec![id];
        }
    }
}

/// The visible layers from top to bottom, as shown in the panel.
fn shown_order(layers: &[Layer], collapsed: &HashSet<LayerId>) -> Vec<LayerId> {
    let rows = layers.iter().rev();
    rows.flat_map(|layer| {
        let mut ids = vec![layer.id];
        if !collapsed.contains(&layer.id) {
            ids.extend(shown_order(layer.children(), collapsed));
        }
        ids
    })
    .collect()
}

/// Exposure for the layer list. Empty if there is none.
pub(crate) fn exposure_label(ev: f32) -> String {
    if ev == 0.0 {
        String::new()
    } else {
        format!("{ev:+.2} EV")
    }
}

pub(crate) fn tag_color(tag: Option<ColorTag>) -> Option<Color32> {
    tag.map(|tag| match tag {
        ColorTag::Gray => Color32::GRAY,
        ColorTag::Red => Color32::RED,
        ColorTag::Orange => Color32::from_rgb(255, 165, 0),
        ColorTag::Green => Color32::GREEN,
        ColorTag::Blue => Color32::BLUE,
        ColorTag::Purple => Color32::from_rgb(128, 0, 128),
    })
}

/// The stable select key of a blend mode for the app messages. This is a
/// stable identifier, not display text. Shared with the node view summary.
pub(crate) fn blend_mode_key(mode: BlendMode) -> &'static str {
    match mode {
        BlendMode::Normal => "normal",
        BlendMode::Multiply => "multiply",
        BlendMode::Screen => "screen",
        BlendMode::Overlay => "overlay",
        BlendMode::SoftLight => "soft-light",
        BlendMode::HardLight => "hard-light",
        BlendMode::Color => "color",
        BlendMode::Luminosity => "luminosity",
        BlendMode::Hue => "hue",
        BlendMode::Saturation => "saturation",
        BlendMode::Difference => "difference",
        BlendMode::LighterColor => "lighter-color",
        BlendMode::DarkerColor => "darker-color",
    }
}

/// The stable select key of a mask combine mode for the app messages.
fn combine_key(combine: MaskCombine) -> &'static str {
    match combine {
        MaskCombine::Add => "add",
        MaskCombine::Subtract => "subtract",
        MaskCombine::Intersect => "intersect",
    }
}

/// The stable select key of a mask shape for the app messages. This is a
/// stable identifier, not display text.
fn shape_key(shape: &MaskShape) -> &'static str {
    match shape {
        MaskShape::LinearGradient { .. } => "linear-gradient",
        MaskShape::RadialGradient { .. } => "radial-gradient",
        MaskShape::LuminanceRange { .. } => "brightness-range",
        MaskShape::ColorRange { .. } => "color-range",
        MaskShape::HueRange { .. } => "color-wheel",
        MaskShape::Brush { .. } => "brush",
        MaskShape::EdgeBrush { .. } => "edge-brush",
        MaskShape::ColorBrush { .. } => "color-brush",
        MaskShape::Subject { .. } => "subject",
        MaskShape::People { .. } => "people",
        MaskShape::Sky { .. } => "sky",
        MaskShape::AiSubject { .. } => "ai-subject",
        MaskShape::AiSky { .. } => "ai-sky",
    }
}

/// The display name of a mask shape in the active catalog. Presentation
/// only: [`shape_name`] keeps the raw functional name that stored layer
/// names use, and this never changes stored values.
pub(crate) fn shape_display_name(localization: &Localizer, shape: &MaskShape) -> String {
    let parts = match shape {
        // These are not in the list, because languages without them would show its last entry.
        MaskShape::EdgeBrush { .. } => {
            return localization.text(MessageId::DevelopMaskShapeEdgeBrush);
        }
        MaskShape::ColorBrush { .. } => {
            return localization.text(MessageId::DevelopMaskShapeColorBrush);
        }
        MaskShape::People { parts, .. } => parts_display_name(localization, parts),
        _ => String::new(),
    };
    let args = MessageArgs::new()
        .with("shape", shape_key(shape))
        .with("parts", parts.as_str());
    localization.format(MessageId::DevelopMaskShapeName, &args)
}

/// The display name of an area tool button, which reuses the shape names.
fn area_name(localization: &Localizer, key: &str) -> String {
    let args = MessageArgs::new().with("shape", key).with("parts", "");
    localization.format(MessageId::DevelopMaskShapeName, &args)
}

impl LumenarkApp {
    // ─── Operations ────────────────────────────────────────────────────

    /// Change the session, showing the registered error message if that
    /// fails. Structured service errors map at the app boundary; unmapped
    /// diagnostics stay raw technical details.
    pub(crate) fn edit_localized<T>(
        &mut self,
        id: MessageId,
        edit: impl FnOnce(&mut ImageSession) -> Result<T, ServiceError>,
    ) -> Option<T> {
        let result = edit(self.session.as_mut()?);
        // An edit of several layers can fail after changing some of them.
        self.mark_edits_dirty();
        result.inspect_err(|e| self.show_service_error(id, e)).ok()
    }

    pub(crate) fn select_layers(&mut self, layers: Vec<LayerId>) {
        self.stop_tool();
        self.selection.layers = layers;
        self.mask_tools.select(0);
    }

    /// Selected layers from bottom to top, without layers inside selected groups.
    pub(crate) fn outermost_selected(&self) -> Vec<LayerId> {
        self.session
            .as_ref()
            .map(|session| session.graph().outermost(&self.selection.layers))
            .unwrap_or_default()
    }

    /// Finish what the user does on the photo.
    fn stop_tool(&mut self) {
        if self.mask_tools.tool != CanvasTool::None {
            self.choose_tool(CanvasTool::None);
        }
    }

    /// Add a layer that changes the whole photo until it gets a mask.
    pub(crate) fn add_whole_layer(&mut self) {
        let Some(session) = &self.session else { return };
        let name = format!("Layer {}", session.graph().layers.len() + 1);
        self.add_new_layer(Layer::adjustments(&name, Adjustments::default()));
    }

    pub(crate) fn delete_selected_layers(&mut self) {
        let ids = self.outermost_selected();
        if ids.is_empty() {
            return;
        }
        let deleted = self.edit_localized(MessageId::DevelopErrorLayersDelete, |session| {
            ids.iter()
                .try_for_each(|id| remove_layer(session, *id).map(drop))
        });
        self.select_layers(Vec::new());
        if deleted.is_some() {
            let args = MessageArgs::new().with("count", ids.len());
            self.show_message(MessageId::DevelopStatusLayersDeleted, &args);
        }
    }

    pub(crate) fn duplicate_selected_layers(&mut self) {
        let ids = self.outermost_selected();
        if ids.is_empty() {
            return;
        }
        let copies = self.edit_localized(MessageId::DevelopErrorLayersDuplicate, |session| {
            ids.iter()
                .map(|id| duplicate_layer(session, *id))
                .collect::<Result<Vec<_>, _>>()
        });
        if let Some(copies) = copies {
            let count = copies.len();
            self.select_layers(copies);
            let args = MessageArgs::new().with("count", count);
            self.show_message(MessageId::DevelopStatusLayersDuplicated, &args);
        }
    }

    /// Hide all selected layers, or show them if they are hidden.
    pub(crate) fn toggle_selected_layers(&mut self) {
        let ids = self.outermost_selected();
        let Some(session) = &self.session else { return };
        let is_shown = |id: &LayerId| session.graph().layer(*id).is_some_and(|l| l.enabled);
        let is_enabled = !ids.iter().any(is_shown);
        if ids.is_empty() {
            return;
        }
        self.edit_localized(MessageId::DevelopErrorLayersToggle, |session| {
            for id in &ids {
                set_layer_enabled(session, *id, is_enabled)?;
            }
            Ok(())
        });
    }

    pub(crate) fn group_selected_layers(&mut self) {
        let ids = self.outermost_selected();
        if ids.is_empty() {
            return;
        }
        // The default group name is a stored functional name and stays raw.
        let group = self.edit_localized(MessageId::DevelopErrorLayersGroup, |session| {
            group_layers(session, &ids, "Group")
        });
        if let Some(group) = group {
            self.select_layers(vec![group]);
            let args = MessageArgs::new().with("count", ids.len());
            self.show_message(MessageId::DevelopStatusLayersGrouped, &args);
        }
    }

    /// Dissolve all selected groups. Other selected layers stay as they are.
    pub(crate) fn ungroup_selected_layers(&mut self) {
        let Some(session) = &self.session else { return };
        let is_group = |id: &LayerId| {
            let layer = session.graph().layer(*id);
            layer.is_some_and(|layer| matches!(layer.layer_type, LayerType::Group { .. }))
        };
        let groups: Vec<_> = self
            .outermost_selected()
            .into_iter()
            .filter(is_group)
            .collect();
        if groups.is_empty() {
            return;
        }
        let released = self.edit_localized(MessageId::DevelopErrorLayersUngroup, |session| {
            let mut released = Vec::new();
            for group in groups {
                released.extend(ungroup_layers(session, group)?);
            }
            Ok(released)
        });
        if let Some(released) = released {
            self.select_layers(released);
            self.show_message(MessageId::DevelopStatusGroupDissolved, &MessageArgs::new());
        }
    }

    // ─── Layer stack ───────────────────────────────────────────────────

    /// Render the Layers panel — the layer stack for the current image.
    pub(crate) fn ui_layers_panel(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.add_space(4.0);
        ui.add_enabled_ui(self.session.is_some(), |ui| self.ui_layer_toolbar(ui));
        ui.separator();

        let Some(session) = &self.session else {
            ui.label(localization.text(MessageId::DevelopNoPhotoOpen));
            return;
        };

        // Clone layer data to avoid borrow conflicts during rendering.
        let layers = session.graph().layers.clone();
        let base_exposure = session.graph().base.light.exposure;

        // Drop thumbnails of layers that no longer exist.
        self.layer_thumbnails.retain(session.graph());

        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(ui, |ui| {
                let order = self.selection.shown_order(&layers);
                self.ui_layer_rows(ui, &layers, &order, 0.0);
                if !layers.is_empty() {
                    ui.separator();
                }

                // Everything that is not in a layer. It cannot be moved or deleted.
                ui.horizontal(|ui| {
                    ui.add_space(20.0); // indent to align with layer rows
                    ui.label("🔒");
                    // Thumbnail of the base adjustments without any layers.
                    // Uses a sentinel LayerId since the background has no ID.
                    self.ui_layer_thumbnail(ui, LayerId::nil(), 0);
                    let is_selected = self.selection.layers.is_empty();
                    if ui
                        .selectable_label(
                            is_selected,
                            localization.text(MessageId::DevelopBackgroundTitle),
                        )
                        .on_hover_text(localization.text(MessageId::DevelopLayersBackgroundHint))
                        .clicked()
                    {
                        self.select_layers(Vec::new());
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(exposure_label(base_exposure));
                    });
                });
            });
    }

    fn ui_layer_toolbar(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let shortcuts = self.settings.shortcuts.clone();
        let whole_photo = shortcuts.localized_hint(
            &localization,
            MessageId::DevelopLayersWholePhoto,
            ShortcutAction::NewLayer,
        );
        ui.horizontal_wrapped(|ui| {
            ui.menu_button(localization.text(MessageId::DevelopLayersAddMenu), |ui| {
                ui.weak(localization.text(MessageId::DevelopLayersAddQuestion));
                if ui
                    .button(localization.text(MessageId::DevelopLayersWholePhoto))
                    .on_hover_text(whole_photo)
                    .clicked()
                {
                    self.add_whole_layer();
                }
                for (tool, key) in AREA_TOOLS {
                    if ui.button(area_name(&localization, key)).clicked() {
                        // Not to the mask of the selected layer.
                        self.select_layers(Vec::new());
                        self.choose_tool(tool);
                    }
                }
                self.ui_effect_menu(ui);
            })
            .response
            .on_hover_text(localization.text(MessageId::DevelopLayersAddMenuHint));

            let has_selection = !self.selection.layers.is_empty();
            let button = |ui: &mut egui::Ui, label: String, hint: MessageId, action| {
                ui.add_enabled(has_selection, egui::Button::new(label).small())
                    .on_hover_text(shortcuts.localized_hint(&localization, hint, action))
                    .on_disabled_hover_text(
                        localization.text(MessageId::DevelopLayersSelectFirstHint),
                    )
                    .clicked()
            };
            if button(
                ui,
                localization.text(MessageId::DevelopLayersActionGroup),
                MessageId::DevelopLayersGroupHint,
                ShortcutAction::GroupLayers,
            ) {
                self.group_selected_layers();
            }
            if button(
                ui,
                localization.text(MessageId::DevelopLayersActionDuplicate),
                MessageId::DevelopLayersDuplicateHint,
                ShortcutAction::DuplicateLayer,
            ) {
                self.duplicate_selected_layers();
            }
            if button(
                ui,
                localization.text(MessageId::DevelopActionDelete),
                MessageId::DevelopLayersDeleteHint,
                ShortcutAction::Delete,
            ) {
                self.delete_selected_layers();
            }
            self.ui_template_menu(ui);
            ui.toggle_value(
                &mut self.node_view_open,
                localization.text(MessageId::DevelopLayersNodesToggle),
            )
            .on_hover_text(localization.text(MessageId::DevelopLayersNodesToggleHint));
        });
    }

    /// Render layers from top to bottom, and the content of groups below them.
    fn ui_layer_rows(
        &mut self,
        ui: &mut egui::Ui,
        layers: &[Layer],
        order: &[LayerId],
        indent: f32,
    ) {
        for (index, layer) in layers.iter().enumerate().rev() {
            self.ui_layer_row(ui, layer, index, order, indent);
            if !self.selection.collapsed.contains(&layer.id) {
                self.ui_layer_rows(ui, layer.children(), order, indent + 20.0);
            }
        }
    }

    /// Render a single layer row. `index` is the position in its group or the stack.
    fn ui_layer_row(
        &mut self,
        ui: &mut egui::Ui,
        layer: &Layer,
        index: usize,
        order: &[LayerId],
        indent: f32,
    ) {
        let row = ui.horizontal(|ui| {
            ui.add_space(indent);

            // Drag handle for reordering.
            let (handle, response) =
                ui.allocate_exact_size(egui::vec2(12.0, 16.0), egui::Sense::drag());
            for line in [-3.0, 0.0, 3.0] {
                ui.painter().hline(
                    handle.shrink(2.0).x_range(),
                    handle.center().y + line,
                    egui::Stroke::new(1.0_f32, ui.visuals().weak_text_color()),
                );
            }
            response
                .on_hover_and_drag_cursor(egui::CursorIcon::Grab)
                .dnd_set_drag_payload(layer.id);

            let shortcuts = &self.settings.shortcuts;
            let localization = self.localization.clone();
            let eye_hint = shortcuts.localized_hint(
                &localization,
                MessageId::DevelopLayersShowHide,
                ShortcutAction::ToggleLayer,
            );
            let eye =
                egui::Button::selectable(layer.enabled, if layer.enabled { "👁" } else { "–" });
            if ui
                .add_sized([20.0, 18.0], eye)
                .on_hover_text(eye_hint)
                .clicked()
            {
                self.edit_localized(MessageId::DevelopErrorLayerToggle, |session| {
                    set_layer_enabled(session, layer.id, !layer.enabled)
                });
            }

            // Thumbnail for top-level layers, showing the cumulative effect.
            if indent == 0.0 {
                self.ui_layer_thumbnail(ui, layer.id, index + 1);
            }

            self.ui_color_tag(ui, layer);
            if let LayerType::Group { .. } = layer.layer_type {
                self.ui_collapse_button(ui, layer.id);
            }
            self.ui_mask_doubt(ui, layer.id);

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.ui_layer_row_end(ui, layer, index);
                ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                    self.ui_layer_name(ui, layer, order);
                });
            });
        });

        // The whole row is a drop target.
        let rect = row.response.rect;
        let dragged = egui::DragAndDrop::payload::<LayerId>(ui.ctx());
        if dragged.is_some_and(|dragged| *dragged != layer.id) && ui.rect_contains_pointer(rect) {
            let color = ui.visuals().selection.bg_fill;
            ui.painter().hline(
                rect.x_range(),
                rect.top(),
                egui::Stroke::new(2.0_f32, color),
            );
            if ui.input(|i| i.pointer.any_released())
                && let Some(dragged) = egui::DragAndDrop::take_payload::<LayerId>(ui.ctx())
            {
                self.edit_localized(MessageId::DevelopErrorLayerMove, |session| {
                    move_layer_to(session, *dragged, layer.id)
                });
            }
        }
    }

    /// Arrow that hides or shows the content of a group.
    fn ui_collapse_button(&mut self, ui: &mut egui::Ui, group: LayerId) {
        let localization = self.localization.clone();
        let collapsed = &mut self.selection.collapsed;
        let is_collapsed = collapsed.contains(&group);
        let arrow = if is_collapsed { "⏵" } else { "⏷" };
        let args = MessageArgs::new().with(
            "collapsed-kind",
            if is_collapsed {
                "collapsed"
            } else {
                "expanded"
            },
        );
        let help = localization.format(MessageId::DevelopLayersGroupVisibilityHint, &args);
        let button = egui::Button::new(arrow).frame(false);
        if ui.add(button).on_hover_text(help).clicked() {
            if is_collapsed {
                collapsed.remove(&group);
            } else {
                collapsed.insert(group);
                // Hidden layers must not be deleted by accident.
                self.select_layers(vec![group]);
            }
        }
    }

    /// Dot with the layer's color. A click chooses the next one.
    fn ui_color_tag(&mut self, ui: &mut egui::Ui, layer: &Layer) {
        let localization = self.localization.clone();
        let line = ui.visuals().widgets.noninteractive.bg_stroke.color;
        let color = tag_color(layer.color_tag).unwrap_or(line);
        let (rect, response) = ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::click());
        ui.painter()
            .circle(rect.center(), 5.0, color, egui::Stroke::new(1.0_f32, line));
        if response
            .on_hover_text(localization.text(MessageId::DevelopLayersColorTagHint))
            .clicked()
        {
            let current = COLOR_TAGS.iter().position(|tag| *tag == layer.color_tag);
            let next = COLOR_TAGS[(current.unwrap_or(0) + 1) % COLOR_TAGS.len()];
            self.edit_localized(MessageId::DevelopErrorLayerColorTag, |session| {
                set_layer_color_tag(session, layer.id, next)
            });
        }
    }

    /// Render the thumbnail of a layer's cumulative effect.
    ///
    /// `layer_count` is how many layers from the bottom to include
    /// (0 for the background, `index + 1` for the layer at `index`).
    fn ui_layer_thumbnail(&mut self, ui: &mut egui::Ui, layer_id: LayerId, layer_count: usize) {
        use crate::develop::layer_thumbnails::LAYER_THUMB_SIZE;

        let size = egui::vec2(LAYER_THUMB_SIZE, LAYER_THUMB_SIZE);
        let Some(session) = &self.session else {
            ui.allocate_exact_size(size, egui::Sense::hover());
            return;
        };
        let texture = match self.layer_thumbnails.get(
            ui.ctx(),
            &self.renderer,
            session,
            layer_id,
            layer_count,
        ) {
            Ok(texture) => texture,
            Err(e) => {
                self.show_task_error(MessageId::DevelopErrorLayerThumbnail, e.as_ref());
                None
            }
        };
        if let Some(texture) = texture {
            let sized = egui::load::SizedTexture::new(texture.id(), size);
            ui.add(egui::Image::from_texture(sized).corner_radius(3.0));
        } else {
            // Placeholder while the thumbnail is unavailable.
            let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
            ui.painter()
                .rect_filled(rect, 3.0, ui.visuals().faint_bg_color);
        }
    }

    /// Setting of the layer and the buttons to move it, from right to left.
    fn ui_layer_row_end(&mut self, ui: &mut egui::Ui, layer: &Layer, index: usize) {
        let localization = self.localization.clone();
        let mut target = None;
        if ui
            .small_button("▼")
            .on_hover_text(localization.text(MessageId::DevelopLayersMoveDownHint))
            .clicked()
        {
            target = index.checked_sub(1);
        }
        if ui
            .small_button("▲")
            .on_hover_text(localization.text(MessageId::DevelopLayersMoveUpHint))
            .clicked()
        {
            target = Some(index + 1);
        }
        if let Some(target) = target {
            self.edit_localized(MessageId::DevelopErrorLayerMove, |session| {
                reorder_layer(session, layer.id, target)
            });
        }

        // The name is more important than these.
        if ui.available_width() < MIN_NAME_WIDTH + VALUE_WIDTH {
            return;
        }
        ui.label(match &layer.layer_type {
            LayerType::Adjustments(adjustments) => exposure_label(adjustments.light.exposure),
            LayerType::Group { layers } => format!("({})", layers.len()),
            // There is nothing short to say about it.
            LayerType::Effect(_) => String::new(),
        });
        if layer.opacity < 1.0 && ui.available_width() >= MIN_NAME_WIDTH + VALUE_WIDTH {
            ui.label(format!("{:.0}%", layer.opacity * 100.0));
        }
    }

    fn ui_layer_name(&mut self, ui: &mut egui::Ui, layer: &Layer, order: &[LayerId]) {
        let localization = self.localization.clone();
        if let Some(renaming) = &mut self.selection.renaming
            && renaming.layer == layer.id
        {
            let response = ui.text_edit_singleline(&mut renaming.name);
            if !std::mem::replace(&mut renaming.has_focus, true) {
                response.request_focus();
            } else if response.lost_focus() {
                // Enter and clicks elsewhere keep the new name.
                let is_cancelled = ui.input(|i| i.key_pressed(egui::Key::Escape));
                let name = renaming.name.trim().to_string();
                self.selection.renaming = None;
                if !is_cancelled && !name.is_empty() {
                    self.edit_localized(MessageId::DevelopErrorLayerRename, |session| {
                        rename_layer(session, layer.id, &name)
                    });
                }
            }
            return;
        }

        let is_group = matches!(layer.layer_type, LayerType::Group { .. });
        let label = format!("{}{}", if is_group { "📁 " } else { "" }, layer.name);
        let is_selected = self.selection.layers.contains(&layer.id);
        // The raw formatted command modifier stays verbatim in its argument.
        let modifiers = ui.ctx().format_modifiers(egui::Modifiers::COMMAND);
        let args = MessageArgs::new().with("modifiers", modifiers.as_str());
        let hint = localization.format(MessageId::DevelopLayersNameHint, &args);
        let response = ui
            .add(egui::Button::selectable(is_selected, label).truncate())
            .on_hover_text(hint);
        if response.secondary_clicked() && !is_selected {
            // The menu acts on the selection.
            self.select_layers(vec![layer.id]);
        }
        response.context_menu(|ui| self.ui_layer_menu(ui, layer));
        if response.double_clicked() {
            self.start_renaming(layer);
        } else if response.clicked() {
            let modifiers = ui.input(|i| i.modifiers);
            self.selection
                .click(layer.id, modifiers.command, modifiers.shift, order);
            self.stop_tool();
            self.mask_tools.select(0);
        }
    }

    fn start_renaming(&mut self, layer: &Layer) {
        self.selection.renaming = Some(Renaming {
            layer: layer.id,
            name: layer.name.clone(),
            has_focus: false,
        });
    }

    /// Right-click menu of a layer. Except for renaming, it acts on all selected
    /// layers.
    pub(crate) fn ui_layer_menu(&mut self, ui: &mut egui::Ui, layer: &Layer) {
        let localization = self.localization.clone();
        let shortcuts = self.settings.shortcuts.clone();
        let shortcut = |action| {
            let binding = shortcuts.get(action);
            binding.map(|binding| binding.format()).unwrap_or_default()
        };
        let duplicate = shortcut(ShortcutAction::DuplicateLayer);
        let group = shortcut(ShortcutAction::GroupLayers);
        let ungroup = shortcut(ShortcutAction::UngroupLayers);
        let delete = shortcut(ShortcutAction::Delete);
        let item = |ui: &mut egui::Ui, name: String, shortcut: String| {
            ui.add(egui::Button::new(name).shortcut_text(shortcut))
                .clicked()
        };

        if item(
            ui,
            localization.text(MessageId::DevelopActionRename),
            String::new(),
        ) {
            self.start_renaming(layer);
        }
        if item(
            ui,
            localization.text(MessageId::DevelopLayersActionDuplicate),
            duplicate,
        ) {
            self.duplicate_selected_layers();
        }
        if item(
            ui,
            localization.text(MessageId::DevelopLayersActionGroup),
            group,
        ) {
            self.group_selected_layers();
        }
        if matches!(layer.layer_type, LayerType::Group { .. })
            && item(
                ui,
                localization.text(MessageId::DevelopLayersActionUngroup),
                ungroup,
            )
        {
            self.ungroup_selected_layers();
        }
        if item(
            ui,
            localization.text(MessageId::DevelopLayersSaveAsTemplate),
            String::new(),
        ) {
            self.ask_to_save_template(true);
        }
        ui.separator();
        if item(
            ui,
            localization.text(MessageId::DevelopActionDelete),
            delete,
        ) {
            self.delete_selected_layers();
        }
    }

    // ─── Layer settings ────────────────────────────────────────────────

    /// Render the settings of the selected layer. Returns `false` if none is selected.
    pub(crate) fn ui_layer_settings(&mut self, ui: &mut egui::Ui) -> bool {
        let localization = self.localization.clone();
        let layer = self
            .session
            .as_ref()
            .zip(self.selection.primary())
            .and_then(|(session, id)| session.graph().layer(id))
            .cloned();
        let Some(layer) = layer else {
            return false;
        };
        let id = layer.id;

        ui.strong(&layer.name);
        ui.add_space(4.0);
        let tab = self.develop_tab();
        if tab == DevelopTab::Mask {
            self.ui_dodge_burn(ui);
            if let Some(opacity) = slider_localized(
                ui,
                &localization,
                MessageId::DevelopLayersOpacity,
                layer.opacity,
            ) {
                self.edit_localized(MessageId::DevelopErrorLayerOpacity, |session| {
                    set_layer_opacity(session, id, opacity)
                });
            }
            ui.horizontal(|ui| {
                ui.label(localization.text(MessageId::DevelopLayersBlendMode));
                let blend_text = |mode: BlendMode| {
                    let args = MessageArgs::new().with("mode", blend_mode_key(mode));
                    localization.format(MessageId::DevelopBlendModeName, &args)
                };
                if let Some(mode) =
                    choice(ui, "blend_mode", layer.blend_mode, &BLEND_MODES, blend_text)
                {
                    self.edit_localized(MessageId::DevelopErrorLayerBlendMode, |session| {
                        set_layer_blend_mode(session, id, mode)
                    });
                }
            });

            ui.separator();
            self.ui_mask_section(ui, id, layer.mask.as_ref());
            return true;
        }

        match &layer.layer_type {
            LayerType::Adjustments(adjustments) => {
                let mut adjustments = adjustments.clone();
                let values = (&mut adjustments, &Adjustments::default());
                let tool = &mut self.mask_tools.tool;
                let kinds = tab.layer_adjustments(&layer);
                if self.adjustment_tools.ui_localized(
                    ui,
                    &localization,
                    Some(id),
                    &kinds,
                    values,
                    tool,
                ) {
                    self.edit_localized(MessageId::DevelopErrorLayerAdjustments, |session| {
                        set_layer_adjustments(session, id, adjustments)
                    });
                }
            }
            LayerType::Effect(effect) => self.ui_effect_settings(ui, id, effect),
            LayerType::Group { layers } => {
                let args = MessageArgs::new().with("count", layers.len());
                ui.label(localization.format(MessageId::DevelopLayersGroupCount, &args));
                if ui
                    .small_button(localization.text(MessageId::DevelopLayersActionUngroup))
                    .clicked()
                {
                    self.select_layers(vec![id]);
                    self.ungroup_selected_layers();
                }
            }
        }
        true
    }

    /// The background has no mask, so offer layers that have one.
    pub(crate) fn ui_background_mask(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.add_space(8.0);
        ui.label(localization.text(MessageId::DevelopLayersAddFor));
        ui.horizontal_wrapped(|ui| {
            for (tool, key) in AREA_TOOLS {
                if ui.button(area_name(&localization, key)).clicked() {
                    self.choose_tool(tool);
                }
            }
            if ui.button(area_name(&localization, "sky")).clicked() {
                self.select_sky(ui.ctx());
            }
            ui.menu_button(localization.text(MessageId::DevelopPeopleName), |ui| {
                self.ui_people_menu(ui)
            });
        });
    }

    /// Render the mask of a layer, or just the button to add one.
    fn ui_mask_section(&mut self, ui: &mut egui::Ui, layer: LayerId, mask: Option<&Mask>) {
        let localization = self.localization.clone();
        ui.horizontal(|ui| {
            ui.menu_button(
                localization.text(MessageId::DevelopLayersAddAreaMenu),
                |ui| {
                    for (tool, key) in AREA_TOOLS {
                        if ui.button(area_name(&localization, key)).clicked() {
                            self.choose_tool(tool);
                        }
                    }
                    if ui.button(area_name(&localization, "sky")).clicked() {
                        self.select_sky(ui.ctx());
                    }
                    ui.menu_button(localization.text(MessageId::DevelopPeopleName), |ui| {
                        self.ui_people_menu(ui)
                    });
                },
            )
            .response
            .on_hover_text(localization.text(MessageId::DevelopLayersAddAreaHint));
            if mask.is_some() {
                let shortcuts = &self.settings.shortcuts;
                let hint = shortcuts.localized_hint(
                    &localization,
                    MessageId::DevelopLayersShowMaskHint,
                    ShortcutAction::ToggleMaskOverlay,
                );
                ui.toggle_value(
                    &mut self.mask_tools.show_mask,
                    localization.text(MessageId::DevelopLayersShowMask),
                )
                .on_hover_text(hint);
            }
        });

        let Some(mask) = mask else {
            ui.weak(localization.text(MessageId::DevelopLayersWholePhotoMaskNote));
            return;
        };

        ui.add_space(4.0);
        for (index, component) in mask.components.iter().enumerate() {
            ui.horizontal(|ui| {
                let is_edited = self.mask_tools.component == index;
                if ui
                    .selectable_label(
                        is_edited,
                        shape_display_name(&localization, &component.shape),
                    )
                    .on_hover_text(localization.text(MessageId::DevelopLayersEditMaskHint))
                    .clicked()
                {
                    self.mask_tools.select(index);
                }
                // Several of them only differ in their colors.
                if let MaskShape::ColorBrush { colors, .. } = &component.shape
                    && let Some(color) = colors.first()
                {
                    show_swatch(ui, *color, egui::Sense::hover());
                }
                let combine = component.combine;
                let modes = [
                    MaskCombine::Add,
                    MaskCombine::Subtract,
                    MaskCombine::Intersect,
                ];
                let combine_text = |mode: MaskCombine| {
                    let args = MessageArgs::new().with("combine", combine_key(mode));
                    localization.format(MessageId::DevelopMaskCombineName, &args)
                };
                if let Some(mode) = choice(ui, ("combine", index), combine, &modes, combine_text) {
                    self.edit_localized(MessageId::DevelopErrorMaskCombine, |session| {
                        set_mask_component_combine(session, layer, index, mode)
                    });
                }
                if ui
                    .small_button("✕")
                    .on_hover_text(localization.text(MessageId::DevelopLayersRemoveHint))
                    .clicked()
                {
                    self.edit_localized(MessageId::DevelopErrorMaskRemove, |session| {
                        remove_mask_component(session, layer, index)
                    });
                    self.mask_tools.select(0);
                }
            });
        }
        if let Some(component) = mask.components.get(self.mask_tools.component) {
            ui.indent("shape", |ui| {
                self.ui_mask_shape(ui, layer, &component.shape);
            });
        }

        ui.add_space(4.0);
        if let Some(feather) = slider_localized(
            ui,
            &localization,
            MessageId::DevelopLayersFeather,
            mask.feather,
        ) {
            self.edit_localized(MessageId::DevelopErrorMaskFeather, |session| {
                set_mask_feather(session, layer, feather)
            });
        }
        if mask.has_ranges() {
            let smoothness = ui.scope(|ui| {
                slider_localized(
                    ui,
                    &localization,
                    MessageId::DevelopLayersEdgeSmoothness,
                    mask.edge_smoothness,
                )
            });
            smoothness
                .response
                .on_hover_text(localization.text(MessageId::DevelopLayersEdgeSmoothnessHint));
            if let Some(smoothness) = smoothness.inner {
                self.edit_localized(MessageId::DevelopErrorMaskEdgeSmoothness, |session| {
                    set_mask_edge_smoothness(session, layer, smoothness)
                });
            }
        }
        if let Some(density) = slider_localized(
            ui,
            &localization,
            MessageId::DevelopLayersDensity,
            mask.density,
        ) {
            self.edit_localized(MessageId::DevelopErrorMaskDensity, |session| {
                set_mask_density(session, layer, density)
            });
        }
        let mut inverted = mask.inverted;
        if ui
            .toggle(
                &mut inverted,
                localization.text(MessageId::DevelopLayersInvert),
            )
            .changed()
        {
            self.edit_localized(MessageId::DevelopErrorMaskInvert, |session| {
                set_mask_inverted(session, layer, inverted)
            });
        }
    }

    /// Render the settings of the edited mask component.
    fn ui_mask_shape(&mut self, ui: &mut egui::Ui, layer: LayerId, shape: &MaskShape) {
        let localization = self.localization.clone();
        match shape {
            MaskShape::LinearGradient { .. } => {
                ui.weak(localization.text(MessageId::DevelopLayersLinearGradientNote));
            }
            MaskShape::RadialGradient { .. } => {
                ui.weak(localization.text(MessageId::DevelopLayersRadialGradientNote));
            }
            MaskShape::LuminanceRange {
                min,
                max,
                smoothness,
            } => {
                let changed = [
                    slider_localized(ui, &localization, MessageId::DevelopLayersDarkest, *min),
                    slider_localized(ui, &localization, MessageId::DevelopLayersBrightest, *max),
                    slider_localized(
                        ui,
                        &localization,
                        MessageId::DevelopLayersSmoothness,
                        *smoothness,
                    ),
                ];
                let is_picking = self.mask_tools.tool == CanvasTool::PickLuminance;
                if ui
                    .selectable_label(
                        is_picking,
                        localization.text(MessageId::DevelopLayersPickFromPhoto),
                    )
                    .on_hover_text(localization.text(MessageId::DevelopLayersPickLuminanceHint))
                    .clicked()
                {
                    self.mask_tools.tool = if is_picking {
                        CanvasTool::None
                    } else {
                        CanvasTool::PickLuminance
                    };
                }
                if changed.iter().any(Option::is_some) {
                    // The slider that moved pushes the other one along.
                    let min = changed[0].unwrap_or(changed[1].map_or(*min, |max| min.min(max)));
                    let shape = MaskShape::LuminanceRange {
                        min,
                        max: changed[1].unwrap_or(*max).max(min),
                        smoothness: changed[2].unwrap_or(*smoothness),
                    };
                    let index = self.mask_tools.component;
                    self.edit_localized(MessageId::DevelopErrorMaskChange, |session| {
                        set_mask_component_shape(session, layer, index, shape)
                    });
                }
            }
            MaskShape::Subject { .. } => {
                ui.weak(localization.text(MessageId::DevelopLayersSubjectNote));
            }
            MaskShape::People { parts, people, .. } => {
                self.ui_people_mask(ui, layer, (parts, people));
            }
            MaskShape::Sky { .. } => {
                ui.weak(localization.text(MessageId::DevelopLayersSkyNote));
            }
            MaskShape::ColorRange { .. } => self.ui_color_range(ui, layer, shape),
            MaskShape::HueRange { .. } => self.ui_hue_range(ui, layer, shape),
            MaskShape::Brush { .. }
            | MaskShape::EdgeBrush { .. }
            | MaskShape::ColorBrush { .. } => self.ui_brush(ui, layer, shape),
            MaskShape::AiSubject { .. } | MaskShape::AiSky { .. } => {}
        }
    }

    /// Render the settings of a painted mask.
    fn ui_brush(&mut self, ui: &mut egui::Ui, layer: LayerId, shape: &MaskShape) {
        let localization = self.localization.clone();
        let is_painting = self.mask_tools.tool == CanvasTool::Brush;
        if is_painting && !self.is_dodging() {
            self.ui_brush_type(ui, BrushKind::of(shape));
        }
        ui.horizontal(|ui| {
            for (name, help, erase) in [
                (
                    localization.text(MessageId::DevelopLayersBrushPaint),
                    localization.text(MessageId::DevelopLayersBrushPaintHint),
                    false,
                ),
                (
                    localization.text(MessageId::DevelopLayersBrushErase),
                    localization.text(MessageId::DevelopLayersBrushEraseHint),
                    true,
                ),
            ] {
                let is_active = is_painting && self.mask_tools.erase == erase;
                if ui
                    .selectable_label(is_active, name)
                    .on_hover_text(help)
                    .clicked()
                {
                    self.mask_tools.erase = erase;
                    self.mask_tools.tool = if is_active {
                        CanvasTool::None
                    } else {
                        CanvasTool::Brush
                    };
                }
            }
            if ui
                .small_button(localization.text(MessageId::DevelopLayersBrushClear))
                .clicked()
            {
                let index = self.mask_tools.component;
                self.edit_localized(MessageId::DevelopErrorMaskClearStrokes, |session| {
                    clear_brush_strokes(session, layer, index)
                });
                if self.mask_tools.tool == CanvasTool::PickBrushColor {
                    // The colors are gone, too.
                    self.mask_tools.tool = CanvasTool::Brush;
                }
            }
        });
        if let Some(settings) = EdgeSettings::of(shape) {
            self.ui_edge_settings(ui, layer, settings);
        }
        self.mask_tools.similarity =
            SimilaritySettings::of(shape).unwrap_or(self.mask_tools.similarity);
        if matches!(shape, MaskShape::ColorBrush { .. }) {
            self.ui_color_range(ui, layer, shape);
        }
        // The settings for dodging and burning are at the top.
        if is_painting && !self.is_dodging() {
            self.ui_brush_settings(ui);
        }
    }

    fn ui_brush_type(&mut self, ui: &mut egui::Ui, current: Option<BrushKind>) {
        let localization = self.localization.clone();
        ui.horizontal_wrapped(|ui| {
            for (name, help, value) in [
                (
                    MessageId::DevelopLayersBrushRound,
                    MessageId::DevelopLayersBrushRoundHint,
                    BrushKind::Round,
                ),
                (
                    MessageId::DevelopLayersBrushEdgeAware,
                    MessageId::DevelopLayersBrushEdgeAwareHint,
                    BrushKind::EdgeAware,
                ),
                (
                    MessageId::DevelopLayersBrushSimilarity,
                    MessageId::DevelopLayersBrushSimilarityHint,
                    BrushKind::Similarity,
                ),
            ] {
                let button = ui
                    .selectable_label(current == Some(value), localization.text(name))
                    .on_hover_text(localization.text(help));
                if button.clicked() && current != Some(value) {
                    self.choose_brush(value);
                }
            }
        });
    }

    /// Render how strokes end at edges. This changes what is painted already, too.
    fn ui_edge_settings(&mut self, ui: &mut egui::Ui, layer: LayerId, settings: EdgeSettings) {
        let localization = self.localization.clone();
        let mut slider = |name, help, value| {
            let slider = ui.scope(|ui| slider_localized(ui, &localization, name, value));
            slider.response.on_hover_text(localization.text(help));
            slider.inner.unwrap_or(value)
        };
        let changed = EdgeSettings {
            strength: slider(
                MessageId::DevelopLayersBrushEdgeStrength,
                MessageId::DevelopLayersBrushEdgeStrengthHint,
                settings.strength,
            ),
            softness: slider(
                MessageId::DevelopLayersBrushEdgeSoftness,
                MessageId::DevelopLayersBrushEdgeSoftnessHint,
                settings.softness,
            ),
        };
        if changed != settings {
            let index = self.mask_tools.component;
            self.mask_tools.edge = changed;
            self.edit_localized(MessageId::DevelopErrorMaskChange, |session| {
                set_edge_settings(session, layer, index, changed)
            });
        }
    }

    pub(crate) fn ui_brush_settings(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let brush = &mut self.mask_tools.brush;
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::DevelopLayersBrushSize));
            let range = BrushSettings::SIZE_RANGE;
            ui.add(egui::Slider::new(&mut brush.size, range).step_by(0.01));
        });
        if let Some(hardness) = slider_localized(
            ui,
            &localization,
            MessageId::DevelopLayersBrushHardness,
            brush.hardness,
        ) {
            brush.hardness = hardness;
        }
        if let Some(strength) = slider_localized(
            ui,
            &localization,
            MessageId::DevelopLayersBrushStrength,
            brush.strength,
        ) {
            brush.strength = strength;
        }
        if crate::pen::was_pressure_seen(ui.ctx()) {
            ui.horizontal(|ui| {
                ui.label(localization.text(MessageId::DevelopLayersPenPressure));
                crate::pen::settings::ui_pressure_use(
                    ui,
                    &mut self.settings.pen.pressure,
                    &localization,
                );
            });
        }
        ui.weak(localization.text(MessageId::DevelopLayersBrushNote));
    }
}

/// A slider from 0 to 1 whose label comes from the active catalog. Returns
/// the new value if the user changed it.
pub(crate) fn slider_localized(
    ui: &mut egui::Ui,
    localization: &Localizer,
    id: MessageId,
    value: f32,
) -> Option<f32> {
    let name = localization.text(id);
    let mut value = value;
    ui.horizontal(|ui| {
        let size = egui::vec2(LABEL_WIDTH, ui.spacing().interact_size.y);
        let layout = egui::Layout::left_to_right(egui::Align::Center);
        ui.allocate_ui_with_layout(size, layout, |ui| {
            ui.set_min_width(LABEL_WIDTH);
            ui.label(name.as_str());
        });
        let is_changed = rail(ui, &mut value, 0.0..=1.0, 0.01, |value| {
            format!("{value:.2}")
        });
        is_changed.then_some(value)
    })
    .inner
}

/// A dropdown list. Returns the new value if the user chose another one.
/// `text` formats each value for the active catalog; the combo identity uses
/// the stable `id` salt, never the display text.
fn choice<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    current: T,
    values: &[T],
    text: impl Fn(T) -> String,
) -> Option<T> {
    let mut chosen = current;
    egui::ComboBox::from_id_salt(id)
        .selected_text(text(current))
        .show_ui(ui, |ui| {
            for value in values {
                ui.selectable_value(&mut chosen, *value, text(*value));
            }
        });
    (chosen != current).then_some(chosen)
}

pub fn shape_name(shape: &MaskShape) -> &'static str {
    match shape {
        MaskShape::LinearGradient { .. } => "Linear gradient",
        MaskShape::RadialGradient { .. } => "Radial gradient",
        MaskShape::LuminanceRange { .. } => "Brightness range",
        MaskShape::ColorRange { .. } => "Color range",
        MaskShape::HueRange { .. } => "Color wheel",
        MaskShape::Brush { .. } => "Brush",
        MaskShape::EdgeBrush { .. } => "Edge-aware brush",
        MaskShape::ColorBrush { .. } => "Similarity brush",
        MaskShape::Subject { .. } => "Subject",
        MaskShape::People { parts, .. } => parts_name(parts),
        MaskShape::Sky { .. } => "Sky",
        MaskShape::AiSubject { .. } => "AI Subject",
        MaskShape::AiSky { .. } => "AI Sky",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::service_error_message;
    use crate::localization::{StatusMessage, TECHNICAL_DETAILS};

    #[test]
    fn test_selecting_layers() {
        let group = Layer::group("Group", vec![Layer::exposure(0.0), Layer::exposure(0.0)]);
        let layers = [Layer::exposure(0.0), group, Layer::exposure(0.0)];
        let [bottom, group, top] = [0, 1, 2].map(|i| layers[i].id);
        let [lower, upper] = [0, 1].map(|i| layers[1].children()[i].id);
        let collapsed = HashSet::from([group]);
        assert_eq!(shown_order(&layers, &collapsed), [top, group, bottom]);
        let order = shown_order(&layers, &HashSet::new());
        assert_eq!(order, [top, group, upper, lower, bottom]);

        let mut selection = LayerSelection::default();
        selection.click(lower, false, true, &order); // nothing to extend yet
        assert_eq!(selection.layers, [lower]);
        selection.click(group, false, true, &order);
        assert_eq!(selection.layers, [upper, lower, group]);
        selection.click(top, true, false, &order);
        assert_eq!(selection.primary(), Some(top));
        // Removing the last one shows the settings of the one before.
        selection.click(top, true, false, &order);
        assert_eq!(selection.primary(), Some(group));
        selection.click(bottom, false, false, &order);
        assert_eq!(selection.layers, [bottom]);
    }

    #[test]
    fn shape_display_matches_the_stored_functional_names() {
        let localization = Localizer::bootstrap();
        let shapes = [
            MaskShape::LinearGradient {
                start: [0.0; 2],
                end: [1.0; 2],
            },
            MaskShape::RadialGradient {
                center: [0.5; 2],
                radius: [0.5; 2],
                rotation_degrees: 0.0,
            },
            MaskShape::LuminanceRange {
                min: 0.2,
                max: 0.8,
                smoothness: 0.1,
            },
            MaskShape::ColorRange {
                colors: vec![[1.0, 0.0, 0.0]],
                tolerance: 0.2,
                smoothness: 0.2,
            },
            MaskShape::HueRange {
                hue: 120.0,
                width: 30.0,
                saturation: [0.0, 1.0],
                smoothness: 0.1,
            },
            MaskShape::Brush {
                strokes: Vec::new(),
            },
            EdgeSettings::default().shape(),
            SimilaritySettings::default().shape(),
            MaskShape::AiSubject {
                model: "m".to_string(),
                confidence_threshold: 0.5,
            },
            MaskShape::AiSky {
                model: "m".to_string(),
            },
        ];
        for shape in shapes {
            assert_eq!(
                shape_display_name(&localization, &shape),
                shape_name(&shape),
                "{shape:?}"
            );
        }
        // Every select branch is byte-identical to the previous literal.
        for (key, expected) in [
            ("linear-gradient", "Linear gradient"),
            ("radial-gradient", "Radial gradient"),
            ("brightness-range", "Brightness range"),
            ("color-range", "Color range"),
            ("color-wheel", "Color wheel"),
            ("brush", "Brush"),
            ("subject", "Subject"),
            ("sky", "Sky"),
            ("ai-subject", "AI Subject"),
            ("ai-sky", "AI Sky"),
        ] {
            assert_eq!(area_name(&localization, key), expected, "{key}");
        }
        // The people branch takes the display name of its parts.
        let args = MessageArgs::new()
            .with("shape", "people")
            .with("parts", "Hair");
        assert_eq!(
            localization.format(MessageId::DevelopMaskShapeName, &args),
            "Hair"
        );
    }

    #[test]
    fn area_tool_names_match_the_previous_literals() {
        let localization = Localizer::bootstrap();
        let expected = [
            "Brush",
            "Linear gradient",
            "Radial gradient",
            "Brightness range",
            "Color range",
            "Color wheel",
            "Subject",
        ];
        for ((_, key), expected) in AREA_TOOLS.iter().zip(expected) {
            assert_eq!(area_name(&localization, key), expected, "{key}");
        }
    }

    #[test]
    fn blend_mode_display_matches_the_previous_debug_text() {
        let localization = Localizer::bootstrap();
        for mode in BLEND_MODES {
            let args = MessageArgs::new().with("mode", blend_mode_key(mode));
            assert_eq!(
                localization.format(MessageId::DevelopBlendModeName, &args),
                format!("{mode:?}"),
                "{mode:?}"
            );
        }
    }

    #[test]
    fn combine_display_matches_the_previous_debug_text() {
        let localization = Localizer::bootstrap();
        for combine in [
            MaskCombine::Add,
            MaskCombine::Subtract,
            MaskCombine::Intersect,
        ] {
            let args = MessageArgs::new().with("combine", combine_key(combine));
            assert_eq!(
                localization.format(MessageId::DevelopMaskCombineName, &args),
                format!("{combine:?}"),
                "{combine:?}"
            );
        }
    }

    #[test]
    fn exact_english_for_the_layer_statuses() {
        let localization = Localizer::bootstrap();
        let count = |id: MessageId, count: usize| {
            let args = MessageArgs::new().with("count", count);
            localization.format(id, &args)
        };
        assert_eq!(
            count(MessageId::DevelopStatusLayersDeleted, 1),
            "Deleted 1 layer"
        );
        assert_eq!(
            count(MessageId::DevelopStatusLayersDeleted, 3),
            "Deleted 3 layers"
        );
        assert_eq!(
            count(MessageId::DevelopStatusLayersDuplicated, 1),
            "Duplicated 1 layer"
        );
        assert_eq!(
            count(MessageId::DevelopStatusLayersDuplicated, 2),
            "Duplicated 2 layers"
        );
        assert_eq!(
            count(MessageId::DevelopStatusLayersGrouped, 1),
            "Grouped 1 layer"
        );
        assert_eq!(
            count(MessageId::DevelopStatusLayersGrouped, 4),
            "Grouped 4 layers"
        );
        assert_eq!(
            count(MessageId::DevelopLayersGroupCount, 1),
            "Group with 1 layer"
        );
        assert_eq!(
            count(MessageId::DevelopLayersGroupCount, 3),
            "Group with 3 layers"
        );
        assert_eq!(
            localization.text(MessageId::DevelopStatusGroupDissolved),
            "Group dissolved"
        );
        // The raw layer name stays verbatim in its argument.
        let args = MessageArgs::new().with("name", "My Layer");
        assert_eq!(
            localization.format(MessageId::DevelopStatusLayerAdded, &args),
            "Added layer: My Layer"
        );
    }

    #[test]
    fn exact_english_for_the_kinds_of_brushes() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopLayersBrushRound, "Round"),
            (
                MessageId::DevelopLayersBrushRoundHint,
                "Paint everything below the brush",
            ),
            (MessageId::DevelopLayersBrushEdgeAware, "Edge-aware"),
            (
                MessageId::DevelopLayersBrushEdgeAwareHint,
                "Stop at edges, such as a roof against the sky. Start a stroke with the cross on what you want to select.",
            ),
            (MessageId::DevelopLayersBrushSimilarity, "Similarity"),
            (
                MessageId::DevelopLayersBrushSimilarityHint,
                "Select only similar colors below the brush, such as a red jacket. Start a stroke with the cross on the color to select.",
            ),
            (MessageId::DevelopLayersBrushEdgeStrength, "Edge strength"),
            (
                MessageId::DevelopLayersBrushEdgeStrengthHint,
                "How strong an edge must be to stop the brush. Lower it if the brush paints across an edge, and raise it if the brush stops too early.",
            ),
            (MessageId::DevelopLayersBrushEdgeSoftness, "Edge softness"),
            (
                MessageId::DevelopLayersBrushEdgeSoftnessHint,
                "How gradually the mask ends at edges",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }

    #[test]
    fn exact_english_for_the_layer_hints() {
        let localization = Localizer::bootstrap();
        // The newline and the raw modifier stay byte-identical.
        let args = MessageArgs::new().with("modifiers", "Ctrl");
        assert_eq!(
            localization.format(MessageId::DevelopLayersNameHint, &args),
            "Double-click to rename, right-click for more.\nCtrl+click and Shift+click select several layers."
        );
        let collapsed = MessageArgs::new().with("collapsed-kind", "collapsed");
        assert_eq!(
            localization.format(MessageId::DevelopLayersGroupVisibilityHint, &collapsed),
            "Show the layers in this group"
        );
        let expanded = MessageArgs::new().with("collapsed-kind", "expanded");
        assert_eq!(
            localization.format(MessageId::DevelopLayersGroupVisibilityHint, &expanded),
            "Hide the layers in this group"
        );
        for (id, expected) in [
            (MessageId::DevelopLayersAddMenu, "+ Layer"),
            (
                MessageId::DevelopLayersAddQuestion,
                "Which area should it change?",
            ),
            (MessageId::DevelopLayersWholePhoto, "Whole photo"),
            (
                MessageId::DevelopLayersAddMenuHint,
                "Add a layer with all adjustments, for the whole photo or a part of it",
            ),
            (MessageId::DevelopLayersActionGroup, "Group"),
            (MessageId::DevelopLayersActionDuplicate, "Duplicate"),
            (MessageId::DevelopLayersActionUngroup, "Ungroup"),
            (MessageId::DevelopLayersSaveAsTemplate, "Save as template…"),
            (
                MessageId::DevelopLayersGroupHint,
                "Group the selected layers",
            ),
            (
                MessageId::DevelopLayersDuplicateHint,
                "Duplicate the selected layers",
            ),
            (
                MessageId::DevelopLayersDeleteHint,
                "Delete the selected layers",
            ),
            (
                MessageId::DevelopLayersSelectFirstHint,
                "Select a layer first",
            ),
            (MessageId::DevelopLayersNodesToggle, "Nodes"),
            (
                MessageId::DevelopLayersNodesToggleHint,
                "Show the layers and masks as connected nodes, to move masks between layers",
            ),
            (
                MessageId::DevelopLayersBackgroundHint,
                "Adjust the whole photo",
            ),
            (MessageId::DevelopLayersShowHide, "Show or hide"),
            (MessageId::DevelopLayersColorTagHint, "Change color"),
            (MessageId::DevelopLayersMoveDownHint, "Move down"),
            (MessageId::DevelopLayersMoveUpHint, "Move up"),
            (MessageId::DevelopLayersOpacity, "Opacity"),
            (MessageId::DevelopLayersBlendMode, "Blend mode"),
            (MessageId::DevelopLayersAddFor, "Add a layer for"),
            (MessageId::DevelopLayersAddAreaMenu, "+ Area"),
            (
                MessageId::DevelopLayersAddAreaHint,
                "Add an area to the mask of this layer",
            ),
            (MessageId::DevelopLayersShowMask, "Show mask"),
            (
                MessageId::DevelopLayersShowMaskHint,
                "Color the masked area red. Layers without any changes always show it",
            ),
            (
                MessageId::DevelopLayersWholePhotoMaskNote,
                "The layer changes the whole photo.",
            ),
            (MessageId::DevelopLayersEditMaskHint, "Edit this mask"),
            (MessageId::DevelopLayersRemoveHint, "Remove"),
            (MessageId::DevelopLayersFeather, "Feather"),
            (MessageId::DevelopLayersEdgeSmoothness, "Edge smoothness"),
            (
                MessageId::DevelopLayersEdgeSmoothnessHint,
                "Ignore noise and fine texture in brightness and color ranges",
            ),
            (MessageId::DevelopLayersDensity, "Density"),
            (MessageId::DevelopLayersInvert, "Invert"),
            (
                MessageId::DevelopLayersLinearGradientNote,
                "Drag the handles on the photo. Full effect starts at green.",
            ),
            (
                MessageId::DevelopLayersRadialGradientNote,
                "Drag the handles on the photo: green moves, red resizes, blue rotates.",
            ),
            (MessageId::DevelopLayersBrushPaint, "Paint"),
            (MessageId::DevelopLayersBrushPaintHint, "Add to the mask"),
            (MessageId::DevelopLayersBrushErase, "Erase"),
            (
                MessageId::DevelopLayersBrushEraseHint,
                "Remove from the mask (or hold Alt while painting)",
            ),
            (MessageId::DevelopLayersBrushClear, "Clear"),
            (MessageId::DevelopLayersDarkest, "Darkest"),
            (MessageId::DevelopLayersBrightest, "Brightest"),
            (MessageId::DevelopLayersSmoothness, "Smoothness"),
            (MessageId::DevelopLayersPickFromPhoto, "Pick from photo"),
            (
                MessageId::DevelopLayersPickLuminanceHint,
                "Click on the photo to select its brightness there",
            ),
            (
                MessageId::DevelopLayersSubjectNote,
                "Selected by color. If something is missing, draw another box with the Subject tool, or paint with the brush.",
            ),
            (
                MessageId::DevelopLayersSkyNote,
                "If something is missing or too much, add a brush.",
            ),
            (MessageId::DevelopLayersBrushSize, "Size"),
            (MessageId::DevelopLayersBrushHardness, "Hardness"),
            (MessageId::DevelopLayersBrushStrength, "Strength"),
            (MessageId::DevelopLayersPenPressure, "Pen pressure"),
            (
                MessageId::DevelopLayersBrushNote,
                "Drag on the photo to paint. [ and ] change the size.",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }

    #[test]
    fn exact_english_for_the_layer_errors() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        for (id, expected) in [
            (
                MessageId::DevelopErrorLayersDelete,
                "Failed to delete layers: disk failure",
            ),
            (
                MessageId::DevelopErrorLayersDuplicate,
                "Failed to duplicate layers: disk failure",
            ),
            (
                MessageId::DevelopErrorLayersToggle,
                "Failed to toggle layers: disk failure",
            ),
            (
                MessageId::DevelopErrorLayersGroup,
                "Failed to group layers: disk failure",
            ),
            (
                MessageId::DevelopErrorLayersUngroup,
                "Failed to ungroup: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerToggle,
                "Failed to toggle layer: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerMove,
                "Failed to move layer: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerColorTag,
                "Failed to set color tag: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerThumbnail,
                "Failed to render layer thumbnail: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerRename,
                "Failed to rename layer: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerOpacity,
                "Failed to set opacity: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerBlendMode,
                "Failed to set blend mode: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerAdjustments,
                "Failed to change adjustments: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskCombine,
                "Failed to set combine mode: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskRemove,
                "Failed to remove mask: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskFeather,
                "Failed to set feather: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskEdgeSmoothness,
                "Failed to set edge smoothness: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskDensity,
                "Failed to set density: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskInvert,
                "Failed to invert mask: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskChange,
                "Failed to change mask: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskClearStrokes,
                "Failed to clear strokes: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskAdd,
                "Failed to add mask: disk failure",
            ),
            (
                MessageId::DevelopErrorLayerAdd,
                "Failed to add layer: disk failure",
            ),
            (
                MessageId::DevelopErrorRangeColorPick,
                "Failed to pick a range color: disk failure",
            ),
            (
                MessageId::DevelopErrorNothingSelected,
                "Nothing selected: disk failure",
            ),
            (
                MessageId::DevelopErrorNothingChanged,
                "Nothing changed: disk failure",
            ),
            (
                MessageId::DevelopErrorMaskMove,
                "Failed to move the mask: disk failure",
            ),
        ] {
            assert_eq!(localization.format(id, &args), expected, "{id:?}");
        }
    }

    #[test]
    fn structured_errors_map_and_keep_their_fallback() {
        // NoPeople is now mapped to its shared message, byte-identical to the
        // previous raw Display output.
        let (id, args) =
            service_error_message(MessageId::DevelopErrorMaskChange, &ServiceError::NoPeople);
        assert_eq!(id, MessageId::ErrorNoPeople);
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.format(id, &args.as_args()),
            "This was not found in the photo. People have to be big enough and visible"
        );
        // A deferred variant keeps the operation's registered wrapper with the
        // raw diagnostic as technical details, byte-identical to the old
        // context text.
        let deferred = ServiceError::Template(lumenark_core::CoreError::InvalidComment(
            "bad comment".into(),
        ));
        let (id, args) = service_error_message(MessageId::DevelopErrorMaskChange, &deferred);
        assert_eq!(id, MessageId::DevelopErrorMaskChange);
        assert_eq!(
            localization.format(id, &args.as_args()),
            format!("Failed to change mask: {}", deferred)
        );
        // A mapped structured error keeps its shared mapping.
        let (id, _) = service_error_message(
            MessageId::DevelopErrorMaskChange,
            &ServiceError::PhotoMissing,
        );
        assert_eq!(id, MessageId::ErrorPhotoMissing);
    }

    #[test]
    fn the_layer_status_keeps_its_source_and_raw_arguments() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with("count", 2_usize);
        let mut status = StatusMessage::localized(
            &localization,
            MessageId::DevelopStatusLayersDeleted,
            &args,
            false,
        );
        assert_eq!(status.text(), "Deleted 2 layers");
        status.reload(&localization);
        assert_eq!(status.text(), "Deleted 2 layers");
        let args = MessageArgs::new().with("name", "My Layer");
        let status = StatusMessage::localized(
            &localization,
            MessageId::DevelopStatusLayerAdded,
            &args,
            false,
        );
        assert_eq!(status.text(), "Added layer: My Layer");
    }
}
