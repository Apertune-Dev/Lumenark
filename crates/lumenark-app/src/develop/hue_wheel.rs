//! Chooses a range of colors in a color wheel, for masks.

use eframe::egui;
use egui::{Color32, CursorIcon, Mesh, Pos2, Sense, Shape, Stroke, Vec2, vec2};
use lumenark_core::{LayerId, MaskShape};
use lumenark_image::{decode_srgb, wheel_place};

use crate::app::LumenarkApp;
use crate::develop::color_tools::wheel_mesh;
use crate::develop::layers_panel::slider_localized;
use crate::develop::mask_tools::CanvasTool;
use crate::localization::{Localizer, MessageArgs, MessageId};

/// Largest diameter, in points.
const LARGEST: f32 = 190.0;
/// Radius of the handles, in points.
const HANDLE: f32 = 5.0;
/// How close the pointer has to be to grab something, in points.
const GRAB: f32 = 9.0;
/// Narrower ranges cannot be grabbed any more.
const MIN_WIDTH: f32 = 6.0;
const MIN_SATURATION: f32 = 0.05;
/// Degrees of each step of curves.
const STEP: f32 = 4.0;

/// The settings of [`MaskShape::HueRange`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HueRange {
    hue: f32,
    width: f32,
    saturation: [f32; 2],
    smoothness: f32,
}

/// What the user drags.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Part {
    /// The whole range, around the middle. With the last direction of the pointer.
    All(f32),
    /// The side with the lower hue.
    Start,
    End,
    Least,
    Most,
}

impl HueRange {
    /// Blue, without what is almost grey.
    pub const DEFAULT: Self = Self {
        hue: 250.0,
        width: 60.0,
        saturation: [0.15, 1.0],
        smoothness: 0.2,
    };

    pub fn of(shape: &MaskShape) -> Option<Self> {
        let MaskShape::HueRange {
            hue,
            width,
            saturation,
            smoothness,
        } = *shape
        else {
            return None;
        };
        Some(Self {
            hue,
            width,
            saturation,
            smoothness,
        })
    }

    pub fn shape(self) -> MaskShape {
        MaskShape::HueRange {
            hue: self.hue,
            width: self.width,
            saturation: self.saturation,
            smoothness: self.smoothness,
        }
    }

    /// Move to a color of the photo (sRGB-encoded). `None` if it is grey, which has no hue.
    fn moved_to(mut self, color: [f32; 3]) -> Option<Self> {
        /// Hues of less saturated colors are only noise.
        const GREY: f32 = 0.03;
        /// Space around the color.
        const MARGIN: f32 = 0.1;

        let [hue, saturation] = wheel_place(color.map(decode_srgb));
        if saturation < GREY {
            return None;
        }
        self.hue = hue;
        let [least, most] = self.saturation;
        self.saturation = [
            least.min((saturation - MARGIN).max(0.0)),
            most.max((saturation + MARGIN).min(1.0)),
        ];
        Some(self)
    }

    /// The part at a position relative to the center, where the wheel has a radius of 1.
    fn part_at(&self, position: Vec2, reach: f32) -> Part {
        let hue = hue_at(position);
        let half = self.width / 2.0;
        let [least, most] = self.saturation;
        let is_inside = turn(hue - self.hue).abs() <= half;
        let to_side = |hue: f32| {
            let direction = place(hue, 1.0);
            let along = position.dot(direction).clamp(least, most);
            (position - direction * along).length()
        };
        let to_arc = |radius: f32| {
            if is_inside {
                (position.length() - radius).abs()
            } else {
                f32::MAX
            }
        };
        let distances = [
            (Part::Start, to_side(self.hue - half)),
            (Part::End, to_side(self.hue + half)),
            (Part::Most, to_arc(most)),
            (Part::Least, to_arc(least)),
        ];
        // The middle of a narrow range has to stay free for turning it.
        let is_free = |part: Part, distance: f32| {
            let space = half.min(90.0).to_radians().sin() * position.length();
            let is_side = matches!(part, Part::Start | Part::End);
            is_inside && is_side && distance > space / 2.0
        };
        let distances = distances.map(|(part, distance)| {
            if is_free(part, distance) {
                (part, f32::MAX)
            } else {
                (part, distance)
            }
        });
        let nearest = distances.into_iter().min_by(|a, b| a.1.total_cmp(&b.1));
        match nearest {
            Some((part, distance)) if distance <= reach => part,
            _ => Part::All(hue),
        }
    }

