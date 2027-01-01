//! Cropping, straightening, turning, and flipping the photo.

use eframe::egui::{
    self, Color32, CursorIcon, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use lumenark_core::{Geometry, Guide, ImageId, Perspective, Upright};

use crate::app::LumenarkApp;
use crate::develop::adjustments_panel::slider_localized;
use crate::develop::mask_tools::{CanvasTool, draw_line_with_shadow};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::screens::map::{ScreenMap, rect_within};
use crate::tasks::{TaskError, TaskResult};
use crate::theme;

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

    /// The display name in the active catalog. Fixed ratios stay raw numeric
    /// readouts; only the worded ones come from the catalog.
    fn name(self, localization: &Localizer, is_upright: bool) -> String {
        match self {
            Self::Free => localization.text(MessageId::DevelopCropRatioFree),
            Self::Original => localization.text(MessageId::DevelopCropRatioOriginal),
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
    /// Lines that the user drew along what should be vertical or horizontal.
    pub guides: Vec<Guide>,
    /// Whether lines are being searched.
    is_searching: bool,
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
            // The search goes on.
            is_searching: self.is_searching,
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
                let ratio = self
                    .ratio
                    .value(self.is_upright, geometry, photo)
                    .or_else(|| drag.ratio().filter(|_| ui.input(|i| i.modifiers.shift)));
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

    /// The crop that the user chose, before it was reduced to fit.
    fn wanted_for(&self, current: &Geometry, photo: [u32; 2]) -> Geometry {
        self.wanted
            .filter(|_| self.last == Some(*current))
            .unwrap_or_else(|| wanted_by(current, photo))
    }

    /// Show the settings. Returns the new geometry if the user changed it.
    fn ui_settings(
        &mut self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        geometry: &Geometry,
        photo: [u32; 2],
    ) -> Option<Geometry> {
        // Something else changed the crop.
        let last = self.last.replace(*geometry);
        if last != Some(*geometry) {
            self.wanted = Some(wanted_by(geometry, photo));
            if last.is_some_and(|last| !has_same_lines(&last, geometry)) {
                self.guides.clear();
            }
        }
        let mut wanted = self.wanted.unwrap_or(*geometry);
        let before = wanted;

        let previous = (self.ratio, self.is_upright);
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::DevelopCropRatioLabel));
            let ratios = egui::ComboBox::from_id_salt("crop ratio")
                .width(84.0)
                .selected_text(self.ratio.name(localization, self.is_upright))
                .show_ui(ui, |ui| {
                    for ratio in Ratio::ALL {
                        let name = ratio.name(localization, self.is_upright);
                        ui.selectable_value(&mut self.ratio, ratio, name);
                    }
                });
            if self.ratio == Ratio::Free {
                ratios
                    .response
                    .on_hover_text(localization.text(MessageId::DevelopCropRatioFreeHint));
            }
            if ui
                .add_enabled(
                    self.ratio != Ratio::Free,
                    egui::Button::new(localization.text(MessageId::DevelopCropSwap)),
                )
                .on_hover_text(localization.text(MessageId::DevelopCropSwapHint))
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
        slider_localized(
            ui,
            localization,
            MessageId::DevelopCropStraighten,
            &MessageArgs::new(),
            &mut wanted.angle,
            (Geometry::ANGLE_RANGE, 0.0),
            0.1,
            |angle| format!("{angle:.1}°"),
        );

        let percent = |value: f64| format!("{value:.0}");
        let range = (Perspective::RANGE, 0.0);
        let Perspective {
            vertical,
            horizontal,
        } = &mut wanted.perspective;
        slider_localized(
            ui,
            localization,
            MessageId::DevelopCropPerspectiveVertical,
            &MessageArgs::new(),
            vertical,
            range.clone(),
            1.0,
            percent,
        );
        slider_localized(
            ui,
            localization,
            MessageId::DevelopCropPerspectiveHorizontal,
            &MessageArgs::new(),
            horizontal,
            range,
            1.0,
            percent,
        );

        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            for (name, help, clockwise) in [
                (
                    MessageId::DevelopCropTurnLeft,
                    MessageId::DevelopCropTurnLeftHint,
                    false,
                ),
                (
                    MessageId::DevelopCropTurnRight,
                    MessageId::DevelopCropTurnRightHint,
                    true,
                ),
            ] {
                if ui
                    .button(localization.text(name))
                    .on_hover_text(localization.text(help))
                    .clicked()
                {
                    wanted.turn(clockwise);
                    self.is_upright = !self.is_upright;
                }
            }
            if ui
                .button(localization.text(MessageId::DevelopCropFlip))
                .on_hover_text(localization.text(MessageId::DevelopCropFlipHint))
                .clicked()
            {
                wanted.flip();
            }
            if ui
                .button(localization.text(MessageId::DevelopCropReset))
                .on_hover_text(localization.text(MessageId::DevelopCropResetHint))
                .clicked()
            {
                wanted = Geometry::default();
                self.start(&wanted, photo);
            }
        });

        (wanted != before).then(|| {
            self.wanted = Some(wanted);
            fit(&wanted, photo)
        })
    }
}

