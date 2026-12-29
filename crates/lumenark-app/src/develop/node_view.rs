//! The layers of a photo as connected nodes, with masks that can be moved to other layers.

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Response, Sense, Stroke, StrokeKind,
    Ui, Vec2, pos2, vec2,
};
use lumenark_core::{BlendMode, EditGraph, Layer, LayerId, LayerType, Mask};
use lumenark_services::{move_layer_to, move_mask, set_layer_enabled};

use crate::app::{LumenarkApp, Module};
use crate::develop::layers_panel::{blend_mode_key, exposure_label, shape_display_name, tag_color};
use crate::develop::tabs::DevelopTab;
use crate::localization::{Localizer, MessageArgs, MessageId};

const NODE: Vec2 = vec2(150.0, 48.0);
/// Nodes that cannot be changed.
const END_NODE: Vec2 = vec2(90.0, 48.0);
const GAP: Vec2 = vec2(36.0, 34.0);
/// Space between a group and its layers.
const PADDING: f32 = 12.0;
const MARGIN: f32 = 16.0;

/// Where a layer is drawn. A group contains the areas of its layers.
struct PlacedLayer<'a> {
    layer: &'a Layer,
    rect: Rect,
    mask: Option<(&'a Mask, Rect)>,
    children: Vec<Self>,
}

/// What the user drags.
#[derive(Clone, Copy, PartialEq)]
enum Dragged {
    Layer(LayerId),
    MaskOf(LayerId),
}

enum NodeAction {
    SelectBackground,
    Select(LayerId),
    ShowMask(LayerId),
    Toggle(LayerId, bool),
    MoveLayer(LayerId, LayerId),
    MoveMask(LayerId, LayerId),
}

impl<'a> PlacedLayer<'a> {
    fn new(layer: &'a Layer, position: Pos2) -> Self {
        let mut size = NODE;
        let mut children = Vec::new();
        if !layer.children().is_empty() {
            children = place(layer.children(), position + vec2(PADDING, NODE.y));
            let bounds = bounds(&children);
            size.x = bounds.width() + 2.0 * PADDING;
            size.y = NODE.y + bounds.height() + PADDING;
        }
        let rect = Rect::from_min_size(position, size);
        let mask = layer.mask.as_ref().map(|mask| {
            let position = pos2(rect.center().x - NODE.x / 2.0, rect.bottom() + GAP.y);
            (mask, Rect::from_min_size(position, NODE))
        });
        Self {
            layer,
            rect,
            mask,
            children,
        }
    }

    /// Where the photo enters and leaves the layer.
    fn input(&self) -> Pos2 {
        pos2(self.rect.left(), self.rect.top() + NODE.y / 2.0)
    }

    fn output(&self) -> Pos2 {
        pos2(self.rect.right(), self.rect.top() + NODE.y / 2.0)
    }

    /// The innermost layer at a position. Its mask belongs to it.
    fn find(&self, position: Pos2) -> Option<LayerId> {
        let inside = self.children.iter().find_map(|child| child.find(position));
        let is_here = self.rect.contains(position)
            || self.mask.is_some_and(|(_, rect)| rect.contains(position));
        inside.or(is_here.then_some(self.layer.id))
    }
}

/// Place layers from left to right, the lowest one first.
fn place(layers: &[Layer], mut position: Pos2) -> Vec<PlacedLayer<'_>> {
    let mut placed = Vec::new();
    for layer in layers {
        let layer = PlacedLayer::new(layer, position);
        position.x = layer.rect.right() + GAP.x;
        placed.push(layer);
    }
    placed
}

/// The area of layers with their masks.
fn bounds(layers: &[PlacedLayer]) -> Rect {
    layers.iter().fold(Rect::NOTHING, |area, layer| {
        let mask = layer.mask.map_or(layer.rect, |(_, rect)| rect);
        area.union(layer.rect).union(mask)
    })
}

