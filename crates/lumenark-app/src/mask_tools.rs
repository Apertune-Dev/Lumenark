//! Editing masks directly on the photo: gradient handles, brush, and picker.

use eframe::egui::{
    self, Color32, CursorIcon, Event, PointerButton, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2,
};
use lumenark_core::{BrushStroke, LayerId, MaskShape};
use lumenark_services::{
    ImageSession, ServiceError, add_brush_stroke, extend_brush_stroke, set_mask_component_shape,
};

const HANDLE_RADIUS: f32 = 6.0;
/// Size of the area that reacts to the pointer, larger than what is drawn.
const HANDLE_REACH: f32 = 20.0;
/// Distance of the rotation handle from the ellipse, in points.
const ROTATION_DISTANCE: f32 = 28.0;
/// Smallest radius of a radial gradient, as a fraction of the photo.
const MIN_RADIUS: f32 = 0.01;
/// Brightness selected below and above a picked value.
const PICKED_RANGE: f32 = 0.1;

const START_COLOR: Color32 = Color32::from_rgb(0, 200, 0);
const END_COLOR: Color32 = Color32::from_rgb(220, 50, 50);
const ROTATION_COLOR: Color32 = Color32::from_rgb(70, 130, 255);

/// What clicks and drags on the photo do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CanvasTool {
    /// Move the photo, or the handles of a gradient.
    #[default]
    None,
    /// Paint on a brush mask.
    Brush,
    /// Choose the brightness of a luminance range mask.
    PickLuminance,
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

/// The mask component that is edited, and how.
#[derive(Default)]
pub struct MaskTools {
    pub tool: CanvasTool,
    pub brush: BrushSettings,
    /// Whether strokes remove from the mask. Alt does the same for one stroke.
    pub erase: bool,
    /// Whether to show the mask in red.
    pub show_mask: bool,
    /// Index of the component in the mask of the selected layer.
    pub component: usize,
    /// Whether the current drag continues a stroke.
    is_painting: bool,
    /// Where a dragged handle is, seen from the pointer.
    grab_offset: Vec2,
}

/// What the tools did in this frame.
#[derive(Default)]
pub struct Outcome {
    /// Whether the mask changed.
    pub changed: bool,
    /// How far to move the photo.
    pub pan: Vec2,
}

impl MaskTools {
    /// Edit another component, or the mask of another layer.
    pub fn select(&mut self, component: usize) {
        self.component = component;
        self.tool = CanvasTool::None;
        self.is_painting = false;
    }