/// Whether lines have the same directions, so that only the crop differs. Otherwise, lines that
/// the user drew no longer describe the photo.
fn has_same_lines(a: &Geometry, b: &Geometry) -> bool {
    let whole = Geometry::default();
    let without_crop = |geometry: &Geometry| Geometry {
        center: whole.center,
        size: whole.size,
        ..*geometry
    };
    without_crop(a) == without_crop(b)
}

/// Reduce the crop until it is inside the photo. If the user wants all of it, use the largest
/// crop there is. With a corrected perspective, its center is elsewhere.
fn fit(wanted: &Geometry, photo: [u32; 2]) -> Geometry {
    if is_whole(wanted) && !wanted.perspective.is_neutral() {
        wanted.largest(photo)
    } else {
        wanted.fitted(photo)
    }
}

fn is_whole(geometry: &Geometry) -> bool {
    let whole = Geometry::default();
    geometry.center == whole.center && geometry.size == whole.size
}

/// The crop that the user wanted when this is what they got.
fn wanted_by(geometry: &Geometry, photo: [u32; 2]) -> Geometry {
    const CLOSE: f32 = 1e-3;

    let whole = Geometry {
        center: [0.5; 2],
        size: [1.0; 2],
        ..*geometry
    };
    let largest = fit(&whole, photo);
    let is_close = |a: [f32; 2], b: [f32; 2]| (0..2).all(|i| (a[i] - b[i]).abs() < CLOSE);
    if is_close(largest.center, geometry.center) && is_close(largest.size, geometry.size) {
        whole
    } else {
        *geometry
    }
}

impl Drag {
    /// Width divided by height before the drag.
    fn ratio(&self) -> Option<f32> {
        self.rect.is_positive().then(|| self.rect.aspect_ratio())
    }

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
    // What is smaller already does not grow by itself.
    let least = Vec2::splat(shown.size().max_elem() * MIN_SIDE).min(rect.size());
    let [right, bottom] = grip.map(f32::from);
    let mut size = vec2(
        (rect.width() + offset.x * right).max(least.x),
        (rect.height() + offset.y * bottom).max(least.y),
    );
    if let Some(ratio) = ratio {
        let width = match grip {
            [0, _] => size.y * ratio,
            [_, 0] => size.x,
            _ => size.x.max(size.y * ratio),
        }
        .max(least.x)
        .max(least.y * ratio);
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

/// Cover what is not part of a photo that is no longer a rectangle.
pub fn hide_empty_corners(ui: &egui::Ui, shown: Rect, map: &ScreenMap) {
    let corners = map.corners();
    let center = map.to_screen([0.5; 2]);
    let color = theme::canvas_color(ui.ctx());
    // The edges of the photo would shine through otherwise.
    let shown = shown.expand(1.0);
    for (index, from) in corners.iter().enumerate() {
        let to = corners[(index + 1) % 4];
        let outside = beyond(shown, [*from, to], center);
        if outside.len() > 2 {
            ui.painter()
                .add(Shape::convex_polygon(outside, color, Stroke::NONE));
        }
    }
}

/// The part of a rectangle on the other side of a line than `inside`.
fn beyond(rect: Rect, [from, to]: [Pos2; 2], inside: Pos2) -> Vec<Pos2> {
    let across = (to - from).rot90().normalized();
    let across = if across.dot(inside - from) > 0.0 {
        -across
    } else {
        across
    };
    let distance = |point: Pos2| across.dot(point - from);
    let corners = [
        rect.left_top(),
        rect.right_top(),
        rect.right_bottom(),
        rect.left_bottom(),
    ];
    let mut result = Vec::new();
    for (index, corner) in corners.iter().enumerate() {
        let next = corners[(index + 1) % 4];
        let (here, there) = (distance(*corner), distance(next));
        if here > 0.0 {
            result.push(*corner);
        }
        if (here > 0.0) != (there > 0.0) {
            result.push(corner.lerp(next, here / (here - there)));
        }
    }
    result
}

/// The guide for a line on the screen, vertical or horizontal, whichever is closer. `None` if
/// the line is too short.
fn guide(map: &ScreenMap, [from, to]: [Pos2; 2]) -> Option<Guide> {
    let line = to - from;
    (line.length() >= 20.0).then(|| Guide {
        ends: [map.to_photo(from), map.to_photo(to)],
        is_vertical: line.y.abs() > line.x.abs(),
    })
}

impl LumenarkApp {
    /// Straighten the photo by one more line.
    fn add_guide(&mut self, guide: Guide, geometry: &Geometry, photo: [u32; 2]) {
        let mut guides = self.crop_tool.guides.clone();
        guides.push(guide);
        let upright = Upright::for_guides(&guides);
        if let Some(aligned) = geometry.aligned(&guides, upright, photo) {
            self.straighten(&aligned);
            self.crop_tool.guides = guides;
        } else {
            self.show_message(
                MessageId::DevelopStatusCropLineTooStrong,
                &MessageArgs::new(),
            );
        }
    }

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
            let before = session.graph().geometry;
            session.set_geometry(geometry);
            let after = session.graph().geometry;
            self.crop_tool.last = Some(after);
            if !has_same_lines(&before, &after) {
                self.crop_tool.guides.clear();
            }
            self.mark_edits_dirty();
        }
    }

