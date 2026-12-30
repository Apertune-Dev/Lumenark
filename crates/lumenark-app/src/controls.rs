//! Controls that several parts of the user interface share.

use std::hash::Hash;
use std::ops::RangeInclusive;

use eframe::egui::emath::GuiRounding as _;
use eframe::egui::style::HandleShape;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Mesh, Rect, Response, Role, Sense, Shape, Stroke,
    StrokeKind, TextStyle, TextWrapMode, Vec2, WidgetInfo, WidgetText, pos2, vec2,
};

use crate::localization::{Direction, Localizer, MessageArgs, MessageId};
use crate::theme;

/// Settings in a wide window are not further away from their names.
pub const ROW_WIDTH: f32 = 560.0;
/// Width for the number next to a slider.
const VALUE_WIDTH: f32 = 50.0;
/// Longer sliders are not more useful, and look lost in a wide window.
const SLIDER_WIDTH: RangeInclusive<f32> = 60.0..=320.0;

/// One of several choices that are shown next to each other.
pub struct Segment<'a> {
    pub name: &'a str,
    pub is_active: bool,
    pub is_enabled: bool,
}

const MIRRORED: &str = "lumenark-mirrored";

/// An area from top to bottom that is read in `direction`. In one from right to left, rows of
/// `egui` start on the right, and [`is_mirrored`] tells the same to the controls of the app.
pub fn reading_area(area: Rect, direction: Direction) -> egui::UiBuilder {
    let builder = egui::UiBuilder::new().max_rect(area);
    match direction {
        Direction::Ltr => builder.layout(egui::Layout::top_down(egui::Align::Min)),
        Direction::Rtl => builder
            .layout(egui::Layout::top_down(egui::Align::Max))
            .ui_stack_info(egui::UiStackInfo::default().with_tag(MIRRORED)),
    }
}

/// Whether this is in a [`reading_area`] from right to left. The layout does not tell that, because
/// rows from left to right use the other layout for what is at their end.
fn is_mirrored(ui: &egui::Ui) -> bool {
    ui.stack()
        .iter()
        .any(|level| level.tags().contains(MIRRORED))
}

/// Move a place in `area` to the other side if rows go from right to left.
fn in_reading_direction(place: Rect, area: Rect, is_mirrored: bool) -> Rect {
    if !is_mirrored {
        return place;
    }
    let left = area.left() + area.right() - place.right();
    Rect::from_min_size(pos2(left, place.top()), place.size())
}

/// Show choices as one bar. Returns a response for each.
pub fn segments(ui: &mut egui::Ui, choices: &[Segment<'_>]) -> Vec<Response> {
    let style = ui.style().override_text_style.clone();
    let font = style.unwrap_or(TextStyle::Button).resolve(ui.style());
    let height = (font.size * 1.75).round();
    let padding = font.size * 0.85;
    let width = |segment: &Segment<'_>| {
        let color = egui::Color32::PLACEHOLDER;
        let text = ui
            .painter()
            .layout_no_wrap(segment.name.into(), font.clone(), color);
        text.size().x + 2.0 * padding
    };
    let widths: Vec<f32> = choices.iter().map(width).collect();
    let size = vec2(widths.iter().sum::<f32>() + 4.0, height + 4.0);
    let (area, bar) = ui.allocate_exact_size(size, Sense::hover());
    let visuals = ui.visuals().clone();
    let line = Stroke::new(1.0_f32, visuals.widgets.noninteractive.bg_stroke.color);
    ui.painter().rect(
        area,
        6.0,
        visuals.extreme_bg_color,
        line,
        StrokeKind::Inside,
    );

    let is_mirrored = is_mirrored(ui);
    let mut distance = 2.0;
    let mut responses = Vec::with_capacity(choices.len());
    for (index, (segment, width)) in choices.iter().zip(widths).enumerate() {
        let place = pos2(area.left() + distance, area.top() + 2.0);
        let place = Rect::from_min_size(place, vec2(width, height));
        let rect = in_reading_direction(place, area, is_mirrored);
        distance += width;
        ui.add_enabled_ui(segment.is_enabled, |ui| {
            let response = ui.interact(rect, bar.id.with(index), Sense::click());
            response.widget_info(|| {
                let is_enabled = ui.is_enabled();
                WidgetInfo::selected(
                    Role::RadioButton,
                    is_enabled,
                    segment.is_active,
                    segment.name,
                )
            });
            let color = if segment.is_active {
                ui.painter()
                    .rect_filled(rect, 4.0, visuals.selection.bg_fill);
                visuals.selection.stroke.color
            } else if response.hovered() || response.has_focus() {
                ui.painter()
                    .rect_filled(rect, 4.0, visuals.widgets.inactive.weak_bg_fill);
                visuals.strong_text_color()
            } else {
                visuals.text_color()
            };
            let center = Align2::CENTER_CENTER;
            ui.painter()
                .text(rect.center(), center, segment.name, font.clone(), color);
            responses.push(response);
        });
    }
    responses
}