    /// Move a part to a position. Returns the part to go on with.
    fn drag(&mut self, part: Part, position: Vec2) -> Part {
        let hue = hue_at(position);
        let radius = position.length().min(1.0);
        let [start, end] = [-0.5, 0.5].map(|side| self.hue + side * self.width);
        let [least, most] = &mut self.saturation;
        match part {
            Part::All(last) => {
                self.hue = (self.hue + turn(hue - last)).rem_euclid(360.0);
                return Part::All(hue);
            }
            // The other side stays where it is.
            Part::Start => {
                self.width = (self.width - turn(hue - start)).clamp(MIN_WIDTH, 360.0);
                self.hue = (end - self.width / 2.0).rem_euclid(360.0);
            }
            Part::End => {
                self.width = (self.width + turn(hue - end)).clamp(MIN_WIDTH, 360.0);
                self.hue = (start + self.width / 2.0).rem_euclid(360.0);
            }
            Part::Least => *least = radius.min(*most - MIN_SATURATION).max(0.0),
            Part::Most => *most = radius.max(*least + MIN_SATURATION).min(1.0),
        }
        part
    }

    /// Show the wheel, and scroll to it when `is_active` becomes true.
    fn ui_wheel(&mut self, ui: &mut egui::Ui, localization: &Localizer, is_active: bool) {
        let size = Vec2::splat(ui.available_width().min(LARGEST));
        let (rect, response) = ui.allocate_exact_size(size, Sense::click_and_drag());
        let radius = rect.width() / 2.0 - HANDLE - 1.0;
        let center = rect.center();
        let in_wheel = |pointer: Pos2| (pointer - center) / radius;

        let id = response.id.with("active");
        let was_active = ui.data_mut(|data| {
            let was_active = data.get_temp(id).unwrap_or(false);
            data.insert_temp(id, is_active);
            was_active
        });
        if is_active && !was_active {
            response.scroll_to_me(Some(egui::Align::Center));
        }

        let id = response.id.with("part");
        let mut dragged: Option<Part> = ui.data(|data| data.get_temp(id));
        if response.drag_started_by(egui::PointerButton::Primary) {
            // The pointer has moved a bit already.
            let origin = ui.input(|input| input.pointer.press_origin());
            dragged = origin.map(|origin| self.part_at(in_wheel(origin), GRAB / radius));
        }
        if let Some(pointer) = response.interact_pointer_pos() {
            let position = in_wheel(pointer);
            if response.clicked() {
                let is_outside = turn(hue_at(position) - self.hue).abs() > self.width / 2.0;
                let part = self.part_at(position, GRAB / radius);
                if is_outside && matches!(part, Part::All(_)) && position.length() <= 1.0 {
                    self.hue = hue_at(position);
                }
            } else if let Some(part) = dragged
                && response.dragged_by(egui::PointerButton::Primary)
            {
                dragged = Some(self.drag(part, position));
            }
        }
        if response.drag_stopped() {
            dragged = None;
        }
        ui.data_mut(|data| match dragged {
            Some(part) => {
                data.insert_temp(id, part);
            }
            None => data.remove::<Part>(id),
        });

        let hovered = response.hover_pos().map(in_wheel);
        let hovered = hovered.map(|position| self.part_at(position, GRAB / radius));
        let active = dragged.or(hovered);
        if active.is_some() {
            ui.ctx().set_cursor_icon(if dragged.is_some() {
                CursorIcon::Grabbing
            } else {
                CursorIcon::Grab
            });
        }
        self.paint(&ui.painter_at(rect), center, radius, active);
        response.on_hover_text(localization.text(MessageId::DevelopHueWheelHint));
    }

    fn paint(&self, painter: &egui::Painter, center: Pos2, radius: f32, active: Option<Part>) {
        let at = |hue: f32, saturation: f32| center + place(hue, saturation) * radius;
        let half = self.width / 2.0;
        let [start, end] = [self.hue - half, self.hue + half];
        let [least, most] = self.saturation;

        painter.add(wheel_mesh(center, radius));
        // Darken what is not selected.
        let mut shade = Mesh::default();
        for (from, to, inner, outer) in [
            (end, start + 360.0, 0.0, 1.0),
            (start, end, 0.0, least),
            (start, end, most, 1.0),
        ] {
            let hues: Vec<_> = steps(from, to).collect();
            for pair in hues.windows(2) {
                let first = shade.vertices.len() as u32;
                for hue in pair {
                    for saturation in [inner, outer] {
                        shade.colored_vertex(at(*hue, saturation), Color32::from_black_alpha(170));
                    }
                }
                shade.add_triangle(first, first + 1, first + 2);
                shade.add_triangle(first + 1, first + 2, first + 3);
            }
        }
        painter.add(Shape::mesh(shade));

        let mut outline: Vec<_> = steps(start, end).map(|hue| at(hue, most)).collect();
        outline.extend(steps(start, end).map(|hue| at(hue, least)).rev());
        for (width, color) in [(3.5, Color32::from_black_alpha(160)), (1.5, Color32::WHITE)] {
            painter.add(Shape::closed_line(
                outline.clone(),
                Stroke::new(width, color),
            ));
        }
        let middle = (least + most) / 2.0;
        for (part, position) in [
            (Part::Least, at(self.hue, least)),
            (Part::Most, at(self.hue, most)),
            (Part::Start, at(start, middle)),
            (Part::End, at(end, middle)),
        ] {
            let size = if active == Some(part) {
                HANDLE + 1.0
            } else {
                HANDLE - 1.0
            };
            let border = Stroke::new(1.0_f32, Color32::BLACK);
            painter.circle(position, size, Color32::WHITE, border);
        }
    }
}