    /// Render the settings of the crop tool.
    pub(crate) fn ui_crop_settings(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let localization = self.localization.clone();
        let geometry = session.graph().geometry;
        let photo = session.photo_size();
        if let Some(geometry) = self
            .crop_tool
            .ui_settings(ui, &localization, &geometry, photo)
        {
            self.set_geometry(geometry);
        }
        self.ui_upright(ui);
        ui.add_space(8.0);
        ui.horizontal(|ui| {
            if ui
                .button(localization.text(MessageId::DevelopDone))
                .on_hover_text(localization.text(MessageId::DevelopCropDoneHint))
                .clicked()
            {
                self.choose_tool(CanvasTool::None);
            }
            let [width, height] = self.session.as_ref().map_or([0; 2], |s| s.size());
            // The pixel dimensions are a raw numeric readout and stay verbatim.
            ui.weak(format!("{width} × {height}"));
        });
    }

    /// Render the ways to correct converging lines.
    fn ui_upright(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.add_space(8.0);
        ui.strong(localization.text(MessageId::DevelopCropStraightenByLines));
        ui.add_space(4.0);
        let mut chosen = None;
        ui.add_enabled_ui(!self.crop_tool.is_searching, |ui| {
            ui.horizontal_wrapped(|ui| {
                // The stable select keys of the upright corrections.
                for (upright, key) in [
                    (Upright::Level, "level"),
                    (Upright::Vertical, "vertical"),
                    (Upright::Full, "full"),
                ] {
                    let args = MessageArgs::new().with("upright", key);
                    let name = localization.format(MessageId::DevelopCropUprightName, &args);
                    let help = localization.format(MessageId::DevelopCropUprightHint, &args);
                    if ui.button(name).on_hover_text(help).clicked() {
                        chosen = Some(upright);
                    }
                }
            });
        });
        if let Some(upright) = chosen {
            self.search_upright(ui.ctx(), upright);
        }
        ui.horizontal_wrapped(|ui| {
            let is_drawing = self.mask_tools.tool == CanvasTool::Guides;
            let draw = ui
                .selectable_label(
                    is_drawing,
                    localization.text(MessageId::DevelopCropDrawLines),
                )
                .on_hover_text(localization.text(MessageId::DevelopCropDrawLinesHint));
            if draw.clicked() {
                self.mask_tools.tool = if is_drawing {
                    CanvasTool::Crop
                } else {
                    CanvasTool::Guides
                };
            }
            let has_lines = !self.crop_tool.guides.is_empty();
            let remove = ui
                .add_enabled(
                    has_lines,
                    egui::Button::new(localization.text(MessageId::DevelopCropRemoveLines)),
                )
                .on_hover_text(localization.text(MessageId::DevelopCropRemoveLinesHint));
            if remove.clicked() {
                self.crop_tool.guides.clear();
            }
        });
    }