/// Choose one of a few values. Returns whether the user chose another one.
pub fn segmented<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    value: &mut T,
    choices: &[(T, &str)],
) -> bool {
    let shown: Vec<_> = choices
        .iter()
        .map(|(choice, name)| Segment {
            name,
            is_active: choice == value,
            is_enabled: true,
        })
        .collect();
    let responses = segments(ui, &shown);
    let clicked = responses.iter().position(Response::clicked);
    let chosen = clicked.map(|index| choices[index].0);
    let is_changed = chosen.is_some_and(|chosen| chosen != *value);
    *value = chosen.unwrap_or(*value);
    is_changed
}

/// The same in a row with a name, at the place where switches are.
pub fn choice_row<T: Copy + PartialEq>(
    ui: &mut egui::Ui,
    name: &str,
    value: &mut T,
    choices: &[(T, &str)],
) -> bool {
    let size = vec2(ui.available_width().min(ROW_WIDTH), 32.0);
    let left_to_right = egui::Layout::left_to_right(egui::Align::Center);
    let right_to_left = egui::Layout::right_to_left(egui::Align::Center);
    let (layout, end) = if is_mirrored(ui) {
        (right_to_left, left_to_right)
    } else {
        (left_to_right, right_to_left)
    };
    let row = ui.allocate_ui_with_layout(size, layout, |ui| {
        ui.set_min_size(size);
        ui.label(name);
        ui.with_layout(end, |ui| segmented(ui, value, choices))
            .inner
    });
    row.inner
}

/// What happened with a [`section`].
pub struct SectionOutput<R> {
    /// Whether the user wants to reset it.
    pub is_reset: bool,
    /// Whether it is open and does not move any more.
    pub is_fully_open: bool,
    /// What the content returned, if it was shown.
    pub body: Option<R>,
}