/// Steps along a curve, with both ends.
fn steps(from: f32, to: f32) -> impl DoubleEndedIterator<Item = f32> {
    let count = ((to - from) / STEP).ceil().max(1.0) as usize;
    (0..=count).map(move |i| from + (to - from) * i as f32 / count as f32)
}

/// The shortest way between two hues, from -180 to 180 degrees.
fn turn(degrees: f32) -> f32 {
    (degrees + 180.0).rem_euclid(360.0) - 180.0
}

fn hue_at(position: Vec2) -> f32 {
    (-position.y)
        .atan2(position.x)
        .to_degrees()
        .rem_euclid(360.0)
}

fn place(hue: f32, saturation: f32) -> Vec2 {
    let (sine, cosine) = hue.to_radians().sin_cos();
    vec2(cosine, -sine) * saturation
}

impl LumenarkApp {
    /// Render the settings of a range in the color wheel.
    pub(crate) fn ui_hue_range(&mut self, ui: &mut egui::Ui, layer: LayerId, shape: &MaskShape) {
        let localization = self.localization.clone();
        let Some(range) = HueRange::of(shape) else {
            return;
        };
        let mut changed = range;
        let is_picking = self.mask_tools.tool == CanvasTool::PickHue;
        changed.ui_wheel(ui, &localization, is_picking);
        if ui
            .selectable_label(
                is_picking,
                localization.text(MessageId::DevelopPickFromPhoto),
            )
            .on_hover_text(localization.text(MessageId::DevelopHuePickHint))
            .clicked()
        {
            self.mask_tools.tool = if is_picking {
                CanvasTool::None
            } else {
                CanvasTool::PickHue
            };
        }
        // The degree unit stays raw; degrees() takes an already-localized
        // label, while moved_part passes stable message IDs to the shared
        // localized slider.
        degrees(
            ui,
            &localization.text(MessageId::DevelopHueHue),
            &mut changed.hue,
            0.0,
        );
        degrees(
            ui,
            &localization.text(MessageId::DevelopHueWidth),
            &mut changed.width,
            MIN_WIDTH,
        );
        let [least, most] = &mut changed.saturation;
        if let Some(value) = moved_part(
            ui,
            &localization,
            MessageId::DevelopHueLeastSaturated,
            *least,
        ) {
            // The slider that moved pushes the other one along.
            *least = value.min(1.0 - MIN_SATURATION);
            *most = most.max(*least + MIN_SATURATION).min(1.0);
        }
        if let Some(value) =
            moved_part(ui, &localization, MessageId::DevelopHueMostSaturated, *most)
        {
            *most = value.max(MIN_SATURATION);
            *least = least.min(*most - MIN_SATURATION).max(0.0);
        }
        if let Some(value) = moved_part(
            ui,
            &localization,
            MessageId::DevelopHueSmoothness,
            changed.smoothness,
        ) {
            changed.smoothness = value;
        }
        if changed != range {
            self.change_component(layer, changed.shape());
        }
    }

    /// Move the edited range in the color wheel to the color at a position in the photo, or
    /// create one there.
    pub(crate) fn pick_hue(&mut self, position: [f32; 2]) {
        let Some(session) = &self.session else { return };
        let color = match session.range_color_at(position) {
            Ok(color) => color,
            Err(e) => {
                self.show_service_error(MessageId::DevelopErrorHuePick, &e);
                return;
            }
        };
        let layer = self.selection.primary();
        let edited = layer.and_then(|id| {
            let mask = session.graph().layer(id)?.mask.as_ref()?;
            let component = mask.components.get(self.mask_tools.component)?;
            Some((id, HueRange::of(&component.shape)?))
        });
        let range = edited.map_or(HueRange::DEFAULT, |(_, range)| range);
        let Some(range) = range.moved_to(color) else {
            self.show_message(MessageId::DevelopStatusHueGray, &MessageArgs::new());
            return;
        };
        match edited {
            Some((id, _)) => self.change_component(id, range.shape()),
            None => {
                self.add_mask(layer, range.shape());
            }
        }
        self.mask_tools.tool = CanvasTool::None;
    }
}