/// Opacity, blend mode, and exposure if they are special. Each part is a
/// complete message or a raw value; the summary wrappers join the parts in
/// the catalog, so translations reorder them instead of assembling
/// fragments in Rust.
fn summary(localization: &Localizer, layer: &Layer) -> String {
    let mut parts = Vec::new();
    match &layer.layer_type {
        LayerType::Group { layers } => {
            let args = MessageArgs::new().with("count", layers.len());
            parts.push(localization.format(MessageId::DevelopNodesLayerCount, &args));
        }
        LayerType::Adjustments(adjustments) => {
            // The exposure readout is a raw numeric value and stays verbatim.
            parts.push(exposure_label(adjustments.light.exposure));
        }
        // The effect name is a raw stored value and stays verbatim.
        LayerType::Effect(effect) => parts.push(effect.name.clone()),
    }
    if layer.opacity < 1.0 {
        // The opacity readout is a raw numeric value and stays verbatim.
        parts.push(format!("{:.0}%", layer.opacity * 100.0));
    }
    if layer.blend_mode != BlendMode::Normal {
        let args = MessageArgs::new().with("mode", blend_mode_key(layer.blend_mode));
        parts.push(localization.format(MessageId::DevelopBlendModeName, &args));
    }
    parts.retain(|part| !part.is_empty());
    match parts.as_slice() {
        [] => String::new(),
        [only] => only.clone(),
        [first, second] => {
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("second", second.as_str());
            localization.format(MessageId::DevelopNodesSummaryTwo, &args)
        }
        [first, second, third] => {
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("second", second.as_str())
                .with("third", third.as_str());
            localization.format(MessageId::DevelopNodesSummaryThree, &args)
        }
        // Unreachable: a layer has at most three summary parts by
        // construction. Keep every value visible rather than panic.
        _ => parts.join(" · "),
    }
}

fn mask_summary(localization: &Localizer, mask: &Mask) -> String {
    match mask.components.as_slice() {
        [] => localization.text(MessageId::DevelopNodesMaskEmpty),
        [only] => shape_display_name(localization, &only.shape),
        [first, others @ ..] => {
            // The shape name is a complete message in a named argument; the
            // count is numeric, so translations control the order.
            let shape = shape_display_name(localization, &first.shape);
            let args = MessageArgs::new()
                .with("shape", shape.as_str())
                .with("count", others.len());
            localization.format(MessageId::DevelopNodesMaskSummary, &args)
        }
    }
}

/// How a node looks.
struct Look {
    is_selected: bool,
    is_target: bool,
    is_dim: bool,
    /// Contains other nodes, which have to stand out.
    is_frame: bool,
    tag: Option<Color32>,
}

fn paint_node(ui: &Ui, rect: Rect, title: &str, text: &str, right_space: f32, look: &Look) {
    let visuals = ui.visuals();
    let stroke = if look.is_target {
        Stroke::new(3.0, visuals.selection.bg_fill)
    } else if look.is_selected {
        Stroke::new(2.0, visuals.selection.bg_fill)
    } else {
        Stroke::new(1.0, visuals.weak_text_color().gamma_multiply(0.5))
    };
    let painter = ui.painter();
    let corners = CornerRadius::same(6);
    let fill = if look.is_frame {
        visuals.faint_bg_color
    } else {
        visuals.widgets.inactive.weak_bg_fill
    };
    painter.rect(rect, corners, fill, stroke, StrokeKind::Inside);
    if let Some(color) = look.tag {
        let area = rect.shrink2(vec2(0.0, 8.0)).with_max_x(rect.left() + 4.0);
        painter.rect_filled(area, 2.0, color);
    }
    let color = if look.is_dim {
        visuals.weak_text_color()
    } else {
        visuals.text_color()
    };
    let left = rect.left() + 10.0;
    // Names can be longer than the node.
    let area = Rect::from_min_max(rect.min, rect.max - vec2(right_space, 0.0));
    let painter = painter.with_clip_rect(area.intersect(ui.clip_rect()));
    let (title_y, text_y) = (rect.top() + 16.0, rect.top() + 34.0);
    let middle = Align2::LEFT_CENTER;
    painter.text(
        pos2(left, title_y),
        middle,
        title,
        FontId::proportional(13.0),
        color,
    );
    let weak = visuals.weak_text_color();
    painter.text(
        pos2(left, text_y),
        middle,
        text,
        FontId::proportional(11.0),
        weak,
    );
}

/// The line on which the photo goes from one layer to the next one.
fn paint_line(ui: &Ui, from: Pos2, to: Pos2) {
    let color = ui.visuals().weak_text_color();
    ui.painter()
        .line_segment([from, to], Stroke::new(2.0, color));
}

