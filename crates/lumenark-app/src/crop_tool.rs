//! Cropping, straightening, turning, and flipping the photo.

use eframe::egui::{
    self, Color32, CursorIcon, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use lumenark_core::Geometry;

use crate::adjustments_panel::slider;
use crate::app::LumenarkApp;
use crate::mask_tools::{CanvasTool, draw_line_with_shadow};
use crate::screen_map::{ScreenMap, rect_within};

/// Size of the area at a corner or side that reacts to the pointer.
const REACH: f32 = 22.0;
/// Smallest side of a crop, as a fraction of the shown area.
const MIN_SIDE: f32 = 0.03;
/// Drawn over what is cropped away.
const SHADE: Color32 = Color32::from_black_alpha(150);

/// Width and height that a crop keeps.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
enum Ratio {
    #[default]
    Free,
    Original,
    Fixed(u8, u8),
}

impl Ratio {
    const ALL: [Self; 9] = [
        Self::Free,
        Self::Original,
        Self::Fixed(1, 1),
        Self::Fixed(5, 4),
        Self::Fixed(4, 3),
        Self::Fixed(7, 5),
        Self::Fixed(3, 2),
        Self::Fixed(16, 9),
        Self::Fixed(2, 1),
    ];

    fn name(self, is_upright: bool) -> String {
        match self {
            Self::Free => "Free".to_string(),
            Self::Original => "Original".to_string(),
            Self::Fixed(long, short) if is_upright => format!("{short} : {long}"),
            Self::Fixed(long, short) => format!("{long} : {short}"),
        }
    }

    /// Width divided by height.
    fn value(self, is_upright: bool, geometry: &Geometry, photo: [u32; 2]) -> Option<f32> {
        let value = match self {
            Self::Free => return None,
            Self::Original => {
                let [width, height] = geometry.turned_size(photo);
                let min = width.min(height);
                if min <= 0.0 {
                    // Degenerate photo dimensions; fall back to no ratio constraint.
                    return None;
                }
                width.max(height) / min
            }
            Self::Fixed(long, short) => f32::from(long) / f32::from(short),
        };
        Some(if is_upright { 1.0 / value } else { value })
    }
}

/// State of the crop tool that is not part of the edits.
#[derive(Default)]
pub struct CropTool {
    ratio: Ratio,
    /// Whether the height is the longer side.
    is_upright: bool,
    /// The crop that the user chose. Rotating reduces it, and it grows again when the
    /// photo is rotated back.
    wanted: Option<Geometry>,
    /// What was set last, to notice changes from elsewhere, for example by undo.
    last: Option<Geometry>,
    drag: Option<Drag>,
}

/// A side, a corner, or the whole crop being dragged.
struct Drag {
    start: Geometry,
    /// The crop on the screen when the drag started.
    rect: Rect,
    from: Pos2,
}

/// Which sides move, from -1 to 1 for each direction. The center moves everything.
type Grip = [i8; 2];

impl CropTool {
    /// Prepare for a photo when the tool is chosen.
    pub fn start(&mut self, geometry: &Geometry, photo: [u32; 2]) {
        let [width, height] = geometry.output_size(photo);
        *self = Self {
            is_upright: height > width,
            ..Self::default()
        };
    }

    /// Show the handles on top of the photo. `shown` is where the uncropped photo is
    /// drawn. Returns the new geometry if the user changed it.
    pub fn ui_canvas(
        &mut self,
        ui: &egui::Ui,
        shown: Rect,
        geometry: &Geometry,
        photo: [u32; 2],
    ) -> Option<Geometry> {
        let crop = rect_within(shown, geometry.rect(photo));
        let mut changed = None;
        for grip in grips() {
            let response = ui.interact(
                reach_of(crop, grip),
                ui.scope_id().with(("crop", grip)),
                Sense::drag(),
            );
            let response = response.on_hover_and_drag_cursor(cursor(grip));
            if response.drag_started_by(egui::PointerButton::Primary)
                && let Some(from) = ui.input(|i| i.pointer.press_origin())
            {
                self.drag = Some(Drag {
                    start: *geometry,
                    rect: crop,
                    from,
                });
            }
            if response.dragged_by(egui::PointerButton::Primary)
                && let Some(drag) = &self.drag
                && let Some(pointer) = response.interact_pointer_pos()
            {
                let ratio = self.ratio.value(self.is_upright, geometry, photo);
                changed = Some(drag.result(grip, pointer, ratio, shown, photo));
            }
            if response.drag_stopped() {
                self.drag = None;
            }
        }
        if let Some(changed) = changed {
            self.wanted = Some(changed);
        }
        let crop = changed.map_or(crop, |changed| rect_within(shown, changed.rect(photo)));
        draw_crop(ui, shown, crop);
        changed
    }

    /// Show the settings. Returns the new geometry if the user changed it.
    fn ui_settings(
        &mut self,
        ui: &mut egui::Ui,
        geometry: &Geometry,
        photo: [u32; 2],
    ) -> Option<Geometry> {
        // Something else changed the crop.
        if self.last.replace(*geometry) != Some(*geometry) {
            self.wanted = Some(*geometry);
        }
        let mut wanted = self.wanted.unwrap_or(*geometry);
        let before = wanted;

        let previous = (self.ratio, self.is_upright);
        ui.horizontal(|ui| {
            ui.label("Ratio");
            egui::ComboBox::from_id_salt("crop ratio")
                .width(84.0)
                .selected_text(self.ratio.name(self.is_upright))
                .show_ui(ui, |ui| {
                    for ratio in Ratio::ALL {
                        let name = ratio.name(self.is_upright);
                        ui.selectable_value(&mut self.ratio, ratio, name);
                    }
                });
            if ui
                .add_enabled(self.ratio != Ratio::Free, egui::Button::new("Swap"))
                .on_hover_text("Swap width and height")
                .clicked()
            {
                self.is_upright = !self.is_upright;
            }
        });
        if previous != (self.ratio, self.is_upright)
            && let Some(ratio) = self.ratio.value(self.is_upright, geometry, photo)
        {
            wanted = wanted.with_ratio(ratio, photo);
        }

        ui.add_space(4.0);
        slider(
            ui,
            "Straighten",
            &mut wanted.angle,
            (Geometry::ANGLE_RANGE, 0.0),
            0.1,
            |angle| format!("{angle:.1}°"),
        );

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (name, help, clockwise) in [
                ("⟲ Left", "Turn by 90° counterclockwise", false),
                ("⟳ Right", "Turn by 90° clockwise", true),
            ] {
                if ui.button(name).on_hover_text(help).clicked() {
                    wanted.turn(clockwise);
                    self.is_upright = !self.is_upright;
                }
            }
            if ui
                .button("Flip")
                .on_hover_text("Swap left and right")
                .clicked()
            {
                wanted.flip();
            }
            if ui
                .button("Reset")
                .on_hover_text("Show the whole photo")
                .clicked()
            {
                wanted = Geometry::default();
                self.start(&wanted, photo);
            }
        });

        (wanted != before).then(|| {
            self.wanted = Some(wanted);
            wanted.fitted(photo)
        })
    }
}

