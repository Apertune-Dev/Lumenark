//! Editing masks directly on the photo: gradient handles, brush, and picker.

use eframe::egui::{
    self, Color32, CursorIcon, Event, PointerButton, Pos2, Rect, Sense, Stroke, Vec2, ViewportId,
};
use lumenark_core::{BrushStroke, LayerId, MaskShape};
use lumenark_services::{
    DodgeBurn, EdgeSettings, ImageSession, PenFactors, PenSettings, ServiceError,
    SimilaritySettings, add_brush_stroke, extend_brush_stroke, set_mask_component_shape,
    start_color_stroke, start_edge_stroke,
};

use crate::pen;
use crate::screens::map::{ScreenMap, ellipse_axes};

const HANDLE_RADIUS: f32 = 6.0;
/// Size of the area that reacts to the pointer, larger than what is drawn.
const HANDLE_REACH: f32 = 20.0;
/// Distance of the rotation handle from the ellipse, in points.
const ROTATION_DISTANCE: f32 = 28.0;
/// Smallest radius of a radial gradient, as a fraction of the photo.
pub const MIN_RADIUS: f32 = 0.01;
/// Brightness selected below and above a picked value.
const PICKED_RANGE: f32 = 0.1;

const START_COLOR: Color32 = Color32::from_rgb(0, 200, 0);
const END_COLOR: Color32 = Color32::from_rgb(220, 50, 50);
const ROTATION_COLOR: Color32 = Color32::from_rgb(70, 130, 255);

/// What clicks and drags on the photo do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasTool {
    /// Default tool: select layers and drag mask handles.
    #[default]
    None,
    /// Change which part of the photo is shown.
    Crop,
    /// Draw lines that should be horizontal or vertical.
    Guides,
    /// Replace blemishes with other parts of the photo.
    Repair,
    /// Paint on a brush mask.
    Brush,
    /// Choose the brightness of a luminance range mask.
    PickLuminance,
    /// Choose the color of a color range mask.
    PickRangeColor,
    /// Choose the colors that strokes of the similarity brush select.
    PickBrushColor,
    /// Choose the color of a range in the color wheel.
    PickHue,
    /// Draw a linear gradient.
    DrawLinear,
    /// Draw a radial gradient.
    DrawRadial,
    /// Draw a box around a subject.
    DrawSubject,
    /// Choose something that should be grey, for the white balance.
    PickGrey,
    /// Choose the color to change in the color mixer.
    PickMixerColor,
    /// Move the corners of a color chart.
    ColorChart,
}

impl CanvasTool {
    /// Whether it paints on the photo. These tools also work in the second window.
    pub fn paints(self) -> bool {
        matches!(self, Self::Brush | Self::Repair)
    }

    /// Whether this belongs to the settings for color.
    pub fn is_for_color(self) -> bool {
        matches!(self, Self::PickGrey | Self::PickMixerColor)
    }

    /// Whether it ends when the user clicks a tab. Repairs hide the content of every tab. The
    /// others have their settings in the tab that is open, and lose them if it is another one.
    pub fn ends_with_tab(self, is_other_tab: bool) -> bool {
        let has_settings = self.is_crop() || self.is_for_color() || self == Self::ColorChart;
        self == Self::Repair || (is_other_tab && has_settings)
    }

    /// Whether the whole photo is shown, with the crop on top.
    pub fn is_for_masks(self) -> bool {
        matches!(
            self,
            Self::Brush
                | Self::PickLuminance
                | Self::PickRangeColor
                | Self::PickBrushColor
                | Self::PickHue
                | Self::DrawLinear
                | Self::DrawRadial
                | Self::DrawSubject
        )
    }

    pub fn is_crop(self) -> bool {
        matches!(self, Self::Crop | Self::Guides)
    }

    /// Whether the user draws the area of a layer with a single drag.
    pub fn draws_area(self) -> bool {
        matches!(
            self,
            Self::DrawLinear | Self::DrawRadial | Self::DrawSubject
        )
    }
}