/// The line from a mask to its layer.
fn paint_mask_wire(ui: &Ui, from: Pos2, to: Pos2) {
    let color = ui.visuals().selection.bg_fill;
    let bend = vec2(0.0, ((from.y - to.y).abs() / 2.0).max(12.0));
    let points = [from, from - bend, to + bend, to];
    let curve = egui::epaint::CubicBezierShape::from_points_stroke(
        points,
        false,
        Color32::TRANSPARENT,
        Stroke::new(2.0, color),
    );
    ui.painter().add(curve);
    ui.painter().circle_filled(from, 4.0, color);
    ui.painter().circle_filled(to, 4.0, color);
}

/// Render the nodes between which layers and masks are moved.
struct NodeView<'a> {
    app: &'a mut LumenarkApp,
    dragged: Option<Dragged>,
    /// The layer below the pointer while something is dragged.
    target: Option<LayerId>,
    /// All layers in the order of the stack.
    order: Vec<LayerId>,
    action: Option<NodeAction>,
}

impl NodeView<'_> {
    /// Render layers with the lines between them. `from` is where the photo comes from. Returns
    /// where it leaves the last one.
    fn ui_layers(&mut self, ui: &mut Ui, layers: &[PlacedLayer], mut from: Pos2) -> Pos2 {
        for layer in layers {
            paint_line(ui, from, layer.input());
            from = layer.output();
            self.ui_layer(ui, layer);
        }
        from
    }

    fn ui_layer(&mut self, ui: &mut Ui, placed: &PlacedLayer) {
        let localization = self.app.localization.clone();
        let layer = placed.layer;
        let id = layer.id;
        let node = ui.scope_id().with(("node", id));
        let response = ui.interact(placed.rect, node, Sense::click_and_drag());
        let look = Look {
            is_selected: self.app.selection.contains(id),
            is_target: self.target == Some(id),
            is_dim: !layer.enabled,
            is_frame: !placed.children.is_empty(),
            tag: tag_color(layer.color_tag),
        };
        // The layer name is a raw stored value and stays verbatim.
        paint_node(
            ui,
            placed.rect,
            &layer.name,
            &summary(&localization, layer),
            38.0,
            &look,
        );

        let eye = Rect::from_center_size(
            placed.rect.right_top() + vec2(-20.0, 16.0),
            vec2(20.0, 18.0),
        );
        let button = egui::Button::selectable(layer.enabled, if layer.enabled { "👁" } else { "–" });
        if ui
            .put(eye, button)
            .on_hover_text(localization.text(MessageId::DevelopLayersShowHide))
            .clicked()
        {
            self.action = Some(NodeAction::Toggle(id, !layer.enabled));
        }

        if response.drag_started() {
            egui::DragAndDrop::set_payload(ui.ctx(), Dragged::Layer(id));
        }
        self.select_by_click(ui, &response, layer);
        if self.dragged.is_none() {
            response.on_hover_text(localization.text(MessageId::DevelopNodesDragLayerHint));
        }

        if let (Some(first), Some(last)) = (placed.children.first(), placed.children.last()) {
            let enters = pos2(placed.rect.left(), first.input().y);
            let leaves = pos2(placed.rect.right(), last.output().y);
            let end = self.ui_layers(ui, &placed.children, enters);
            paint_line(ui, end, leaves);
        }
        if let Some((mask, rect)) = placed.mask {
            self.ui_mask(ui, placed, mask, rect);
        }
    }

    fn select_by_click(&mut self, ui: &Ui, response: &Response, layer: &Layer) {
        let app = &mut *self.app;
        if response.secondary_clicked() && !app.selection.contains(layer.id) {
            app.select_layers(vec![layer.id]);
        }
        response.context_menu(|ui| app.ui_layer_menu(ui, layer));
        if response.clicked() {
            let modifiers = ui.input(|i| i.modifiers);
            if modifiers.command || modifiers.shift {
                let (ctrl, shift) = (modifiers.command, modifiers.shift);
                app.selection.click(layer.id, ctrl, shift, &self.order);
            } else {
                self.action = Some(NodeAction::Select(layer.id));
            }
        }
    }

    fn ui_mask(&mut self, ui: &mut Ui, placed: &PlacedLayer, mask: &Mask, rect: Rect) {
        let localization = self.app.localization.clone();
        let id = placed.layer.id;
        let response = ui.interact(
            rect,
            ui.scope_id().with(("mask", id)),
            Sense::click_and_drag(),
        );
        let is_dragged = self.dragged == Some(Dragged::MaskOf(id));
        let look = Look {
            is_selected: is_dragged,
            is_target: false,
            is_dim: !placed.layer.enabled,
            is_frame: false,
            tag: None,
        };
        paint_node(
            ui,
            rect,
            &localization.text(MessageId::DevelopNodesMask),
            &mask_summary(&localization, mask),
            0.0,
            &look,
        );
        // The end of the wire follows the pointer.
        let pointer = ui.input(|i| i.pointer.interact_pos());
        let end = pointer.filter(|_| is_dragged);
        paint_mask_wire(
            ui,
            rect.center_top(),
            end.unwrap_or(placed.rect.center_bottom()),
        );

        if response.drag_started() {
            egui::DragAndDrop::set_payload(ui.ctx(), Dragged::MaskOf(id));
        }
        if response.clicked() {
            self.action = Some(NodeAction::ShowMask(id));
        }
        if self.dragged.is_none() {
            response.on_hover_text(localization.text(MessageId::DevelopNodesDragMaskHint));
        }
    }

    /// Render everything from the photo to the result.
    fn ui(&mut self, ui: &mut Ui, graph: &EditGraph) {
        let localization = self.app.localization.clone();
        let layers = &graph.layers;
        // Placed from zero first, to know how much space is needed.
        let start = vec2(MARGIN + 2.0 * (END_NODE.x + GAP.x), MARGIN);
        let area = bounds(&place(layers, start.to_pos2()));
        let mut end_x = if layers.is_empty() {
            start.x
        } else {
            area.right() + GAP.x
        };
        let look_x = end_x;
        if graph.look.is_some() {
            end_x += END_NODE.x + GAP.x;
        }
        let height = area.bottom().max(MARGIN + NODE.y) + MARGIN;
        let size = vec2(end_x + END_NODE.x + MARGIN, height).max(ui.available_size());
        let (space, _) = ui.allocate_exact_size(size, Sense::hover());
        let origin = space.min;
        let placed = place(layers, origin + start);

        let pointer = ui.input(|i| i.pointer.interact_pos());
        let pointer = pointer.filter(|position| ui.clip_rect().contains(*position));
        self.target = self.dragged.zip(pointer).and_then(|(dragged, position)| {
            let target = placed.iter().find_map(|layer| layer.find(position))?;
            let (Dragged::Layer(id) | Dragged::MaskOf(id)) = dragged;
            (target != id).then_some(target)
        });

        let look = |is_selected| Look {
            is_selected,
            is_target: false,
            is_dim: false,
            is_frame: false,
            tag: None,
        };
        let photo = Rect::from_min_size(origin + Vec2::splat(MARGIN), END_NODE);
        paint_node(
            ui,
            photo,
            &localization.text(MessageId::DevelopNodesPhoto),
            "",
            0.0,
            &look(false),
        );
        let background = photo.translate(vec2(END_NODE.x + GAP.x, 0.0));
        paint_line(ui, photo.right_center(), background.left_center());
        let response = ui.interact(background, ui.scope_id().with("background"), Sense::click());
        let text = exposure_label(graph.base.light.exposure);
        let is_selected = self.app.selection.primary().is_none();
        paint_node(
            ui,
            background,
            &localization.text(MessageId::DevelopBackgroundTitle),
            &text,
            0.0,
            &look(is_selected),
        );
        if response
            .on_hover_text(localization.text(MessageId::DevelopLayersBackgroundHint))
            .clicked()
        {
            self.action = Some(NodeAction::SelectBackground);
        }

        let mut end = self.ui_layers(ui, &placed, background.right_center());
        if let Some(chosen) = &graph.look {
            let rect = Rect::from_min_size(origin + vec2(look_x, MARGIN), END_NODE);
            paint_line(ui, end, rect.left_center());
            // The look name is a raw stored value and stays verbatim.
            paint_node(
                ui,
                rect,
                &localization.text(MessageId::DevelopNodesLook),
                &chosen.name,
                0.0,
                &look(false),
            );
            end = rect.right_center();
        }
        let result = Rect::from_min_size(origin + vec2(end_x, MARGIN), END_NODE);
        paint_line(ui, end, result.left_center());
        paint_node(
            ui,
            result,
            &localization.text(MessageId::DevelopNodesResult),
            "",
            0.0,
            &look(false),
        );

        if self.dragged.is_some() && ui.input(|i| i.pointer.any_released()) {
            egui::DragAndDrop::clear_payload(ui.ctx());
            self.action = self
                .dragged
                .zip(self.target)
                .map(|(dragged, to)| match dragged {
                    Dragged::Layer(id) => NodeAction::MoveLayer(id, to),
                    Dragged::MaskOf(id) => NodeAction::MoveMask(id, to),
                });
        }
    }
}