impl Drag {
    /// The crop after moving a grip to the pointer, as far as the photo reaches.
    fn result(
        &self,
        grip: Grip,
        pointer: Pos2,
        ratio: Option<f32>,
        shown: Rect,
        photo: [u32; 2],
    ) -> Geometry {
        let moved = moved_rect(self.rect, grip, pointer - self.from, ratio, shown);
        let geometry = |rect: Rect| {
            let part = |position: Pos2| (position - shown.min) / shown.size();
            let rect = [part(rect.min).into(), part(rect.max).into()];
            self.start.with_rect(rect, photo)
        };
        if ratio.is_some() && grip != [0, 0] {
            return self.start.toward(&geometry(moved), photo);
        }
        // Each direction on its own, to slide along the edge of the photo.
        let horizontal = Rect::from_x_y_ranges(moved.x_range(), self.rect.y_range());
        let first = self.start.toward(&geometry(horizontal), photo);
        let reached = rect_within(shown, first.rect(photo));
        let both = Rect::from_x_y_ranges(reached.x_range(), moved.y_range());
        first.toward(&geometry(both), photo)
    }
}

/// The rectangle after dragging a grip by `offset`.
fn moved_rect(rect: Rect, grip: Grip, offset: Vec2, ratio: Option<f32>, shown: Rect) -> Rect {
    if grip == [0, 0] {
        return rect.translate(offset);
    }
    let least = shown.size().max_elem() * MIN_SIDE;
    let [right, bottom] = grip.map(f32::from);
    let mut size = vec2(
        (rect.width() + offset.x * right).max(least),
        (rect.height() + offset.y * bottom).max(least),
    );
    if let Some(ratio) = ratio {
        let width = match grip {
            [0, _] => size.y * ratio,
            [_, 0] => size.x,
            _ => size.x.max(size.y * ratio),
        };
        size = vec2(width, width / ratio);
    }
    // The opposite side or corner stays. A direction that no side was dragged in grows
    // from the center.
    let center = rect.center()
        + vec2(
            right * (size.x - rect.width()) / 2.0,
            bottom * (size.y - rect.height()) / 2.0,
        );
    Rect::from_center_size(center, size)
}