/// What the user draws with a drag.
pub struct DragLine {
    pub from: Pos2,
    pub to: Pos2,
    /// Whether this is the end of the drag.
    pub is_finished: bool,
}

/// What limits the strokes of the brush for masks. Each kind has its own parts of a mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BrushKind {
    /// Nothing.
    #[default]
    Round,
    /// Edges in the photo.
    EdgeAware,
    /// The color where the stroke starts.
    Similarity,
}

impl BrushKind {
    /// How a part of a mask was painted, if it was.
    pub fn of(shape: &MaskShape) -> Option<Self> {
        match shape {
            MaskShape::Brush { .. } => Some(Self::Round),
            MaskShape::EdgeBrush { .. } => Some(Self::EdgeAware),
            MaskShape::ColorBrush { .. } => Some(Self::Similarity),
            _ => None,
        }
    }
}

/// Settings for new brush strokes.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BrushSettings {
    /// Radius as a fraction of the photo's width.
    pub size: f32,
    pub hardness: f32,
    pub strength: f32,
}

impl BrushSettings {
    pub const SIZE_RANGE: std::ops::RangeInclusive<f32> = 0.01..=0.5;

    pub fn multiply_size(&mut self, factor: f32) {
        self.change_size(self.size * (factor - 1.0));
    }

    pub fn change_size(&mut self, by: f32) {
        self.size = (self.size + by).clamp(*Self::SIZE_RANGE.start(), *Self::SIZE_RANGE.end());
    }
}

impl Default for BrushSettings {
    fn default() -> Self {
        Self {
            size: 0.05,
            hardness: 0.5,
            strength: 1.0,
        }
    }
}

/// The brush for dodging and burning. It is soft and weak, because its strokes add up.
struct SoftBrush(BrushSettings);

impl Default for SoftBrush {
    fn default() -> Self {
        Self(BrushSettings {
            size: 0.05,
            hardness: 0.0,
            strength: 0.15,
        })
    }
}

/// What a pen does at the moment of an event.
struct PenState<'a> {
    window: ViewportId,
    settings: &'a PenSettings,
    /// `None` for mice and pens without pressure.
    pressure: Option<f32>,
    is_eraser: bool,
}

impl PenState<'_> {
    fn factors(&self) -> PenFactors {
        let factors = self.pressure.map(|p| self.settings.factors(p));
        factors.unwrap_or_default()
    }
}

/// The mask component that is edited, and how.
#[derive(Default)]
pub struct MaskTools {
    pub tool: CanvasTool,
    pub brush: BrushSettings,
    /// The brush that is not used now: the one for dodging and burning, or the one for masks.
    other_brush: SoftBrush,
    /// What the brush paints, if it dodges or burns.
    dodge_burn: Option<DodgeBurn>,
    /// The latest choice, also after another tool was used.
    pub last_dodge_burn: DodgeBurn,
    /// How the latest mask was painted.
    pub brush_kind: BrushKind,
    /// How new masks of the edge-aware brush end at edges.
    pub edge: EdgeSettings,
    /// Which colors new masks of the similarity brush select.
    pub similarity: SimilaritySettings,
    /// Whether strokes remove from the mask. Alt and the eraser of a pen do the same for one stroke.
    pub erase: bool,
    /// Whether to show the mask in red.
    pub show_mask: bool,
    /// Index of the component in the mask of the selected layer.
    pub component: usize,
    /// The window in which the current drag continues a stroke.
    painted_in: Option<ViewportId>,
    /// The smoothed end of a stroke that is painted with the pressure of a pen, on the photo.
    pen_position: Option<[f32; 2]>,
    /// Where the user started to draw a line.
    line_start: Option<Pos2>,
    /// Whether the edited component is being drawn.
    pub is_drawing: bool,
    /// Where a dragged handle is, seen from the pointer.
    grab_offset: Vec2,
}

/// What the tools did in this frame.
#[derive(Default)]
pub struct Outcome {
    /// Whether the mask changed.
    pub changed: bool,
}