    fn search_upright(&mut self, ctx: &egui::Context, upright: Upright) {
        let Some(session) = &self.session else { return };
        let search = session.upright_search(upright);
        let id = session.image_ref().id;
        self.crop_tool.is_searching = true;
        self.show_message(MessageId::DevelopStatusLookingForLines, &MessageArgs::new());
        self.tasks.run(
            ctx,
            move || search.run(),
            move |result| TaskResult::Upright { id, result },
        );
    }

    /// Straighten the photo as found, unless the user opened another one.
    pub(crate) fn finish_upright(&mut self, id: ImageId, result: Result<Geometry, TaskError>) {
        self.crop_tool.is_searching = false;
        let Some(session) = &self.session else { return };
        if session.image_ref().id != id {
            return;
        }
        match result {
            Ok(found) => {
                self.straighten(&found);
                self.show_message(
                    MessageId::DevelopStatusPhotoStraightened,
                    &MessageArgs::new(),
                );
            }
            Err(e) => self.show_task_error(MessageId::DevelopErrorNothingChanged, e.as_ref()),
        }
    }

    /// Use the angle and perspective of `found`, and keep the crop as well as possible.
    fn straighten(&mut self, found: &Geometry) {
        let Some(session) = &self.session else { return };
        let photo = session.photo_size();
        let current = session.graph().geometry;
        let wanted = Geometry {
            angle: found.angle,
            perspective: found.perspective,
            ..self.crop_tool.wanted_for(&current, photo)
        };
        self.set_geometry(fit(&wanted, photo));
        self.crop_tool.wanted = Some(wanted);
    }