/// All grips. Later ones are on top.
fn grips() -> [Grip; 9] {
    [
        [0, 0],
        [-1, 0],
        [1, 0],
        [0, -1],
        [0, 1],
        [-1, -1],
        [1, -1],
        [-1, 1],
        [1, 1],
    ]
}

fn reach_of(crop: Rect, [right, bottom]: Grip) -> Rect {
    let range = |side: i8, range: egui::Rangef| match side {
        -1 => egui::Rangef::point(range.min).expand(REACH / 2.0),
        1 => egui::Rangef::point(range.max).expand(REACH / 2.0),
        _ => range,
    };
    Rect::from_x_y_ranges(range(right, crop.x_range()), range(bottom, crop.y_range()))
}

fn cursor(grip: Grip) -> CursorIcon {
    match grip {
        [0, 0] => CursorIcon::Move,
        [_, 0] => CursorIcon::ResizeHorizontal,
        [0, _] => CursorIcon::ResizeVertical,
        [right, bottom] if right == bottom => CursorIcon::ResizeNwSe,
        _ => CursorIcon::ResizeNeSw,
    }
}

fn draw_crop(ui: &egui::Ui, shown: Rect, crop: Rect) {
    let painter = ui.painter();
    for outside in [
        Rect::from_min_max(shown.min, pos2(shown.right(), crop.top())),
        Rect::from_min_max(pos2(shown.left(), crop.bottom()), shown.max),
        Rect::from_min_max(pos2(shown.left(), crop.top()), crop.left_bottom()),
        Rect::from_min_max(crop.right_top(), pos2(shown.right(), crop.bottom())),
    ] {
        if outside.is_positive() {
            painter.rect_filled(outside, 0.0, SHADE);
        }
    }
    let thin = Stroke::new(1.0_f32, Color32::from_white_alpha(90));
    for third in [1.0 / 3.0, 2.0 / 3.0] {
        painter.vline(egui::lerp(crop.x_range(), third), crop.y_range(), thin);
        painter.hline(crop.x_range(), egui::lerp(crop.y_range(), third), thin);
    }
    let line = Stroke::new(1.0_f32, Color32::WHITE);
    painter.rect_stroke(crop, 0.0, line, StrokeKind::Outside);
    // Thick lines at the grips.
    let thick = Stroke::new(3.0_f32, Color32::WHITE);
    for [right, bottom] in grips().into_iter().skip(1) {
        let grip = crop.center() + crop.size() / 2.0 * vec2(right.into(), bottom.into());
        let length = 16.0;
        let arm = |direction: Vec2| {
            painter.line_segment([grip, grip + direction * length], thick);
        };
        match [right, bottom] {
            [0, _] => {
                arm(vec2(0.5, 0.0));
                arm(vec2(-0.5, 0.0));
            }
            [_, 0] => {
                arm(vec2(0.0, 0.5));
                arm(vec2(0.0, -0.5));
            }
            _ => {
                arm(vec2(-f32::from(right), 0.0));
                arm(vec2(0.0, -f32::from(bottom)));
            }
        }
    }
}

/// Cover the corners that a rotated photo leaves empty.
pub fn hide_empty_corners(ui: &egui::Ui, shown: Rect, map: &ScreenMap) {
    let corners = map.corners();
    let color = ui.visuals().extreme_bg_color;
    for (index, from) in corners.iter().enumerate() {
        let to = corners[(index + 1) % 4];
        // Of the two ways around, the outer one.
        let outer = [pos2(from.x, to.y), pos2(to.x, from.y)];
        let outer = outer.into_iter().max_by(|a, b| {
            let distance = |corner: &Pos2| corner.distance_sq(shown.center());
            distance(a).total_cmp(&distance(b))
        });
        if let Some(outer) = outer {
            let triangle = vec![*from, to, outer];
            ui.painter()
                .add(Shape::convex_polygon(triangle, color, Stroke::NONE));
        }
    }
}

/// The new angle so that a line on the screen becomes horizontal or vertical, whichever
/// is closer. `None` if the line is too short.
fn level(angle: f32, line: Vec2) -> Option<f32> {
    if line.length() < 10.0 {
        return None;
    }
    let slope = line.angle().to_degrees();
    let off = slope - (slope / 90.0).round() * 90.0;
    let range = Geometry::ANGLE_RANGE;
    // The slider has one decimal place.
    let angle = ((angle - off) * 10.0).round() / 10.0;
    Some(angle.clamp(*range.start(), *range.end()))
}

impl LumenarkApp {
    /// The geometry to show, and whether the user is changing it.
    pub(crate) fn shown_geometry(&self) -> (Geometry, bool) {
        let Some(session) = &self.session else {
            return (Geometry::default(), false);
        };
        let geometry = session.graph().geometry;
        let is_cropping = self.mask_tools.tool.is_crop();
        if is_cropping {
            (geometry.uncropped(session.photo_size()), true)
        } else {
            (geometry, false)
        }
    }