impl MaskTools {
    /// Let the brush dodge or burn, or paint masks again. Both keep their own settings.
    pub fn set_dodge_burn(&mut self, kind: Option<DodgeBurn>) {
        if kind.is_some() != self.dodge_burn.is_some() {
            std::mem::swap(&mut self.brush, &mut self.other_brush.0);
        }
        self.dodge_burn = kind;
        self.last_dodge_burn = kind.unwrap_or(self.last_dodge_burn);
    }

    pub fn dodge_burn(&self) -> Option<DodgeBurn> {
        self.dodge_burn
    }

    /// A mask for the brush without strokes.
    pub fn brush_shape(&self) -> MaskShape {
        match self.brush_kind {
            BrushKind::Round => MaskShape::Brush {
                strokes: Vec::new(),
            },
            BrushKind::EdgeAware => self.edge.shape(),
            BrushKind::Similarity => self.similarity.shape(),
        }
    }

    /// Edit another component, or the mask of another layer.
    pub fn select(&mut self, component: usize) {
        self.set_dodge_burn(None);
        self.component = component;
        self.tool = CanvasTool::None;
        self.painted_in = None;
        self.is_drawing = false;
        self.line_start = None;
    }

    /// Go on painting after all strokes of the edited component were removed. Their colors are gone, too,
    /// so there are none to choose.
    pub fn strokes_cleared(&mut self) {
        if self.tool == CanvasTool::PickBrushColor {
            self.tool = CanvasTool::Brush;
        }
    }

    /// End a stroke without a release, for example because its window is gone.
    pub fn stop_painting(&mut self) {
        self.painted_in = None;
    }

    /// Let the press of this frame start a stroke, although there was nothing to paint on before.
    pub fn start_painting(&mut self, window: ViewportId) {
        self.painted_in = Some(window);
    }

    /// Continue a drag after its first part created the edited component.
    pub fn continue_drawing(&mut self, tool: CanvasTool, line: &DragLine) {
        self.tool = tool;
        self.is_drawing = true;
        self.line_start = Some(line.from);
    }

    /// Let the user draw a line. Returns it while and right after the user draws.
    pub fn drag_line(&mut self, ui: &egui::Ui, area: Rect) -> Option<DragLine> {
        let response = ui
            .interact(area, ui.scope_id().with("line"), Sense::drag())
            .on_hover_cursor(CursorIcon::Crosshair);
        if response.drag_started_by(PointerButton::Primary) {
            self.line_start = ui.input(|i| i.pointer.press_origin());
        }
        let is_finished = response.drag_stopped();
        if !is_finished && !response.dragged() {
            return None;
        }
        let from = self.line_start?;
        let to = response.interact_pointer_pos()?;
        if is_finished {
            self.line_start = None;
        }
        Some(DragLine {
            from,
            to,
            is_finished,
        })
    }