    /// Show the tools for the edited mask on top of the photo and use them.
    ///
    /// `area` is the canvas, and `photo` is where the whole photo lies.
    pub fn ui(
        &mut self,
        ui: &mut egui::Ui,
        area: Rect,
        photo: Rect,
        session: &mut ImageSession,
        layer: LayerId,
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
            (Some(MaskShape::Brush { .. }), CanvasTool::Brush) => {
                self.paint(&ui, area, photo, session, layer)
            }
            (Some(MaskShape::LuminanceRange { smoothness, .. }), CanvasTool::PickLuminance) => {
                self.pick_luminance(&ui, area, photo, session, layer, smoothness)
            }
            (Some(shape), _) => {
                let changed = self.drag_handles(&ui, photo, &shape);
                draw_gradient(&ui, photo, changed.as_ref().unwrap_or(&shape));
                let outcome = Outcome {
                    changed: changed.is_some(),
                    ..Outcome::default()
                };
                if let Some(shape) = changed {
                    set_mask_component_shape(session, layer, self.component, shape)?;
                }
                Ok(outcome)
            }
            (None, _) => Ok(Outcome::default()),
        }
    }

    /// Let the user drag the handles. Returns the new gradient if it changed.
    fn drag_handles(&mut self, ui: &egui::Ui, photo: Rect, shape: &MaskShape) -> Option<MaskShape> {
        let mut changed = None;
        for (handle, position, _) in handles(photo, shape) {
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
                    changed = Some(move_handle(photo, shape, handle, target));
                }
            }
        }
        changed
    }

    fn paint(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        photo: Rect,
        session: &mut ImageSession,
        layer: LayerId,
    ) -> Result<Outcome, ServiceError> {
        let response = ui
            .interact(area, ui.scope_id().with("brush"), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::Crosshair);
        let mut outcome = Outcome::default();
        if response.dragged_by(PointerButton::Middle)
            || response.dragged_by(PointerButton::Secondary)
        {
            outcome.pan = response.drag_delta();
        }

        // A slow frame can contain a long part of a stroke, or all of it.
        let is_own_press = self.is_painting
            || response.is_pointer_button_down_on()
            || response.clicked()
            || response.drag_stopped();
        let events = ui.input(|i| i.events.clone());
        for event in events.iter().filter(|_| is_own_press) {
            outcome.changed |= self.paint_event(event, photo, session, layer)?;
        }
        // The release is missing if the window lost the focus.
        self.is_painting &= ui.input(|i| i.pointer.primary_down());

        if let Some(pointer) = response.hover_pos().or(response.interact_pointer_pos()) {
            let radius = self.brush.size * photo.width();
            let painter = ui.painter();
            let inner = Stroke::new(1.0_f32, Color32::from_white_alpha(120));
            painter.circle_stroke(pointer, radius * self.brush.hardness, inner);
            painter.circle_stroke(pointer, radius, Stroke::new(1.5_f32, Color32::WHITE));
            painter.circle_stroke(pointer, radius + 1.0, Stroke::new(1.0_f32, Color32::BLACK));
        }
        Ok(outcome)
    }

    /// Start, continue, or end a stroke. Returns whether the mask changed.
    fn paint_event(
        &mut self,
        event: &Event,
        photo: Rect,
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
                let stroke = BrushStroke {
                    points: vec![to_photo(photo, *pos)],
                    radius: self.brush.size,
                    hardness: self.brush.hardness,
                    strength: self.brush.strength,
                    erase: self.erase || modifiers.alt,
                };
                add_brush_stroke(session, layer, self.component, stroke)?;
                self.is_painting = true;
                Ok(true)
            }
            Event::PointerMoved(pos) if self.is_painting => {
                extend_brush_stroke(session, layer, self.component, to_photo(photo, *pos))
            }
            Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: false,
                ..
            } if self.is_painting => {
                self.is_painting = false;
                extend_brush_stroke(session, layer, self.component, to_photo(photo, *pos))
            }
            _ => Ok(false),
        }
    }

    fn pick_luminance(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        photo: Rect,
        session: &mut ImageSession,
        layer: LayerId,
        smoothness: f32,
    ) -> Result<Outcome, ServiceError> {
        let Some(position) = picked_position(ui, area, photo) else {
            return Ok(Outcome::default());
        };
        let luminance = session.luminance_at(position);
        let shape = MaskShape::LuminanceRange {
            min: (luminance - PICKED_RANGE).max(0.0),
            max: (luminance + PICKED_RANGE).min(1.0),
            smoothness,
        };
        set_mask_component_shape(session, layer, self.component, shape)?;
        self.tool = CanvasTool::None;
        Ok(Outcome {
            changed: true,
            ..Outcome::default()
        })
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
fn handles(photo: Rect, shape: &MaskShape) -> Vec<(Handle, Pos2, Color32)> {
    match shape {
        MaskShape::LinearGradient { start, end } => vec![
            (Handle::End, to_screen(photo, *end), END_COLOR),
            (Handle::Start, to_screen(photo, *start), START_COLOR),
        ],
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        } => {
            let center = to_screen(photo, *center);
            let (across, down) = axes(*rotation_degrees);
            let half_height = radius[1] * photo.height();
            vec![
                (Handle::Center, center, START_COLOR),
                (
                    Handle::Rotation,
                    center - down * (half_height + ROTATION_DISTANCE),
                    ROTATION_COLOR,
                ),
                (Handle::RadiusDown, center + down * half_height, END_COLOR),
                (
                    Handle::RadiusAcross,
                    center + across * radius[0] * photo.width(),
                    END_COLOR,
                ),
            ]
        }
        _ => Vec::new(),
    }
}

/// Directions of an ellipse's two axes on the screen, for a clockwise rotation.
fn axes(rotation_degrees: f32) -> (Vec2, Vec2) {
    let (sin, cos) = rotation_degrees.to_radians().sin_cos();
    (vec2(cos, sin), vec2(-sin, cos))
}

/// The gradient after dragging one of its handles to `target`.
fn move_handle(photo: Rect, shape: &MaskShape, handle: Handle, target: Pos2) -> MaskShape {
    let mut shape = shape.clone();
    match &mut shape {
        MaskShape::LinearGradient { start, end } => match handle {
            Handle::Start => *start = to_photo(photo, target),
            _ => *end = to_photo(photo, target),
        },
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        } => {
            let from_center = target - to_screen(photo, *center);
            let (across, down) = axes(*rotation_degrees);
            match handle {
                Handle::RadiusAcross => {
                    radius[0] = (from_center.dot(across) / photo.width()).max(MIN_RADIUS);
                }
                Handle::RadiusDown => {
                    radius[1] = (from_center.dot(down) / photo.height()).max(MIN_RADIUS);
                }
                // The handle is above the ellipse if it is not rotated.
                Handle::Rotation => {
                    *rotation_degrees = from_center.x.atan2(-from_center.y).to_degrees();
                }
                _ => *center = to_photo(photo, target),
            }
        }
        _ => {}
    }
    shape
}