fn degrees(ui: &mut egui::Ui, name: &str, value: &mut f32, least: f32) {
    ui.horizontal(|ui| {
        ui.label(name);
        let mut shown = *value;
        let slider = egui::Slider::new(&mut shown, least..=360.0);
        let slider = slider.step_by(1.0).fixed_decimals(0).suffix("°");
        ui.add(slider);
        if is_moved(*value, shown, 1.0) {
            *value = shown;
        }
    });
}

/// A slider for a part of 1, labeled from the active catalog. Returns the
/// new value if the user moved it.
fn moved_part(
    ui: &mut egui::Ui,
    localization: &Localizer,
    id: MessageId,
    value: f32,
) -> Option<f32> {
    slider_localized(ui, localization, id, value).filter(|shown| is_moved(value, *shown, 0.01))
}

/// Whether the user moved a slider. It also rounds the values of the wheel to its steps, and that
/// must not be a change, or it would follow after each undo.
fn is_moved(value: f32, shown: f32, step: f32) -> bool {
    let rounded = (value / step).round() * step;
    (shown - rounded).abs() > step / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const RANGE: HueRange = HueRange {
        hue: 10.0,
        width: 60.0,
        saturation: [0.3, 0.8],
        smoothness: 0.2,
    };

    fn assert_near(a: f32, b: f32) {
        assert!((a - b).abs() < 0.01, "{a} {b}");
    }

    #[test]
    fn test_finding_parts() {
        let part = |hue, saturation| RANGE.part_at(place(hue, saturation), 0.05);
        assert_eq!(part(340.0, 0.5), Part::Start);
        assert_eq!(part(41.0, 0.5), Part::End);
        assert_eq!(part(15.0, 0.31), Part::Least);
        assert_eq!(part(5.0, 0.79), Part::Most);
        assert!(matches!(part(10.0, 0.55), Part::All(_)));
        // The curves only belong to the range.
        assert!(matches!(part(180.0, 0.3), Part::All(_)));
    }

    #[test]
    fn test_narrow_ranges_can_be_turned() {
        let range = HueRange {
            width: 10.0,
            ..RANGE
        };
        assert!(matches!(
            range.part_at(place(10.0, 0.55), 0.1),
            Part::All(_)
        ));
        assert_eq!(range.part_at(place(6.0, 0.55), 0.1), Part::Start);
        assert_eq!(range.part_at(place(20.0, 0.55), 0.1), Part::End);
    }

    #[test]
    fn test_dragging_sides_keeps_the_other_side() {
        let mut range = RANGE;
        range.drag(Part::Start, place(300.0, 0.5));
        assert_near(range.width, 100.0);
        assert_near(range.hue, 350.0);
        range.drag(Part::End, place(330.0, 0.9));
        assert_near(range.width, 30.0);
        assert_near(range.hue, 315.0);
        // It never turns inside out.
        range.drag(Part::End, place(280.0, 0.9));
        assert_near(range.width, MIN_WIDTH);
    }

    #[test]
    fn test_turning_and_saturation() {
        let mut range = RANGE;
        let part = range.drag(Part::All(20.0), place(350.0, 0.5));
        assert_near(range.hue, 340.0);
        range.drag(part, place(0.0, 0.5));
        assert_near(range.hue, 350.0);
        assert_near(range.width, RANGE.width);

        range.drag(Part::Least, place(0.0, 0.95));
        assert_near(range.saturation[0], 0.75);
        range.drag(Part::Most, place(0.0, 7.0));
        assert_near(range.saturation[1], 1.0);
    }

    #[test]
    fn test_rounding_is_not_a_change() {
        assert!(!is_moved(249.6, 250.0, 1.0) && !is_moved(249.4, 249.0, 1.0));
        assert!(is_moved(249.6, 249.0, 1.0) && is_moved(250.0, 251.0, 1.0));
        assert!(!is_moved(0.4637, 0.46, 0.01) && is_moved(0.4637, 0.47, 0.01));
    }

    #[test]
    fn test_picking_a_color() {
        let color = lumenark_image::hue_color(130.0, 0.2).map(|value| f32::from(value) / 255.0);
        let range = RANGE.moved_to(color).unwrap();
        assert!(turn(range.hue - 130.0).abs() < 3.0, "{}", range.hue);
        assert!(range.saturation[0] < 0.2 && range.saturation[1] == 0.8);
        assert_eq!(RANGE.moved_to([0.5; 3]), None);
    }
}