impl LumenarkApp {
    /// Render the window with the nodes, if it is open.
    pub(crate) fn ui_node_view(&mut self, ctx: &egui::Context) {
        if !self.node_view_open || self.module != Module::Develop || self.is_focused() {
            return;
        }
        let localization = self.localization.clone();
        let mut is_open = true;
        egui::Window::new(localization.text(MessageId::DevelopNodesTitle))
            // The title is display-only; this permanent salt preserves the
            // window identity (position and state) when its translation
            // changes. It matches the legacy English title that egui used as
            // the identity source.
            .id(egui::Id::unique("Nodes"))
            .open(&mut is_open)
            .default_pos([40.0, 420.0])
            .default_size([820.0, 260.0])
            .min_size([320.0, 140.0])
            .show(ctx, |ui| {
                let Some(session) = &self.session else {
                    ui.weak(localization.text(MessageId::DevelopNoPhotoOpen));
                    return;
                };
                let graph = session.graph().clone();
                let action = egui::ScrollArea::both().auto_shrink(false).show(ui, |ui| {
                    let mut view = NodeView {
                        dragged: egui::DragAndDrop::payload(ui.ctx()).map(|dragged| *dragged),
                        target: None,
                        order: self.selection.shown_order(&graph.layers),
                        app: self,
                        action: None,
                    };
                    view.ui(ui, &graph);
                    view.action
                });
                if let Some(action) = action.inner {
                    self.run_node_action(action);
                }
            });
        self.node_view_open = is_open;
    }