    /// Let the user change the crop on the photo, or draw lines that should be straight.
    pub(crate) fn ui_crop(&mut self, ui: &mut egui::Ui, area: Rect, shown: Rect, map: &ScreenMap) {
        let Some(session) = &self.session else { return };
        let geometry = session.graph().geometry;
        let photo = session.photo_size();
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
        ui.set_clip_rect(area);
        hide_empty_corners(&ui, shown, map);

        if self.mask_tools.tool == CanvasTool::Guides {
            draw_crop(&ui, shown, rect_within(shown, geometry.rect(photo)));
            for guide in &self.crop_tool.guides {
                let [from, to] = guide.ends.map(|end| map.to_screen(end));
                draw_line_with_shadow(&ui, from, to);
            }
            if let Some(line) = self.mask_tools.drag_line(&ui, area) {
                draw_line_with_shadow(&ui, line.from, line.to);
                if line.is_finished
                    && let Some(guide) = guide(map, [line.from, line.to])
                {
                    self.add_guide(guide, &geometry, photo);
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

    /// A photo in a window without anything else, cropped with the pointer.
    struct Cropping {
        ctx: egui::Context,
        tool: CropTool,
        geometry: Geometry,
    }

    impl Cropping {
        const PHOTO: [u32; 2] = [600, 400];

        /// The crop is a quarter of the photo, in its middle, with another ratio.
        fn new(ratio: Ratio) -> Self {
            let tool = CropTool {
                ratio,
                ..CropTool::default()
            };
            let mut cropping = Self {
                ctx: egui::Context::default(),
                tool,
                geometry: Geometry {
                    size: [0.25, 0.5],
                    ..Geometry::default()
                },
            };
            cropping.frame(Vec::new());
            cropping
        }

        /// The crop on the screen.
        fn crop(&self) -> Rect {
            rect_within(SHOWN, self.geometry.rect(Self::PHOTO))
        }

        fn frame(&mut self, events: Vec<egui::Event>) -> Rect {
            let input = egui::RawInput {
                screen_rect: Some(SHOWN),
                events,
                ..Default::default()
            };
            let (tool, geometry) = (&mut self.tool, &mut self.geometry);
            let mut output = self.ctx.run_ui(input, |ui| {
                if let Some(changed) = tool.ui_canvas(ui, SHOWN, geometry, Self::PHOTO) {
                    *geometry = changed;
                }
            });
            output.textures_delta.clear(); // `egui` panics if they are dropped unused
            self.crop()
        }

        fn button(&mut self, pos: Pos2, pressed: bool) -> Rect {
            self.frame(vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: self.ctx.input(|i| i.modifiers),
                },
            ])
        }

        fn move_to(&mut self, pos: Pos2) -> Rect {
            self.frame(vec![egui::Event::PointerMoved(pos)])
        }

        /// Press or release Shift without moving the pointer.
        fn hold_shift(&mut self, shift: bool) -> Rect {
            let modifiers = egui::Modifiers {
                shift,
                ..egui::Modifiers::NONE
            };
            self.frame(vec![egui::Event::ModifiersChanged(modifiers)])
        }
    }

    fn assert_near(actual: Rect, expected: Rect) {
        let is_near = (actual.min - expected.min).length() < 0.1
            && (actual.max - expected.max).length() < 0.1;
        assert!(is_near, "{actual:?} is not {expected:?}");
    }

    #[test]
    fn test_shift_keeps_the_ratio_of_the_crop() {
        for grip in grips().into_iter().skip(1) {
            let mut cropping = Cropping::new(Ratio::Free);
            let before = cropping.crop();
            let [right, bottom] = grip.map(f32::from);
            let from = before.center() + before.size() / 2.0 * vec2(right, bottom);
            cropping.hold_shift(true);
            cropping.button(from, true);
            let to = from + vec2(right * 30.0, bottom * 10.0);
            cropping.move_to(to);
            let after = cropping.button(to, false);

            assert!(after.width() > before.width() + 5.0, "{grip:?}: {after:?}");
            let (ratio, expected) = (after.aspect_ratio(), before.aspect_ratio());
            assert!((ratio - expected).abs() < 1e-3, "{grip:?}: {ratio}");
            // What is opposite stays where it was.
            let opposite = |rect: Rect| rect.center() - rect.size() / 2.0 * vec2(right, bottom);
            let moved = opposite(after) - opposite(before);
            assert!(moved.length() < 0.1, "{grip:?}: {moved:?}");
        }
    }

    #[test]
    fn test_shift_works_during_a_drag() {
        let mut cropping = Cropping::new(Ratio::Free);
        let before = cropping.crop();
        let to = before.max + vec2(30.0, 0.0);
        let free = Rect::from_min_max(before.min, to);
        let kept = Rect::from_min_size(
            before.min,
            before.size() * (to.x - before.min.x) / before.width(),
        );

        cropping.button(before.max, true);
        assert_near(cropping.move_to(to), free);
        // The ratio from before the drag, and not the one it has now.
        assert_near(cropping.hold_shift(true), kept);
        assert_near(cropping.hold_shift(false), free);
        cropping.hold_shift(true);
        assert_near(cropping.button(to, false), kept);
    }

    #[test]
    fn test_shift_stops_at_the_edge_and_keeps_the_ratio() {
        let mut cropping = Cropping::new(Ratio::Free);
        let before = cropping.crop();
        cropping.hold_shift(true);
        cropping.button(before.max, true);
        let after = cropping.move_to(SHOWN.max + vec2(500.0, 500.0));
        assert!((after.bottom() - SHOWN.bottom()).abs() < 0.1, "{after:?}");
        assert!((after.aspect_ratio() - before.aspect_ratio()).abs() < 1e-3);
    }

    #[test]
    fn test_shift_changes_nothing_else() {
        // A chosen ratio is kept as without Shift.
        let drag = |ratio, shift, from: fn(Rect) -> Pos2| {
            let mut cropping = Cropping::new(ratio);
            let from = from(cropping.crop());
            cropping.hold_shift(shift);
            cropping.button(from, true);
            cropping.move_to(from + vec2(20.0, 7.0))
        };
        let square = Ratio::Fixed(1, 1);
        let corner = drag(square, true, |crop| crop.max);
        assert_eq!(corner, drag(square, false, |crop| crop.max));
        assert!((corner.aspect_ratio() - 1.0).abs() < 1e-3);
        // Moving the crop still follows the pointer.
        let moved = drag(Ratio::Free, true, |crop| crop.center());
        assert_eq!(moved, drag(Ratio::Free, false, |crop| crop.center()));
    }

    #[test]
    fn test_narrow_crops_keep_their_ratio() {
        // Lower than the smallest side that a crop gets by dragging.
        let rect = Rect::from_min_max(pos2(0.0, 100.0), pos2(300.0, 105.0));
        let ratio = Some(rect.aspect_ratio());
        let moved = |offset| moved_rect(rect, [1, 1], offset, ratio, SHOWN);
        assert_near(moved(Vec2::ZERO), rect);
        // A strip cannot get even lower.
        assert_near(moved(vec2(-90.0, -3.0)), rect);
        let strip = Rect::from_min_max(pos2(0.0, 100.0), pos2(300.0, 120.0));
        let ratio = Some(strip.aspect_ratio());
        for grip in [[1, 1], [1, 0]] {
            let smallest = moved_rect(strip, grip, vec2(-500.0, -500.0), ratio, SHOWN);
            assert!(
                (smallest.size() - vec2(135.0, 9.0)).length() < 0.1,
                "{grip:?}: {smallest:?}"
            );
        }
        let column = Rect::from_min_max(pos2(100.0, 0.0), pos2(120.0, 200.0));
        let ratio = Some(column.aspect_ratio());
        let smallest = moved_rect(column, [0, 1], vec2(0.0, -500.0), ratio, SHOWN);
        assert!(
            (smallest.size() - vec2(9.0, 90.0)).length() < 0.1,
            "{smallest:?}"
        );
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
    fn test_guides() {
        let map = ScreenMap::new(SHOWN, &Geometry::default(), [600, 400]);
        let steep = guide(&map, [pos2(60.0, 20.0), pos2(75.0, 180.0)]).unwrap();
        assert!(steep.is_vertical);
        assert_eq!(steep.ends, [[0.2, 0.1], [0.25, 0.9]]);
        assert_eq!(guide(&map, [pos2(5.0, 5.0), pos2(9.0, 5.0)]), None);
    }

    #[test]
    fn test_whole_photo_grows_again() {
        let photo = [600, 400];
        let mut wanted = Geometry::default();
        wanted.perspective.vertical = 40.0;
        let fitted = fit(&wanted, photo);
        assert!(!is_whole(&fitted));
        // Opening the tool again still knows that the user wants all of it.
        assert_eq!(wanted_by(&fitted, photo), wanted);
        let smaller = Geometry {
            size: [0.4, 0.4],
            ..fitted
        };
        assert_eq!(wanted_by(&smaller, photo), smaller);
    }

    #[test]
    fn test_only_the_crop_keeps_drawn_lines() {
        let geometry = Geometry::default();
        let mut other = geometry;
        other.size = [0.5; 2];
        assert!(has_same_lines(&geometry, &other));
        other.turn(true);
        assert!(!has_same_lines(&geometry, &other));
    }

    #[test]
    fn test_covering_what_is_outside() {
        let line = [pos2(0.0, 50.0), pos2(300.0, 50.0)];
        let above = beyond(SHOWN, line, pos2(150.0, 100.0));
        assert_eq!(
            Rect::from_points(&above),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(300.0, 50.0))
        );
        let below = beyond(SHOWN, line, pos2(150.0, 0.0));
        assert_eq!(Rect::from_points(&below).top(), 50.0);
        let far = [pos2(-9.0, 0.0), pos2(-9.0, 200.0)];
        assert_eq!(beyond(SHOWN, far, pos2(150.0, 100.0)), []);
    }

    #[test]
    fn ratio_names_match_the_previous_english() {
        let localization = Localizer::bootstrap();
        assert_eq!(Ratio::Free.name(&localization, false), "Free");
        assert_eq!(Ratio::Original.name(&localization, false), "Original");
        // Fixed ratios stay raw numeric readouts, in both orientations.
        assert_eq!(Ratio::Fixed(1, 1).name(&localization, false), "1 : 1");
        assert_eq!(Ratio::Fixed(16, 9).name(&localization, false), "16 : 9");
        assert_eq!(Ratio::Fixed(16, 9).name(&localization, true), "9 : 16");
        assert_eq!(Ratio::Fixed(5, 4).name(&localization, true), "4 : 5");
    }

    #[test]
    fn upright_select_keys_match_the_previous_english() {
        let localization = Localizer::bootstrap();
        // The hints are complete messages; the previous ", by lines that are
        // found in it" suffix is part of each branch.
        for (key, name, hint) in [
            (
                "level",
                "Level",
                "Only rotate the photo, by lines that are found in it",
            ),
            (
                "vertical",
                "Vertical",
                "Make walls and other vertical lines parallel, by lines that are found in it",
            ),
            (
                "full",
                "Full",
                "Make vertical and horizontal lines parallel, by lines that are found in it",
            ),
        ] {
            let args = MessageArgs::new().with("upright", key);
            assert_eq!(
                localization.format(MessageId::DevelopCropUprightName, &args),
                name,
                "{key}"
            );
            assert_eq!(
                localization.format(MessageId::DevelopCropUprightHint, &args),
                hint,
                "{key}"
            );
        }
    }

    #[test]
    fn exact_english_for_the_crop_texts() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopCropRatioLabel, "Ratio"),
            (MessageId::DevelopCropRatioFree, "Free"),
            (
                MessageId::DevelopCropRatioFreeHint,
                "Hold Shift while dragging to keep the ratio of the crop",
            ),
            (MessageId::DevelopCropRatioOriginal, "Original"),
            (MessageId::DevelopCropSwap, "Swap"),
            (MessageId::DevelopCropSwapHint, "Swap width and height"),
            (MessageId::DevelopCropStraighten, "Straighten"),
            (MessageId::DevelopCropPerspectiveVertical, "Vertical"),
            (MessageId::DevelopCropPerspectiveHorizontal, "Horizontal"),
            (MessageId::DevelopCropTurnLeft, "⟲ Left"),
            (
                MessageId::DevelopCropTurnLeftHint,
                "Turn by 90° counterclockwise",
            ),
            (MessageId::DevelopCropTurnRight, "⟳ Right"),
            (MessageId::DevelopCropTurnRightHint, "Turn by 90° clockwise"),
            (MessageId::DevelopCropFlip, "Flip"),
            (MessageId::DevelopCropFlipHint, "Swap left and right"),
            (MessageId::DevelopCropReset, "Reset"),
            (
                MessageId::DevelopCropResetHint,
                "Show the whole photo as it was taken",
            ),
            (MessageId::DevelopDone, "Done"),
            (
                MessageId::DevelopCropDoneHint,
                "Close the crop tool (Enter)",
            ),
            (
                MessageId::DevelopCropStraightenByLines,
                "Straighten by lines",
            ),
            (MessageId::DevelopCropDrawLines, "Draw lines"),
            (
                MessageId::DevelopCropDrawLinesHint,
                "Draw along edges that should be vertical or horizontal. One line rotates the photo. Two of a kind also correct the perspective",
            ),
            (MessageId::DevelopCropRemoveLines, "Remove lines"),
            (
                MessageId::DevelopCropRemoveLinesHint,
                "The photo stays as it is",
            ),
            (
                MessageId::DevelopStatusCropLineTooStrong,
                "This line would need a correction that is too strong",
            ),
            (
                MessageId::DevelopStatusLookingForLines,
                "Looking for lines…",
            ),
            (
                MessageId::DevelopStatusPhotoStraightened,
                "Photo straightened",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }

    #[test]
    fn structured_errors_map_and_keep_their_fallback() {
        use crate::app::service_error_message;
        use lumenark_services::ServiceError;

        // NoLines is now mapped to its shared message, byte-identical to the
        // previous raw Display output.
        let (id, args) = service_error_message(
            MessageId::DevelopErrorNothingChanged,
            &ServiceError::NoLines,
        );
        assert_eq!(id, MessageId::ErrorNoLines);
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.format(id, &args.as_args()),
            "There are not enough clear lines. Draw some along walls or edges"
        );
        // A deferred variant keeps the operation's registered wrapper with the
        // raw diagnostic as technical details, byte-identical to the previous
        // "Nothing changed: {error}" text.
        let deferred = ServiceError::Template(lumenark_core::CoreError::InvalidComment(
            "bad comment".into(),
        ));
        let (id, args) = service_error_message(MessageId::DevelopErrorNothingChanged, &deferred);
        assert_eq!(id, MessageId::DevelopErrorNothingChanged);
        assert_eq!(
            localization.format(id, &args.as_args()),
            format!("Nothing changed: {}", deferred)
        );
        // A mapped structured error keeps its shared mapping.
        let (id, _) = service_error_message(
            MessageId::DevelopErrorNothingChanged,
            &ServiceError::PhotoMissing,
        );
        assert_eq!(id, MessageId::ErrorPhotoMissing);
    }

    #[test]
    fn the_crop_status_rerenders_from_its_source() {
        use crate::localization::StatusMessage;

        let localization = Localizer::bootstrap();
        let mut status = StatusMessage::localized(
            &localization,
            MessageId::DevelopStatusPhotoStraightened,
            &MessageArgs::new(),
            false,
        );
        assert_eq!(status.text(), "Photo straightened");
        status.reload(&localization);
        assert_eq!(status.text(), "Photo straightened");
    }
}