    /// Show the tools for the edited mask on top of the photo and use them.
    ///
    /// `area` is the canvas, and `map` says where the photo lies.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        map: &ScreenMap,
        session: &mut ImageSession,
        layer: LayerId,
        pen: &PenSettings,
    ) -> Result<Outcome, ServiceError> {
        let shape = session
            .graph()
            .layer(layer)
            .and_then(|layer| layer.mask.as_ref())
            .and_then(|mask| mask.components.get(self.component))
            .map(|component| component.shape.clone());
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
        ui.set_clip_rect(area);

        match (shape, self.tool) {
            (Some(shape), CanvasTool::Brush) => {
                let Some(kind) = BrushKind::of(&shape) else {
                    return Ok(Outcome::default());
                };
                if self.dodge_burn.is_none() {
                    self.brush_kind = kind;
                }
                self.edge = EdgeSettings::of(&shape).unwrap_or(self.edge);
                self.similarity = SimilaritySettings::of(&shape).unwrap_or(self.similarity);
                self.paint(&ui, area, map, session, layer, pen)
            }
            (Some(MaskShape::LuminanceRange { smoothness, .. }), CanvasTool::PickLuminance) => {
                self.pick_luminance(&ui, area, map, session, layer, smoothness)
            }
            (Some(shape), CanvasTool::None) => {
                let changed = self.drag_handles(&ui, map, &shape);
                draw_gradient(&ui, map, changed.as_ref().unwrap_or(&shape));
                let outcome = Outcome {
                    changed: changed.is_some(),
                };
                if let Some(shape) = changed {
                    set_mask_component_shape(session, layer, self.component, shape)?;
                }
                Ok(outcome)
            }
            _ => Ok(Outcome::default()),
        }
    }

    /// Let the user drag the handles. Returns the new gradient if it changed.
    fn drag_handles(
        &mut self,
        ui: &egui::Ui,
        map: &ScreenMap,
        shape: &MaskShape,
    ) -> Option<MaskShape> {
        let mut changed = None;
        for (handle, position, _) in handles(map, shape) {
            let reach = Rect::from_center_size(position, Vec2::splat(HANDLE_REACH));
            // The ID keeps a handle grabbed, however fast the pointer moves.
            let response = ui
                .interact(reach, ui.scope_id().with(handle), Sense::drag())
                .on_hover_and_drag_cursor(CursorIcon::Grab);
            if response.drag_started()
                && let Some(origin) = ui.input(|i| i.pointer.press_origin())
            {
                self.grab_offset = position - origin;
            }
            if (response.dragged() || response.drag_stopped())
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let target = pointer + self.grab_offset;
                if target != position {
                    changed = Some(move_handle(map, shape, handle, target));
                }
            }
        }
        changed
    }

    fn paint(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        map: &ScreenMap,
        session: &mut ImageSession,
        layer: LayerId,
        settings: &PenSettings,
    ) -> Result<Outcome, ServiceError> {
        let response = ui
            .interact(area, ui.scope_id().with("brush"), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::Crosshair);
        let mut outcome = Outcome::default();

        // A slow frame can contain a long part of a stroke, or all of it.
        let window = ui.ctx().viewport_id();
        let is_own_press = self.painted_in == Some(window)
            || (self.painted_in.is_none()
                && (response.is_pointer_button_down_on()
                    || response.clicked()
                    || response.drag_stopped()));
        if is_own_press {
            let is_eraser = pen::is_eraser(ui.ctx());
            for (event, pressure) in pen::events_with_pressure(ui.ctx()) {
                let pen = PenState {
                    window,
                    settings,
                    pressure,
                    is_eraser,
                };
                outcome.changed |= self.paint_event(&event, &pen, map, session, layer)?;
            }
        }
        // The release is missing if the window lost the focus.
        if self.painted_in == Some(window) && !ui.input(|i| i.pointer.primary_down()) {
            self.painted_in = None;
        }

        if let Some(pointer) = response.hover_pos().or(response.interact_pointer_pos()) {
            self.draw_brush(ui, map, map.to_photo(pointer));
        }
        Ok(outcome)
    }

    /// Show the size of the brush at a position of the photo.
    pub fn draw_brush(&self, ui: &egui::Ui, map: &ScreenMap, center: [f32; 2]) {
        let edge = map.moved(
            center,
            Vec2::X * map.step_between([0.0; 2], [self.brush.size, 0.0]).x,
        );
        let radius = map.radius_between(center, edge);
        let circle = |part: f32, stroke: Stroke| {
            let outline = map.ellipse(center, radius.map(|side| side * part), 0.0);
            ui.painter().add(egui::Shape::closed_line(outline, stroke));
        };
        let inner = Stroke::new(1.0_f32, Color32::from_white_alpha(120));
        circle(self.brush.hardness, inner);
        circle(1.0, Stroke::new(3.0_f32, Color32::from_black_alpha(160)));
        circle(1.0, Stroke::new(1.5_f32, Color32::WHITE));
    }

    /// Start, continue, or end a stroke. Returns whether the mask changed.
    fn paint_event(
        &mut self,
        event: &Event,
        pen: &PenState,
        map: &ScreenMap,
        session: &mut ImageSession,
        layer: LayerId,
    ) -> Result<bool, ServiceError> {
        match event {
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: true,
                modifiers,
            } => {
                let position = map.to_photo(*pos);
                let pressure = pen.pressure.filter(|p| *p != pen::NO_PRESSURE);
                self.pen_position = pressure.map(|_| position);
                let factors = pressure
                    .map(|p| pen.settings.factors(p))
                    .unwrap_or_default();
                let stroke = BrushStroke {
                    points: vec![position],
                    radius: self.brush.size,
                    hardness: self.brush.hardness,
                    strength: self.brush.strength,
                    erase: self.erase || modifiers.alt || pen.is_eraser,
                    builds_up: self.dodge_burn.is_some(),
                    sizes: factors.size.into_iter().collect(),
                    strengths: factors.strength.into_iter().collect(),
                };
                let kind = match self.dodge_burn {
                    Some(_) => BrushKind::Round,
                    None => self.brush_kind,
                };
                let edited = self.component;
                self.component = match kind {
                    BrushKind::Round => {
                        add_brush_stroke(session, layer, edited, stroke)?;
                        edited
                    }
                    BrushKind::EdgeAware => {
                        start_edge_stroke(session, layer, edited, stroke, self.edge)?
                    }
                    BrushKind::Similarity => {
                        start_color_stroke(session, layer, edited, stroke, self.similarity)?
                    }
                };
                self.painted_in = Some(pen.window);
                Ok(true)
            }
            Event::PointerMoved(pos) if self.painted_in.is_some() => {
                let mut position = map.to_photo(*pos);
                if let Some(last) = &mut self.pen_position {
                    position = pen.settings.smooth(*last, position);
                    *last = position;
                }
                extend_brush_stroke(session, layer, self.component, position, pen.factors())
            }
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                ..
            } if self.painted_in.is_some() => {
                self.painted_in = None;
                let position = map.to_photo(*pos);
                extend_brush_stroke(session, layer, self.component, position, pen.factors())
            }
            _ => Ok(false),
        }
    }

    fn pick_luminance(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        map: &ScreenMap,
        session: &mut ImageSession,
        layer: LayerId,
        smoothness: f32,
    ) -> Result<Outcome, ServiceError> {
        let Some(position) = picked_position(ui, area, map) else {
            return Ok(Outcome::default());
        };
        let luminance = session.luminance_at(position)?;
        let shape = MaskShape::LuminanceRange {
            min: (luminance - PICKED_RANGE).max(0.0),
            max: (luminance + PICKED_RANGE).min(1.0),
            smoothness,
        };
        set_mask_component_shape(session, layer, self.component, shape)?;
        self.tool = CanvasTool::None;
        Ok(Outcome { changed: true })
    }
}