fn draw_gradient(ui: &egui::Ui, photo: Rect, shape: &MaskShape) {
    let painter = ui.painter();
    let line = Stroke::new(1.5_f32, Color32::WHITE);
    match shape {
        MaskShape::LinearGradient { start, end } => {
            let [start, end] = [start, end].map(|point| to_screen(photo, *point));
            painter.line_segment([start, end], line);
            // Where the effect starts to fade, and where it ends.
            let side = (end - start).normalized().rot90() * 40.0;
            for point in [start, end] {
                painter.line_segment([point - side, point + side], line);
            }
        }
        MaskShape::RadialGradient {
            center,
            radius,
            rotation_degrees,
        } => {
            let center = to_screen(photo, *center);
            let (across, down) = axes(*rotation_degrees);
            let half_width = across * radius[0] * photo.width();
            let half_height = down * radius[1] * photo.height();
            let outline = (0..64).map(|step| {
                let (sin, cos) = (step as f32 / 64.0 * std::f32::consts::TAU).sin_cos();
                center + half_width * cos + half_height * sin
            });
            painter.add(egui::Shape::closed_line(outline.collect(), line));
            let top = center - half_height;
            painter.line_segment([top, top - down * ROTATION_DISTANCE], line);
        }
        _ => {}
    }
    for (_, position, color) in handles(photo, shape) {
        painter.circle(
            position,
            HANDLE_RADIUS,
            color,
            Stroke::new(2.0_f32, Color32::WHITE),
        );
    }
}

/// Let the user click on the photo. Returns the clicked position.
pub fn picked_position(ui: &egui::Ui, area: Rect, photo: Rect) -> Option<[f32; 2]> {
    let response = ui
        .interact(area, ui.scope_id().with("picker"), Sense::click())
        .on_hover_cursor(CursorIcon::Crosshair);
    response
        .interact_pointer_pos()
        .filter(|pointer| response.clicked() && photo.contains(*pointer))
        .map(|pointer| to_photo(photo, pointer))
}

/// Position on the photo as fractions of its size. Outside, they are below 0 or
/// above 1, which is valid for masks.
fn to_photo(photo: Rect, position: Pos2) -> [f32; 2] {
    ((position - photo.min) / photo.size()).into()
}

fn to_screen(photo: Rect, [x, y]: [f32; 2]) -> Pos2 {
    pos2(
        photo.min.x + x * photo.width(),
        photo.min.y + y * photo.height(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const PHOTO: Rect = Rect::from_min_max(pos2(100.0, 50.0), pos2(500.0, 250.0));

    fn ellipse(rotation_degrees: f32) -> MaskShape {
        MaskShape::RadialGradient {
            center: [0.5, 0.5],
            radius: [0.25, 0.2],
            rotation_degrees,
        }
    }

    fn position(shape: &MaskShape, handle: Handle) -> Pos2 {
        let all = handles(PHOTO, shape);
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
            let moved = move_handle(PHOTO, shape, handle, target);
            assert!(position(&moved, handle).distance(target) < 0.01);
        }

        for handle in [Handle::RadiusAcross, Handle::RadiusDown] {
            let center = position(&ellipse(30.0), Handle::Center);
            let from = position(&ellipse(30.0), handle);
            let target = center + (from - center) * 1.5;
            let moved = move_handle(PHOTO, &ellipse(30.0), handle, target);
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
        let turned = move_handle(PHOTO, &upright, Handle::Rotation, target);
        assert_eq!(turned, ellipse(90.0));
        let handle = position(&turned, Handle::Rotation);
        assert!((handle.y - center.y).abs() < 0.01 && handle.x > center.x);
    }

    #[test]
    fn test_radius_cannot_become_negative() {
        let shape = ellipse(0.0);
        let far_left = pos2(0.0, 150.0);
        let moved = move_handle(PHOTO, &shape, Handle::RadiusAcross, far_left);
        let MaskShape::RadialGradient { radius, .. } = moved else {
            panic!("shape changed its type");
        };
        assert_eq!(radius, [MIN_RADIUS, 0.2]);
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