/// A title over the whole width that hides or shows `content` with a click. With `can_reset`,
/// there is a mark and a button to reset it. This legacy wrapper keeps the raw
/// English reset presentation for owners that have not migrated yet.
#[cfg_attr(not(test), allow(dead_code))]
pub fn section<R>(
    ui: &mut egui::Ui,
    id_salt: impl Hash + std::fmt::Debug,
    title: impl Into<WidgetText>,
    is_open_at_first: bool,
    can_reset: bool,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> SectionOutput<R> {
    section_impl(
        ui,
        None,
        id_salt,
        title,
        is_open_at_first,
        can_reset,
        content,
    )
}

/// Localized variant of [`section`]. The id salt and title identity are
/// unchanged; only the shared Reset button and its complete hint are formatted.
pub fn section_localized<R>(
    ui: &mut egui::Ui,
    localization: &Localizer,
    id_salt: impl Hash + std::fmt::Debug,
    title: impl Into<WidgetText>,
    is_open_at_first: bool,
    can_reset: bool,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> SectionOutput<R> {
    section_impl(
        ui,
        Some(localization),
        id_salt,
        title,
        is_open_at_first,
        can_reset,
        content,
    )
}

fn section_reset_presentation(localization: Option<&Localizer>, name: &str) -> (String, String) {
    match localization {
        Some(localization) => {
            let args = MessageArgs::new().with("name", name);
            (
                localization.text(MessageId::ActionReset),
                localization.format(MessageId::SectionResetHint, &args),
            )
        }
        None => ("Reset".to_string(), format!("Undo the changes in {name}")),
    }
}

fn section_impl<R>(
    ui: &mut egui::Ui,
    localization: Option<&Localizer>,
    id_salt: impl Hash + std::fmt::Debug,
    title: impl Into<WidgetText>,
    is_open_at_first: bool,
    can_reset: bool,
    content: impl FnOnce(&mut egui::Ui) -> R,
) -> SectionOutput<R> {
    let title = title.into();
    let name = title.text().to_string();
    let id = ui.make_persistent_id(id_salt);
    let mut state = egui::collapsing_header::CollapsingState::load_with_default_open(
        ui.ctx(),
        id,
        is_open_at_first,
    );
    let height = theme::sized(ui.ctx(), 28.0, 23.0);
    let (rect, response) =
        ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::click());
    if response.clicked() {
        state.toggle(ui);
    }
    response.widget_info(|| {
        let is_enabled = ui.is_enabled();
        WidgetInfo::selected(Role::DisclosureTriangle, is_enabled, state.is_open(), &name)
    });

    let visuals = ui.visuals().clone();
    let line = visuals.widgets.noninteractive.bg_stroke;
    ui.painter().hline(rect.x_range(), rect.top(), line);
    let is_hot = response.hovered() || response.has_focus();
    if is_hot {
        let fill = visuals.widgets.inactive.weak_bg_fill;
        ui.painter()
            .rect_filled(rect.shrink2(vec2(0.0, 1.0)), 4.0, fill);
    }
    let arrow = if is_hot {
        visuals.strong_text_color()
    } else {
        visuals.weak_text_color()
    };
    let openness = state.openness(ui.ctx());
    let is_mirrored = is_mirrored(ui);
    let middle = rect.center().y;
    if is_mirrored {
        paint_mirrored_arrow(
            ui.painter(),
            pos2(rect.right() - 9.0, middle),
            openness,
            arrow,
        );
    } else {
        paint_arrow(
            ui.painter(),
            pos2(rect.left() + 9.0, middle),
            openness,
            arrow,
        );
    }

    // Places are as from left to right, and moved to the other side where they are used.
    let mut end = rect.right() - 2.0;
    let mut is_reset = false;
    if can_reset {
        let (reset_text, hint) = section_reset_presentation(localization, &name);
        let button = egui::Button::new(reset_text)
            .small()
            .wrap_mode(TextWrapMode::Extend)
            .frame_when_inactive(false);
        let size = vec2(50.0, height - 8.0);
        let place = Align2::RIGHT_CENTER.anchor_size(pos2(end, middle), size);
        end = place.left() - 6.0;
        let place = in_reading_direction(place, rect, is_mirrored);
        // On top of the title, so that nothing below moves when it appears.
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(place));
        let button = child.add_sized(size, button);
        is_reset = button.on_hover_text(hint).clicked();
    }
    let start = rect.left() + 21.0;
    let space = (end - start - 12.0).max(0.0);
    let wrap = Some(TextWrapMode::Truncate);
    let text = title.strong().into_galley(ui, wrap, space, TextStyle::Body);
    let place = Align2::LEFT_CENTER.anchor_size(pos2(start, middle), text.size());
    let dot = Rect::from_center_size(pos2(place.right() + 8.0, middle), Vec2::ZERO);
    let place = in_reading_direction(place, rect, is_mirrored);
    ui.painter()
        .galley(place.min, text, visuals.strong_text_color());
    if can_reset {
        let dot = in_reading_direction(dot, rect, is_mirrored).center();
        ui.painter()
            .circle_filled(dot, 2.5, visuals.selection.bg_fill);
    }

    let body = state.show_body_unindented(ui, |ui| {
        let inner = content(ui);
        ui.add_space(8.0);
        inner
    });
    state.store(ui.ctx());
    SectionOutput {
        is_reset,
        is_fully_open: openness >= 1.0,
        body: body.map(|body| body.inner),
    }
}

/// An arrow that points to the right if something is closed, and down if it is open.
pub fn paint_arrow(
    painter: &egui::Painter,
    center: egui::Pos2,
    openness: f32,
    color: egui::Color32,
) {
    paint_arrow_to(painter, center, openness, color, 1.0);
}

/// The same for text from right to left: it points to the left if closed.
fn paint_mirrored_arrow(
    painter: &egui::Painter,
    center: egui::Pos2,
    openness: f32,
    color: egui::Color32,
) {
    paint_arrow_to(painter, center, openness, color, -1.0);
}