/// A point that changes a gradient when it is dragged.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Handle {
    Start,
    End,
    Center,
    RadiusAcross,
    RadiusDown,
    Rotation,
}

/// The handles of a gradient and their positions. The last one is on top.
fn handles(map: &ScreenMap, shape: &MaskShape) -> Vec<(Handle, Pos2, Color32)> {
    match shape {
        MaskShape::LinearGradient { start, end } => vec![
            (Handle::End, map.to_screen(*end), END_COLOR),
            (Handle::Start, map.to_screen(*start), START_COLOR),
        ],
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        } => {
            let [right, bottom, top] = ellipse_points(map, *center, *radius, *rotation_degrees);
            let center = map.to_screen(*center);
            let up = (top - center).normalized();
            vec![
                (Handle::Center, center, START_COLOR),
                (
                    Handle::Rotation,
                    top + up * ROTATION_DISTANCE,
                    ROTATION_COLOR,
                ),
                (Handle::RadiusDown, bottom, END_COLOR),
                (Handle::RadiusAcross, right, END_COLOR),
            ]
        }
        _ => Vec::new(),
    }
}

/// The ends of an ellipse on the screen: at the right, bottom, and top if it is not rotated.
fn ellipse_points(map: &ScreenMap, center: [f32; 2], radius: [f32; 2], degrees: f32) -> [Pos2; 3] {
    let [across, down] = ellipse_axes(degrees);
    let radius = map.step_between([0.0; 2], radius);
    [across * radius.x, down * radius.y, -down * radius.y]
        .map(|step| map.to_screen(map.moved(center, step)))
}