    fn run_node_action(&mut self, action: NodeAction) {
        match action {
            NodeAction::SelectBackground => self.select_layers(Vec::new()),
            NodeAction::Select(id) => self.select_layers(vec![id]),
            NodeAction::ShowMask(id) => {
                self.select_layers(vec![id]);
                self.settings.develop_tab = DevelopTab::Mask;
            }
            NodeAction::Toggle(id, is_enabled) => {
                self.edit_localized(MessageId::DevelopErrorLayerToggle, |session| {
                    set_layer_enabled(session, id, is_enabled)
                });
            }
            NodeAction::MoveLayer(id, target) => {
                self.edit_localized(MessageId::DevelopErrorLayerMove, |session| {
                    move_layer_to(session, id, target)
                });
            }
            NodeAction::MoveMask(from, to) => {
                let moved = self.edit_localized(MessageId::DevelopErrorMaskMove, |session| {
                    move_mask(session, from, to)
                });
                let Some(was_exchanged) = moved else { return };
                self.layer_templates.exchange_doubts(from, to);
                self.select_layers(vec![to]);
                let args = MessageArgs::new().with(
                    "moved-kind",
                    if was_exchanged { "exchanged" } else { "moved" },
                );
                self.show_message(MessageId::DevelopStatusMaskMoved, &args);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{Adjustments, MaskCombine, MaskComponent, MaskShape, PluginEffect};

    use super::*;

    fn layer(name: &str) -> Layer {
        Layer::adjustments(name, Adjustments::default())
    }

    fn check_no_overlap(layers: &[PlacedLayer]) {
        for pair in layers.windows(2) {
            assert!(bounds(&pair[..1]).right() < bounds(&pair[1..]).left());
        }
        for layer in layers {
            if !layer.children.is_empty() {
                assert!(layer.rect.contains_rect(bounds(&layer.children)));
            }
            if let Some((_, mask)) = layer.mask {
                assert!(mask.top() > layer.rect.bottom());
            }
            check_no_overlap(&layer.children);
        }
    }

    #[test]
    fn test_nodes_do_not_overlap() {
        let with_mask = || Layer {
            mask: Some(Mask::new(Vec::new())),
            ..layer("masked")
        };
        let inner = Layer::group("inner", vec![with_mask(), layer("a")]);
        let outer = Layer {
            mask: Some(Mask::new(Vec::new())),
            ..Layer::group("outer", vec![inner, with_mask()])
        };
        let layers = [
            with_mask(),
            outer,
            Layer::group("empty", Vec::new()),
            layer("b"),
        ];
        let placed = place(&layers, Pos2::ZERO);
        check_no_overlap(&placed);

        // The innermost layer is found, also by its mask.
        let find = |position| placed.iter().find_map(|layer| layer.find(position));
        let deepest = &placed[1].children[0].children[0];
        assert_eq!(find(deepest.rect.center()), Some(deepest.layer.id));
        let mask = deepest.mask.unwrap().1;
        assert_eq!(find(mask.center()), Some(deepest.layer.id));
        assert_eq!(find(placed[1].input()), Some(layers[1].id));
        assert_eq!(find(pos2(-5.0, 0.0)), None);
    }

    fn component(shape: MaskShape) -> MaskComponent {
        MaskComponent {
            combine: MaskCombine::Add,
            shape,
        }
    }

    fn brush() -> MaskShape {
        MaskShape::Brush {
            strokes: Vec::new(),
        }
    }

    #[test]
    fn summary_matches_the_previous_english() {
        let localization = Localizer::bootstrap();
        // A plain layer without special values has an empty summary.
        assert_eq!(summary(&localization, &layer("plain")), "");
        // The group count uses the catalog plural.
        let one = Layer::group("g", vec![layer("a")]);
        assert_eq!(summary(&localization, &one), "1 layer");
        let three = Layer::group("g", vec![layer("a"), layer("b"), layer("c")]);
        assert_eq!(summary(&localization, &three), "3 layers");
        // Raw numeric readouts stay verbatim.
        let mut exposed = layer("exposed");
        let LayerType::Adjustments(adjustments) = &mut exposed.layer_type else {
            unreachable!()
        };
        adjustments.light.exposure = 1.5;
        assert_eq!(summary(&localization, &exposed), "+1.50 EV");
        let mut faint = layer("faint");
        faint.opacity = 0.5;
        assert_eq!(summary(&localization, &faint), "50%");
        // The blend mode display equals the previous Debug text.
        let mut multiplied = layer("multiplied");
        multiplied.blend_mode = BlendMode::Multiply;
        assert_eq!(summary(&localization, &multiplied), "Multiply");
        // Two and three parts go through the catalog wrappers, which join
        // them with the previous separator.
        let mut two = Layer::group("g", vec![layer("a"), layer("b")]);
        two.opacity = 0.5;
        assert_eq!(summary(&localization, &two), "2 layers · 50%");
        let mut all = layer("all");
        let LayerType::Adjustments(adjustments) = &mut all.layer_type else {
            unreachable!()
        };
        adjustments.light.exposure = -0.5;
        all.opacity = 0.25;
        all.blend_mode = BlendMode::Screen;
        assert_eq!(summary(&localization, &all), "-0.50 EV · 25% · Screen");
        // The effect name is a raw stored value and stays verbatim.
        let effect = Layer::effect(PluginEffect {
            plugin: "org.example.glow".to_string(),
            name: "Glow".to_string(),
            values: Default::default(),
        });
        assert_eq!(summary(&localization, &effect), "Glow");
    }

    #[test]
    fn mask_summary_matches_the_previous_english() {
        let localization = Localizer::bootstrap();
        assert_eq!(mask_summary(&localization, &Mask::new(Vec::new())), "Empty");
        let one = Mask::new(vec![component(brush())]);
        assert_eq!(mask_summary(&localization, &one), "Brush");
        let two = Mask::new(vec![component(brush()), component(brush())]);
        assert_eq!(mask_summary(&localization, &two), "Brush + 1");
        let three = Mask::new(vec![
            component(brush()),
            component(brush()),
            component(brush()),
        ]);
        assert_eq!(mask_summary(&localization, &three), "Brush + 2");
    }

    #[test]
    fn exact_english_for_the_node_texts() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            // The window title keeps the legacy English identity salt.
            (MessageId::DevelopNodesTitle, "Nodes"),
            (MessageId::DevelopNodesPhoto, "Photo"),
            (MessageId::DevelopNodesLook, "Look"),
            (MessageId::DevelopNodesResult, "Result"),
            (MessageId::DevelopNodesMask, "Mask"),
            (
                MessageId::DevelopNodesDragLayerHint,
                "Drag it onto another layer to change the order",
            ),
            (
                MessageId::DevelopNodesDragMaskHint,
                "Drag it onto another layer to use it there. If that has a mask, they are exchanged",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
        let exchanged = MessageArgs::new().with("moved-kind", "exchanged");
        assert_eq!(
            localization.format(MessageId::DevelopStatusMaskMoved, &exchanged),
            "Exchanged the masks of both layers"
        );
        let moved = MessageArgs::new().with("moved-kind", "moved");
        assert_eq!(
            localization.format(MessageId::DevelopStatusMaskMoved, &moved),
            "Moved the mask to the other layer"
        );
    }
}