/// `side` is 1 for an arrow to the right, and -1 for one to the left.
fn paint_arrow_to(
    painter: &egui::Painter,
    center: egui::Pos2,
    openness: f32,
    color: egui::Color32,
    side: f32,
) {
    let turn = egui::emath::Rot2::from_angle(openness * std::f32::consts::FRAC_PI_2);
    let points = [(-1.8, -3.6), (1.8, 0.0), (-1.8, 3.6)];
    let points = points.map(|(x, y)| {
        let turned = turn * vec2(x, y);
        center + vec2(side * turned.x, turned.y)
    });
    painter.add(Shape::line(points.to_vec(), Stroke::new(1.5_f32, color)));
}

/// A slider that uses the rest of the row, with its number at the end. It is filled from zero if
/// values can be negative. Returns whether the user changed the value.
pub fn rail(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f64,
    format: impl Fn(f64) -> String,
) -> bool {
    color_rail(ui, value, range, step, format, &[])
}

/// Like [`rail`], but the bar shows what each direction does: `colors` go evenly from its lowest to
/// its highest value. A mark at zero replaces the filled part. Without colors, it is a plain rail.
pub fn color_rail(
    ui: &mut egui::Ui,
    value: &mut f32,
    range: RangeInclusive<f32>,
    step: f64,
    format: impl Fn(f64) -> String,
    colors: &[Color32],
) -> bool {
    let space = ui.available_width() - VALUE_WIDTH - ui.spacing().item_spacing.x;
    let width = space.clamp(*SLIDER_WIDTH.start(), *SLIDER_WIDTH.end());
    let neutral = 0.0_f32.clamp(*range.start(), *range.end());
    // The slider rounds what it shows, even if the user does not touch it. That must not
    // change exact values, such as an angle that was calculated.
    let mut shown = *value;
    let slider = egui::Slider::new(&mut shown, range.clone())
        .step_by(step)
        .show_value(false)
        .trailing_fill(false);
    // Below the handle, which is painted together with the slider.
    let background = ui.painter().add(Shape::Noop);
    let rail_height = ui.spacing().slider_rail_height;
    let response = ui
        .scope(|ui| {
            ui.spacing_mut().slider_width = width;
            if !colors.is_empty() {
                ui.spacing_mut().slider_rail_height = 0.0;
            }
            ui.add(slider)
        })
        .inner;
    if colors.is_empty() {
        paint_fill(ui, response.rect, &range, neutral, shown);
    } else {
        let size = vec2(response.rect.width(), rail_height);
        let bar = Rect::from_center_size(response.rect.center(), size)
            .round_to_pixels(ui.pixels_per_point());
        let mut shapes = color_bar(bar, colors);
        if *range.start() < neutral && neutral < *range.end() {
            let x = egui::remap(neutral, range.clone(), handle_range(ui, response.rect));
            let mark = Rect::from_center_size(pos2(x, bar.center().y), vec2(2.0, bar.height()));
            let color = ui.visuals().strong_text_color();
            shapes.push(Shape::rect_filled(mark.expand2(vec2(0.0, 2.0)), 0.0, color));
        }
        ui.painter().set(background, Shape::Vec(shapes));
    }

    let speed = (f64::from(range.end() - range.start()) / f64::from(width)).max(step * 0.2);
    let mut number = f64::from(shown);
    let field = egui::DragValue::new(&mut number)
        .range(f64::from(*range.start())..=f64::from(*range.end()))
        .speed(speed)
        .custom_formatter(|value, _| format(value));
    let size = vec2(VALUE_WIDTH, ui.spacing().interact_size.y);
    let field = ui.add_sized(size, field).labelled_by(response.id);
    if field.changed() {
        shown = ((number / step).round() * step) as f32;
    }
    let is_changed = f64::from((shown - *value).abs()) > step * 0.51;
    if is_changed {
        *value = shown;
    }
    is_changed
}