/// The gradient after dragging one of its handles to `target`.
fn move_handle(map: &ScreenMap, shape: &MaskShape, handle: Handle, target: Pos2) -> MaskShape {
    let mut shape = shape.clone();
    match &mut shape {
        MaskShape::LinearGradient { start, end } => match handle {
            Handle::Start => *start = map.to_photo(target),
            _ => *end = map.to_photo(target),
        },
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        } => {
            // In pixels of the photo, like the size of it.
            let from_center = map.step_between(*center, map.to_photo(target));
            let size = map.step_between([0.0; 2], [1.0; 2]);
            let [across, down] = ellipse_axes(*rotation_degrees);
            match handle {
                Handle::RadiusAcross => {
                    radius[0] = (from_center.dot(across) / size.x).max(MIN_RADIUS);
                }
                Handle::RadiusDown => {
                    radius[1] = (from_center.dot(down) / size.y).max(MIN_RADIUS);
                }
                // The handle is above the ellipse if it is not rotated.
                Handle::Rotation => {
                    *rotation_degrees = from_center.x.atan2(-from_center.y).to_degrees();
                }
                _ => *center = map.to_photo(target),
            }
        }
        _ => {}
    }
    shape
}

fn draw_gradient(ui: &egui::Ui, map: &ScreenMap, shape: &MaskShape) {
    let painter = ui.painter();
    let line = Stroke::new(1.5_f32, Color32::WHITE);
    match shape {
        MaskShape::LinearGradient { start, end } => {
            painter.line_segment([map.to_screen(*start), map.to_screen(*end)], line);
            // Where the effect starts to fade, and where it ends.
            let side = map.step_between(*start, *end).normalized().rot90();
            for point in [*start, *end] {
                let middle = map.to_screen(point);
                let direction = (map.to_screen(map.moved(point, side)) - middle).normalized();
                painter.line_segment([middle - direction * 40.0, middle + direction * 40.0], line);
            }
        }
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        } => {
            let outline = map.ellipse(*center, *radius, *rotation_degrees);
            painter.add(egui::Shape::closed_line(outline, line));
            let [.., top] = ellipse_points(map, *center, *radius, *rotation_degrees);
            let up = (top - map.to_screen(*center)).normalized();
            painter.line_segment([top, top + up * ROTATION_DISTANCE], line);
        }
        _ => {}
    }
    for (_, position, color) in handles(map, shape) {
        painter.circle(
            position,
            HANDLE_RADIUS,
            color,
            Stroke::new(2.0_f32, Color32::WHITE),
        );
    }
}

/// Draw a white line that is visible on every photo.
pub fn draw_line_with_shadow(ui: &egui::Ui, from: Pos2, to: Pos2) {
    let painter = ui.painter();
    painter.line_segment(
        [from, to],
        Stroke::new(3.5_f32, Color32::from_black_alpha(140)),
    );
    painter.line_segment([from, to], Stroke::new(1.5_f32, Color32::WHITE));
}

/// Let the user click on the photo. Returns the clicked position.
pub fn picked_position(ui: &egui::Ui, area: Rect, map: &ScreenMap) -> Option<[f32; 2]> {
    let response = ui
        .interact(area, ui.scope_id().with("picker"), Sense::click())
        .on_hover_cursor(CursorIcon::Crosshair);
    response
        .interact_pointer_pos()
        .filter(|_| response.clicked())
        .map(|pointer| map.to_photo(pointer))
        .filter(|position| position.iter().all(|value| (0.0..=1.0).contains(value)))
}