    fn set_geometry(&mut self, geometry: Geometry) {
        if let Some(session) = &mut self.session {
            session.set_geometry(geometry);
            self.crop_tool.last = Some(session.graph().geometry);
            self.mark_edits_dirty();
        }
    }

    /// Render the settings of the crop tool.
    pub(crate) fn ui_crop_settings(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let geometry = session.graph().geometry;
        let photo = session.photo_size();
        if let Some(geometry) = self.crop_tool.ui_settings(ui, &geometry, photo) {
            self.set_geometry(geometry);
        }
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .button("Done")
                .on_hover_text("Close the crop tool (Enter)")
                .clicked()
            {
                self.choose_tool(CanvasTool::None);
            }
            let [width, height] = self.session.as_ref().map_or([0; 2], |s| s.size());
            ui.weak(format!("{width} × {height}"));
        });
    }

    /// Let the user change the crop on the photo, or draw a line that should be level.
    pub(crate) fn ui_crop(&mut self, ui: &mut egui::Ui, area: Rect, shown: Rect, map: &ScreenMap) {
        let Some(session) = &self.session else { return };
        let geometry = session.graph().geometry;
        let photo = session.photo_size();
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
        ui.set_clip_rect(area);
        hide_empty_corners(&ui, shown, map);

        if self.mask_tools.tool == CanvasTool::Level {
            draw_crop(&ui, shown, rect_within(shown, geometry.rect(photo)));
            if let Some(line) = self.mask_tools.drag_line(&ui, area) {
                draw_line_with_shadow(&ui, line.from, line.to);
                if line.is_finished
                    && let Some(angle) = level(geometry.angle, line.to - line.from)
                {
                    let wanted = Geometry {
                        angle,
                        ..self.crop_tool.wanted.unwrap_or(geometry)
                    };
                    self.set_geometry(wanted);
                    self.crop_tool.wanted = Some(wanted);
                    self.mask_tools.tool = CanvasTool::Crop;
                    ui.ctx().request_repaint();
                }
            }
        } else if let Some(changed) = self.crop_tool.ui_canvas(&ui, shown, &geometry, photo) {
            self.set_geometry(changed);
            ui.ctx().request_repaint();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SHOWN: Rect = Rect::from_min_max(pos2(0.0, 0.0), pos2(300.0, 200.0));

    #[test]
    fn test_dragging_sides_and_corners() {
        let rect = Rect::from_min_max(pos2(100.0, 50.0), pos2(200.0, 100.0));
        let moved = |grip, offset, ratio| moved_rect(rect, grip, offset, ratio, SHOWN);
        assert_eq!(
            moved([0, 0], vec2(5.0, 6.0), None),
            rect.translate(vec2(5.0, 6.0))
        );

        let left = moved([-1, 0], vec2(-20.0, 9.0), None);
        assert_eq!(left, Rect::from_min_max(pos2(80.0, 50.0), rect.max));

        // The ratio is kept, and so is the opposite corner.
        let corner = moved([1, 1], vec2(40.0, 0.0), Some(2.0));
        assert_eq!(corner, Rect::from_min_size(rect.min, vec2(140.0, 70.0)));

        // It cannot be turned inside out.
        let narrow = moved([1, 0], vec2(-500.0, 0.0), None);
        assert_eq!(narrow.width(), 9.0);
        assert_eq!(narrow.min, rect.min);
    }

    #[test]
    fn test_crop_slides_along_the_edge() {
        let start = Geometry {
            size: [0.5, 0.5],
            ..Geometry::default()
        };
        let photo = [300, 200];
        let drag = Drag {
            start,
            rect: rect_within(SHOWN, start.rect(photo)),
            from: pos2(0.0, 0.0),
        };
        let moved = drag.result([0, 0], pos2(500.0, 20.0), None, SHOWN, photo);
        let [x, y] = moved.center;
        assert!(
            (x - 0.75).abs() < 1e-3 && (y - 0.6).abs() < 1e-3,
            "{moved:?}"
        );
    }

    #[test]
    fn test_level() {
        // It goes down to the right, so the photo must turn to the left.
        let line = vec2(100.0, 100.0 * 5.0_f32.to_radians().tan());
        assert_eq!(level(0.0, line), Some(-5.0));
        assert_eq!(level(2.0, -line), Some(-3.0));
        assert_eq!(level(0.0, line.rot90()), Some(-5.0));
        assert_eq!(level(0.0, vec2(3.0, 0.0)), None);
    }
}