/// A bar with round ends and a smooth change between colors.
fn color_bar(bar: Rect, colors: &[Color32]) -> Vec<Shape> {
    let (Some(first), Some(last)) = (colors.first(), colors.last()) else {
        return Vec::new();
    };
    let radius = bar.height() / 2.0;
    let inside = bar.shrink2(vec2(radius, 0.0));
    // The ends are circles, because a mesh has no smooth edges.
    let end = |x, color: &Color32| Shape::circle_filled(pos2(x, bar.center().y), radius, *color);
    let mut mesh = Mesh::default();
    let steps = colors.len().saturating_sub(1).max(1) as f32;
    for (index, color) in colors.iter().enumerate() {
        let x = egui::lerp(inside.x_range(), index as f32 / steps);
        mesh.colored_vertex(pos2(x, bar.top()), *color);
        mesh.colored_vertex(pos2(x, bar.bottom()), *color);
        if index > 0 {
            let corner = 2 * index as u32;
            mesh.add_triangle(corner - 2, corner - 1, corner);
            mesh.add_triangle(corner - 1, corner, corner + 1);
        }
    }
    vec![
        end(inside.left(), first),
        end(inside.right(), last),
        Shape::mesh(mesh),
    ]
}

/// Half of the width of a slider's handle.
fn handle_radius(ui: &egui::Ui, rect: Rect) -> f32 {
    let radius = rect.height() / 2.5;
    match ui.visuals().handle_shape {
        HandleShape::Circle => radius,
        HandleShape::Rect { aspect_ratio } => radius * aspect_ratio,
    }
}

/// Where the center of a slider's handle can be.
fn handle_range(ui: &egui::Ui, rect: Rect) -> egui::Rangef {
    rect.x_range().shrink(handle_radius(ui, rect))
}

/// Fill the rail between the neutral value and the handle.
fn paint_fill(ui: &egui::Ui, rect: Rect, range: &RangeInclusive<f32>, neutral: f32, value: f32) {
    let radius = handle_radius(ui, rect);
    let inside = handle_range(ui, rect);
    let place = |value| egui::remap_clamp(value, range.clone(), inside);
    let (mut start, handle) = (place(neutral), place(value));
    if neutral <= *range.start() {
        start = rect.left();
    }
    // The handle stays above it.
    let end = if handle > start {
        handle - radius
    } else {
        handle + radius
    };
    if (handle - start).abs() <= radius {
        return;
    }
    let half = ui.spacing().slider_rail_height / 2.0;
    let fill = Rect::from_two_pos(
        pos2(start, rect.center().y - half),
        pos2(end, rect.center().y + half),
    );
    let color = ui.visuals().selection.bg_fill;
    let color = if ui.is_enabled() {
        color
    } else {
        color.gamma_multiply(0.5)
    };
    ui.painter().rect_filled(fill, CornerRadius::same(1), color);
}

/// A bar that keeps related buttons together.
pub fn button_group<R>(ui: &mut egui::Ui, content: impl FnOnce(&mut egui::Ui) -> R) -> R {
    egui::Frame::new()
        .fill(ui.visuals().extreme_bg_color)
        .corner_radius(6.0)
        .inner_margin(2.0)
        .show(ui, content)
        .inner
}