#[cfg(test)]
mod tests {
    use eframe::egui::{pos2, vec2};
    use lumenark_core::Geometry;

    use lumenark_services::{LightChange, Tones};

    use super::*;

    #[test]
    fn tools_with_settings_in_a_tab_end_when_another_one_opens() {
        // The corners of the chart would stay on the photo without their settings otherwise.
        for tool in [
            CanvasTool::ColorChart,
            CanvasTool::Crop,
            CanvasTool::PickGrey,
        ] {
            assert!(tool.ends_with_tab(true), "{tool:?}");
            // A click on the open tab must not discard the corners.
            assert!(!tool.ends_with_tab(false), "{tool:?}");
        }
        for is_other_tab in [true, false] {
            assert!(CanvasTool::Repair.ends_with_tab(is_other_tab));
            assert!(!CanvasTool::Brush.ends_with_tab(is_other_tab));
        }
    }

    fn map() -> ScreenMap {
        let shown = Rect::from_min_max(pos2(100.0, 50.0), pos2(500.0, 250.0));
        ScreenMap::new(shown, &Geometry::default(), [800, 400])
    }

    fn ellipse(rotation_degrees: f32) -> MaskShape {
        MaskShape::RadialGradient {
            center: [0.5, 0.5],
            radius: [0.25, 0.2],
            rotation_degrees,
        }
    }

    fn position(shape: &MaskShape, handle: Handle) -> Pos2 {
        let all = handles(&map(), shape);
        all.iter().find(|(h, ..)| *h == handle).unwrap().1
    }

    /// A handle must stay below the pointer that drags it.
    #[test]
    fn test_handles_follow_the_pointer() {
        let line = MaskShape::LinearGradient {
            start: [0.2, 0.2],
            end: [0.8, 0.8],
        };
        let target = pos2(90.0, 160.0); // also possible outside the photo
        for (shape, handle) in [
            (&line, Handle::Start),
            (&line, Handle::End),
            (&ellipse(30.0), Handle::Center),
        ] {
            let moved = move_handle(&map(), shape, handle, target);
            assert!(position(&moved, handle).distance(target) < 0.01);
        }

        for handle in [Handle::RadiusAcross, Handle::RadiusDown] {
            let center = position(&ellipse(30.0), Handle::Center);
            let from = position(&ellipse(30.0), handle);
            let target = center + (from - center) * 1.5;
            let moved = move_handle(&map(), &ellipse(30.0), handle, target);
            assert!(position(&moved, handle).distance(target) < 0.01);
        }
    }

    #[test]
    fn test_rotation() {
        let upright = ellipse(0.0);
        let center = position(&upright, Handle::Center);
        assert!(position(&upright, Handle::Rotation).y < center.y);

        // To the right is a quarter turn clockwise.
        let target = center + vec2(70.0, 0.0);
        let turned = move_handle(&map(), &upright, Handle::Rotation, target);
        assert_eq!(turned, ellipse(90.0));
        let handle = position(&turned, Handle::Rotation);
        assert!((handle.y - center.y).abs() < 0.01 && handle.x > center.x);
    }

    #[test]
    fn test_radius_cannot_become_negative() {
        let shape = ellipse(0.0);
        let far_left = pos2(0.0, 150.0);
        let moved = move_handle(&map(), &shape, Handle::RadiusAcross, far_left);
        let MaskShape::RadialGradient { radius, .. } = moved else {
            panic!("shape changed its type");
        };
        assert_eq!(radius, [MIN_RADIUS, 0.2]);
    }

    #[test]
    fn test_dodging_has_its_own_brush() {
        let mut tools = MaskTools::default();
        tools.brush.size = 0.2;
        let kind = DodgeBurn {
            change: LightChange::Burn,
            tones: Tones::Shadows,
        };
        tools.set_dodge_burn(Some(kind));
        assert!(tools.brush.strength < 0.5 && tools.brush.size < 0.2);
        tools.brush.strength = 0.3;
        // Another kind keeps the brush.
        tools.set_dodge_burn(Some(DodgeBurn::default()));
        assert_eq!(tools.brush.strength, 0.3);
        tools.select(0);
        assert_eq!((tools.brush.size, tools.brush.strength), (0.2, 1.0));
        assert_eq!(tools.dodge_burn(), None);
        assert_eq!(tools.last_dodge_burn, DodgeBurn::default());
        tools.set_dodge_burn(Some(kind));
        assert_eq!(tools.brush.strength, 0.3);
    }

    /// The same stroke from the sky to the roof, with each brush.
    #[test]
    fn test_only_the_edge_aware_brush_stops_at_the_roof() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("roof.png");
        let sky_and_roof = image::RgbImage::from_fn(200, 100, |_, y| {
            image::Rgb(if y < 50 { [210; 3] } else { [50; 3] })
        });
        sky_and_roof.save(&path).unwrap();
        let renderer = lumenark_image::Renderer::cpu();
        let map = map();
        let pen = PenState {
            window: ViewportId::ROOT,
            settings: &PenSettings::default(),
            pressure: None,
            is_eraser: false,
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        let (sky, roof) = (map.to_screen([0.5, 0.4]), map.to_screen([0.5, 0.6]));

        for kind in [
            BrushKind::Round,
            BrushKind::EdgeAware,
            BrushKind::Similarity,
        ] {
            let is_edge_aware = kind == BrushKind::EdgeAware;
            let mut session = lumenark_services::open_image(None, &renderer, &path).unwrap();
            let layer =
                lumenark_services::add_layer(&mut session, lumenark_core::Layer::exposure(-3.0));
            let mut tools = MaskTools {
                tool: CanvasTool::Brush,
                brush_kind: kind,
                ..MaskTools::default()
            };
            lumenark_services::add_mask_component(
                &mut session,
                layer,
                lumenark_core::MaskCombine::Add,
                tools.brush_shape(),
            )
            .unwrap();
            for event in [
                button(sky, true),
                Event::PointerMoved(roof),
                button(roof, false),
            ] {
                let changed = tools.paint_event(&event, &pen, &map, &mut session, layer);
                changed.unwrap();
            }
            assert_eq!(session.needs_edge_search(), is_edge_aware);
            if let Some(search) = session.edge_search() {
                assert!(session.use_edge_area(search.run().unwrap()));
            }

            let mask = session.graph().layer(layer).unwrap().mask.as_ref().unwrap();
            assert_eq!(mask.components.len(), 1);
            let shape = &mask.components[tools.component].shape;
            assert_eq!(shape.strokes().unwrap().len(), 1);
            assert_eq!(BrushKind::of(shape), Some(kind));
            if let MaskShape::ColorBrush { colors, .. } = shape {
                // Only the sky, where the stroke started.
                assert_eq!(colors.len(), 1);
                assert!(colors[0][0] > 0.8, "{colors:?}");
            }
            if let MaskShape::EdgeBrush { image, .. } = shape {
                let at = |y: f32| {
                    let row = (y * image.height() as f32) as u32;
                    image.values()[(row * image.width() + image.width() / 2) as usize]
                };
                assert!(at(0.4) > 230);
                assert!(at(0.6) < 25);
            } else {
                assert!(!is_edge_aware);
            }
        }
    }

    #[test]
    fn test_clearing_strokes_ends_picking_their_colors() {
        for (tool, expected) in [
            (CanvasTool::PickBrushColor, CanvasTool::Brush),
            (CanvasTool::Brush, CanvasTool::Brush),
            (CanvasTool::None, CanvasTool::None),
        ] {
            let mut tools = MaskTools {
                tool,
                ..MaskTools::default()
            };
            tools.strokes_cleared();
            assert_eq!(tools.tool, expected);
        }
    }

    #[test]
    fn test_brush_size_stays_in_range() {
        let mut brush = BrushSettings::default();
        brush.change_size(-1.0);
        assert_eq!(brush.size, 0.01);
        brush.change_size(1.0);
        assert_eq!(brush.size, 0.5);
    }
}