/// The width of a text.
pub fn text_width(ui: &egui::Ui, text: &str, font: FontId) -> f32 {
    let color = egui::Color32::PLACEHOLDER;
    let text: Vec2 = ui.painter().layout_no_wrap(text.into(), font, color).size();
    text.x
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_showing_a_slider_keeps_the_exact_value() {
        for (exact, range) in [(1.9606, -45.0..=45.0), (0.123_456, 0.0..=1.0)] {
            let mut value = exact;
            egui::__run_test_ui(|ui| {
                let format = |value: f64| value.to_string();
                assert!(!rail(ui, &mut value, range.clone(), 0.1, format));
            });
            assert_eq!(value, exact);
        }
    }

    #[test]
    fn test_color_bar_goes_from_the_first_to_the_last_color() {
        let bar = Rect::from_min_size(egui::Pos2::ZERO, vec2(100.0, 8.0));
        assert!(color_bar(bar, &[]).is_empty());

        let colors = [Color32::BLUE, Color32::GRAY, Color32::YELLOW];
        let shapes = color_bar(bar, &colors);
        let [
            Shape::Circle(left),
            Shape::Circle(right),
            Shape::Mesh(middle),
        ] = shapes.as_slice()
        else {
            panic!("unexpected shapes: {shapes:?}");
        };
        assert_eq!((left.center.x, left.fill), (4.0, Color32::BLUE));
        assert_eq!((right.center.x, right.fill), (96.0, Color32::YELLOW));
        assert!(middle.is_valid());
        let top = middle.vertices.iter().step_by(2);
        let top: Vec<_> = top.map(|vertex| (vertex.pos.x, vertex.color)).collect();
        assert_eq!(
            top,
            [
                (4.0, Color32::BLUE),
                (50.0, Color32::GRAY),
                (96.0, Color32::YELLOW)
            ]
        );
    }

    #[test]
    fn test_showing_a_color_rail_keeps_the_exact_value() {
        let mut value = 12.345;
        egui::__run_test_ui(|ui| {
            let format = |value: f64| value.to_string();
            let colors = [Color32::GREEN, Color32::RED];
            let range = -100.0..=100.0;
            assert!(!color_rail(ui, &mut value, range, 1.0, format, &colors));
        });
        assert_eq!(value, 12.345);
    }

    /// Places of the choices of a row, in an area of 300 points that is read in `direction`.
    fn choice_places(direction: Direction) -> Vec<Rect> {
        let mut places = Vec::new();
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            let area = Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(300.0));
            let mut ui = ui.new_child(reading_area(area, direction));
            let choices = ["One", "Two"].map(|name| Segment {
                name,
                is_active: false,
                is_enabled: true,
            });
            // As at the end of a row from left to right.
            let end = egui::Layout::right_to_left(egui::Align::Center);
            ui.with_layout(end, |ui| {
                places = segments(ui, &choices).iter().map(|it| it.rect).collect();
            });
        });
        output.textures_delta.clear();
        places
    }

    #[test]
    fn test_choices_are_in_the_reading_direction() {
        let places = choice_places(Direction::Ltr);
        assert!(places[0].right() <= places[1].left());
        let places = choice_places(Direction::Rtl);
        assert!(places[1].right() <= places[0].left());
    }

    #[test]
    fn test_rows_start_where_reading_starts() {
        egui::__run_test_ui(|ui| {
            let area = Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(300.0));
            for (direction, is_first_left) in [(Direction::Ltr, true), (Direction::Rtl, false)] {
                let mut ui = ui.new_child(reading_area(area, direction));
                let (first, second) = ui
                    .horizontal(|ui| (ui.label("A").rect, ui.label("B").rect))
                    .inner;
                assert_eq!(first.left() < second.left(), is_first_left);
            }
        });
    }

    #[test]
    fn test_places_are_mirrored_within_their_area() {
        let area = Rect::from_min_size(pos2(100.0, 0.0), vec2(200.0, 20.0));
        let place = Rect::from_min_size(pos2(110.0, 5.0), vec2(30.0, 10.0));
        assert_eq!(in_reading_direction(place, area, false), place);
        let mirrored = in_reading_direction(place, area, true);
        assert_eq!(
            mirrored,
            Rect::from_min_size(pos2(260.0, 5.0), vec2(30.0, 10.0))
        );
        assert_eq!(in_reading_direction(mirrored, area, true), place);
    }

    #[test]
    fn test_choices_stay_without_a_click() {
        let mut value = 2;
        egui::__run_test_ui(|ui| {
            assert!(!segmented(ui, &mut value, &[(1, "One"), (2, "Two")]));
        });
        assert_eq!(value, 2);
    }

    #[test]
    fn test_sections_open_with_a_click_on_the_title() {
        let ctx = egui::Context::default();
        let mut rect = Rect::NOTHING;
        let mut is_shown = false;
        let mut show = |events| {
            let input = egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(300.0))),
                events,
                ..Default::default()
            };
            let mut output = ctx.run_ui(input, |ui| {
                let top = ui.next_widget_position();
                is_shown = section(ui, "a", "Title", false, true, |_| ())
                    .body
                    .is_some();
                rect = Rect::from_min_size(top, vec2(200.0, 20.0));
            });
            output.textures_delta.clear();
            (rect, is_shown)
        };
        let (rect, is_open) = show(Vec::new());
        assert!(!is_open);
        for pressed in [true, false] {
            show(vec![
                egui::Event::PointerMoved(rect.center()),
                egui::Event::PointerButton {
                    pos: rect.center(),
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ]);
        }
        assert!(show(Vec::new()).1);
    }

    #[test]
    fn section_reset_text_has_localized_and_legacy_compatibility_paths() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            section_reset_presentation(Some(&localization), "Title"),
            ("Reset".to_string(), "Undo the changes in Title".to_string())
        );
        assert_eq!(
            section_reset_presentation(None, "Title"),
            ("Reset".to_string(), "Undo the changes in Title".to_string())
        );
    }
}
