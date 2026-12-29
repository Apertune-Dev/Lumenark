//! Repairing blemishes and red eyes directly on the photo, and the settings for it.

use eframe::egui::{
    self, Color32, CursorIcon, Event, PointerButton, Pos2, Rect, Sense, Stroke, Vec2, ViewportId,
};
use lumenark_core::{Repair, RepairKind};
use lumenark_services::{
    RepairPlace, RepairSettings, add_repair, clear_repairs, find_other_source, middle_of,
    move_repair, move_repair_source, remove_repair, set_repair_settings,
};

use crate::app::LumenarkApp;
use crate::develop::adjustments_panel::slider_localized;
use crate::develop::mask_tools::{CanvasTool, draw_line_with_shadow};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::screens::map::ScreenMap;
use crate::shortcuts::ShortcutAction;

/// Smallest radius around a repair that reacts to the pointer, in points.
const LEAST_REACH: f32 = 8.0;
const SELECTED: Color32 = Color32::from_rgb(90, 170, 255);
/// How much one key press changes the size.
const SIZE_FACTOR: f32 = 1.15;

/// Settings for new repairs, and the repair that is changed.
#[derive(Default)]
pub struct RepairTool {
    settings: RepairSettings,
    selected: Option<usize>,
    /// The path that the user is painting, on the shown photo.
    painted: Vec<[f32; 2]>,
    /// The window in which that happens.
    painted_in: Option<ViewportId>,
    /// Where a dragged repair is, seen from the pointer.
    grab_offset: Vec2,
}

/// What the user did with a repair on the photo.
enum Action {
    Select(usize),
    Move(usize, Pos2),
    MoveSource(usize, Pos2),
    Add(Vec<[f32; 2]>),
}

impl RepairTool {
    pub fn select(&mut self, index: Option<usize>) {
        self.selected = index;
        self.painted.clear();
    }

    /// End a path without a release, for example because its window is gone.
    pub fn stop_painting(&mut self) {
        self.painted.clear();
        self.painted_in = None;
    }

    /// Show the size of new repairs at a position of the photo.
    pub fn draw_pointer(&self, ui: &egui::Ui, map: &ScreenMap, position: [f32; 2]) {
        let radius = map.radius_at(position, self.settings.radius);
        draw_outline(ui, &[map.to_screen(position)], radius, Color32::WHITE);
    }

    /// Show all repairs and let the user change them.
    fn ui(
        &mut self,
        ui: &egui::Ui,
        area: Rect,
        map: &ScreenMap,
        places: &[RepairPlace],
        radii: &[f32],
    ) -> Option<Action> {
        // Repairs are added later, so they are above and get the clicks.
        let mut action = self.paint(ui, area, map);
        let mut is_over_repair = false;
        let handle = |path: &[[f32; 2]], radius: f32| {
            path.get(middle_of(path)).map(|point| {
                let center = map.to_screen(*point);
                let reach = map.radius_at(*point, radius).max(LEAST_REACH);
                (
                    center,
                    Rect::from_center_size(center, Vec2::splat(2.0 * reach)),
                )
            })
        };
        for (index, (place, radius)) in places.iter().zip(radii).enumerate() {
            let is_selected = self.selected == Some(index);
            let parts = [(&place.area, false), (&place.source, true)];
            for (path, is_source) in parts {
                if is_source && !is_selected {
                    continue;
                }
                let Some((center, reach)) = handle(path, *radius) else {
                    continue;
                };
                let id = ui.scope_id().with(("repair", index, is_source));
                let response = ui
                    .interact(reach, id, Sense::click_and_drag())
                    .on_hover_and_drag_cursor(CursorIcon::Grab);
                is_over_repair |= response.contains_pointer() || response.dragged();
                if response.drag_started_by(PointerButton::Primary)
                    && let Some(origin) = ui.input(|i| i.pointer.press_origin())
                {
                    self.grab_offset = center - origin;
                }
                if response.dragged_by(PointerButton::Primary)
                    && let Some(pointer) = response.interact_pointer_pos()
                {
                    let target = pointer + self.grab_offset;
                    action = Some(if is_source {
                        Action::MoveSource(index, target)
                    } else {
                        Action::Move(index, target)
                    });
                } else if response.clicked() {
                    action = Some(Action::Select(index));
                }
            }
        }

        for (index, (place, radius)) in places.iter().zip(radii).enumerate() {
            let radius_of = |path: &[[f32; 2]]| {
                let middle = path.get(middle_of(path));
                middle.map_or(0.0, |point| map.radius_at(*point, *radius))
            };
            let radius = radius_of(&place.area);
            let on_screen =
                |path: &[[f32; 2]]| path.iter().map(|p| map.to_screen(*p)).collect::<Vec<_>>();
            let (path, source) = (on_screen(&place.area), on_screen(&place.source));
            if self.selected != Some(index) {
                draw_outline(ui, &path, radius, Color32::from_white_alpha(170));
                continue;
            }
            let middle = middle_of(&place.area);
            if let (Some(from), Some(to)) = (source.get(middle), path.get(middle)) {
                draw_arrow(ui, *from, *to, radius);
            }
            draw_outline(ui, &source, radius_of(&place.source), Color32::WHITE);
            draw_outline(ui, &path, radius, SELECTED);
        }

        let radius = |at: Pos2| map.radius_at(map.to_photo(at), self.settings.radius);
        let painted: Vec<_> = self.painted.iter().map(|p| map.to_screen(*p)).collect();
        if let Some(last) = painted.last() {
            draw_outline(ui, &painted, radius(*last), SELECTED);
        }
        let pointer = ui.input(|i| i.pointer.hover_pos());
        if let Some(pointer) = pointer.filter(|pointer| area.contains(*pointer))
            && !is_over_repair
        {
            draw_outline(ui, &[pointer], radius(pointer), Color32::WHITE);
        }
        action
    }

    /// Let the user click or paint. Returns the path once it is complete.
    fn paint(&mut self, ui: &egui::Ui, area: Rect, map: &ScreenMap) -> Option<Action> {
        let response = ui
            .interact(area, ui.scope_id().with("repair"), Sense::click_and_drag())
            .on_hover_cursor(CursorIcon::Crosshair);
        let window = ui.ctx().viewport_id();
        let is_elsewhere = !self.painted.is_empty() && self.painted_in != Some(window);
        let is_own_press = !self.painted.is_empty()
            || response.is_pointer_button_down_on()
            || response.clicked()
            || response.drag_stopped();
        if is_elsewhere || !is_own_press {
            return None;
        }
        let mut finished = None;
        // A slow frame can contain a long part of a path, or all of it.
        for event in ui.input(|i| i.events.clone()) {
            match event {
                Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    ..
                } => {
                    if pressed {
                        self.painted = vec![map.to_photo(pos)];
                        self.painted_in = Some(window);
                    } else if !self.painted.is_empty() {
                        self.painted.push(map.to_photo(pos));
                        finished = Some(Action::Add(std::mem::take(&mut self.painted)));
                    }
                }
                Event::PointerMoved(pos) if !self.painted.is_empty() => {
                    self.painted.push(map.to_photo(pos));
                }
                _ => {}
            }
        }
        // The release is missing if the window lost the focus.
        if !ui.input(|i| i.pointer.primary_down()) {
            self.painted.clear();
        }
        finished
    }
}

impl LumenarkApp {
    /// Show the repairs on the photo and let the user add and move them.
    pub(crate) fn ui_repair(&mut self, ui: &mut egui::Ui, area: Rect, map: &ScreenMap) {
        let Some(session) = &self.session else { return };
        let mut ui = ui.new_child(egui::UiBuilder::new().max_rect(area));
        ui.set_clip_rect(area);
        let places = match session.repair_places() {
            Ok(places) => places,
            Err(e) => {
                self.show_service_error(MessageId::DevelopErrorRepairsPlace, &e);
                return;
            }
        };
        let repairs = &session.graph().repairs;
        let radii: Vec<_> = repairs.iter().map(|repair| repair.radius).collect();
        let action = self.repair_tool.ui(&ui, area, map, &places, &radii);
        let Some(action) = action else { return };
        match action {
            Action::Select(index) => self.repair_tool.select(Some(index)),
            Action::Move(index, target) => {
                self.repair_tool.select(Some(index));
                self.edit_localized(MessageId::DevelopErrorRepairMove, |session| {
                    move_repair(session, index, map.to_photo(target))
                });
            }
            Action::MoveSource(index, target) => {
                self.edit_localized(MessageId::DevelopErrorRepairSourceMove, |session| {
                    move_repair_source(session, index, map.to_photo(target))
                });
            }
            Action::Add(path) => {
                let is_on_photo =
                    |point: &[f32; 2]| point.iter().all(|value| (0.0..=1.0).contains(value));
                if !path.iter().any(is_on_photo) {
                    return;
                }
                let settings = self.repair_tool.settings;
                let added = self
                    .edit_localized(MessageId::DevelopErrorNothingRepaired, |session| {
                        add_repair(session, &path, settings)
                    });
                if added.is_some() {
                    self.repair_tool.select(added);
                }
            }
        }
        // The photo was drawn before the change.
        ui.ctx().request_repaint();
    }

    /// The selected repair, unless it is gone.
    fn selected_repair(&self) -> Option<(usize, &Repair)> {
        let index = self.repair_tool.selected?;
        let repair = self.session.as_ref()?.graph().repairs.get(index)?;
        Some((index, repair))
    }

    pub(crate) fn remove_selected_repair(&mut self) {
        let Some((index, _)) = self.selected_repair() else {
            return;
        };
        self.edit_localized(MessageId::DevelopErrorRepairDelete, |session| {
            remove_repair(session, index)
        });
        self.repair_tool.select(None);
        self.show_message(MessageId::DevelopStatusRepairDeleted, &MessageArgs::new());
    }

    /// The settings of the selected repair, or those of new ones.
    fn current_repair_settings(&self) -> RepairSettings {
        let selected = self.selected_repair();
        selected.map_or(self.repair_tool.settings, |(_, r)| RepairSettings::of(r))
    }

    pub(crate) fn repair_radius(&self) -> f32 {
        self.current_repair_settings().radius
    }

    pub(crate) fn set_repair_radius(&mut self, radius: f32) {
        let settings = RepairSettings {
            radius,
            ..self.current_repair_settings()
        };
        self.set_repair_settings(settings);
    }

    pub(crate) fn change_repair_size(&mut self, is_larger: bool) {
        let factor = if is_larger {
            SIZE_FACTOR
        } else {
            1.0 / SIZE_FACTOR
        };
        self.multiply_repair_size(factor);
    }

    pub(crate) fn multiply_repair_size(&mut self, factor: f32) {
        let range = Repair::RADIUS_RANGE;
        let radius = self.repair_radius() * factor;
        self.set_repair_radius(radius.clamp(*range.start(), *range.end()));
    }

    /// Use settings for the selected repair, and for new ones.
    fn set_repair_settings(&mut self, settings: RepairSettings) {
        self.repair_tool.settings = settings;
        if let Some((index, _)) = self.selected_repair() {
            self.edit_localized(MessageId::DevelopErrorRepairChange, |session| {
                set_repair_settings(session, index, settings)
            });
        }
    }

    /// Render the settings beside the photo while the tool is used.
    pub(crate) fn ui_repair_settings(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let localization = self.localization.clone();
        let count = session.graph().repairs.len();
        let current = self.current_repair_settings();
        let selected = self.selected_repair().map(|(index, _)| index);

        ui.strong(match selected {
            Some(index) => {
                // The raw 1-based index and total stay verbatim in their arguments.
                let args = MessageArgs::new()
                    .with("number", index + 1)
                    .with("count", count);
                localization.format(MessageId::DevelopRepairSelected, &args)
            }
            None => localization.text(MessageId::DevelopRepairNew),
        });
        ui.add_space(4.0);
        let settings = ui_settings(ui, &localization, current);
        if settings != current {
            self.set_repair_settings(settings);
        }

        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            ui.add_enabled_ui(selected.is_some(), |ui| {
                let has_source = current.kind.has_source();
                let find = ui.add_enabled(
                    has_source,
                    egui::Button::new(localization.text(MessageId::DevelopRepairOtherSource)),
                );
                let find =
                    find.on_hover_text(localization.text(MessageId::DevelopRepairOtherSourceHint));
                if let (true, Some(index)) = (find.clicked(), selected) {
                    self.edit_localized(MessageId::DevelopErrorNothingChanged, |session| {
                        find_other_source(session, index)
                    });
                }
                let shortcuts = &self.settings.shortcuts;
                let hint = shortcuts.localized_hint(
                    &localization,
                    MessageId::DevelopRepairDeleteHint,
                    ShortcutAction::Delete,
                );
                let delete = ui
                    .button(localization.text(MessageId::DevelopActionDelete))
                    .on_hover_text(hint);
                if delete.clicked() {
                    self.remove_selected_repair();
                }
            });
        });
        ui.horizontal_wrapped(|ui| {
            let clear = ui.add_enabled(
                count > 0,
                egui::Button::new(localization.text(MessageId::DevelopRepairDeleteAll)),
            );
            if clear.clicked() {
                self.edit_localized(MessageId::DevelopErrorRepairsDelete, |session| {
                    clear_repairs(session);
                    Ok(())
                });
                self.repair_tool.select(None);
                let args = MessageArgs::new().with("count", count);
                self.show_message(MessageId::DevelopStatusRepairsDeleted, &args);
            }
            if ui
                .button(localization.text(MessageId::DevelopDone))
                .clicked()
            {
                self.choose_tool(CanvasTool::None);
            }
        });
        ui.add_space(8.0);
        self.ui_repair_search(ui);
        ui.add_space(8.0);
        ui.weak(localization.text(MessageId::DevelopRepairNote));
    }
}

/// The repair kinds with their stable select keys for the catalog.
const KINDS: [(RepairKind, &str); 3] = [
    (RepairKind::Heal, "heal"),
    (RepairKind::Clone, "clone"),
    (RepairKind::RedEye, "red-eye"),
];

/// Render the settings of a repair. Returns the new ones.
fn ui_settings(
    ui: &mut egui::Ui,
    localization: &Localizer,
    mut settings: RepairSettings,
) -> RepairSettings {
    ui.horizontal(|ui| {
        for (kind, key) in KINDS {
            let args = MessageArgs::new().with("kind", key);
            let name = localization.format(MessageId::DevelopRepairKindName, &args);
            let help = localization.format(MessageId::DevelopRepairKindHint, &args);
            ui.selectable_value(&mut settings.kind, kind, name)
                .on_hover_text(help);
        }
    });
    let percent = |value: f64| format!("{:.1}%", value * 100.0);
    let mut size = settings.radius * 2.0;
    let range = Repair::RADIUS_RANGE;
    let sizes = range.start() * 2.0..=range.end() * 2.0;
    let default = Repair::DEFAULT_RADIUS * 2.0;
    if slider_localized(
        ui,
        localization,
        MessageId::DevelopRepairSize,
        &MessageArgs::new(),
        &mut size,
        (sizes, default),
        0.001,
        percent,
    ) {
        settings.radius = size / 2.0;
    }
    let mut softness = settings.softness * 100.0;
    let default = Repair::DEFAULT_SOFTNESS * 100.0;
    let whole = |value: f64| format!("{value:.0}");
    if slider_localized(
        ui,
        localization,
        MessageId::DevelopRepairSoftness,
        &MessageArgs::new(),
        &mut softness,
        (0.0..=100.0, default),
        1.0,
        whole,
    ) {
        settings.softness = softness / 100.0;
    }
    settings
}

/// A line from the source to the repaired area, between their circles.
fn draw_arrow(ui: &egui::Ui, from: Pos2, to: Pos2, radius: f32) {
    const HEAD: f32 = 7.0;

    let direction = (to - from).normalized();
    if from.distance(to) <= 2.0 * radius + 2.0 * HEAD {
        return;
    }
    let (from, to) = (from + direction * radius, to - direction * radius);
    draw_line_with_shadow(ui, from, to);
    for side in [1.0, -1.0] {
        let end = to - direction * HEAD + direction.rot90() * side * HEAD * 0.6;
        draw_line_with_shadow(ui, to, end);
    }
}

/// Draw the border of everything that is closer to a path than `radius`.
fn draw_outline(ui: &egui::Ui, path: &[Pos2], radius: f32, color: Color32) {
    let painter = ui.painter();
    let shadow = Stroke::new(3.0_f32, Color32::from_black_alpha(130));
    let stroke = Stroke::new(1.5_f32, color);
    if let [center] = path {
        painter.circle_stroke(*center, radius, shadow);
        painter.circle_stroke(*center, radius, stroke);
        return;
    }
    let lines = outline(path, radius);
    for stroke in [shadow, stroke] {
        for line in &lines {
            painter.line_segment(*line, stroke);
        }
    }
}

/// Short lines that surround a path.
fn outline(path: &[Pos2], radius: f32) -> Vec<[Pos2; 2]> {
    const PARTS: u8 = 24;
    /// More points are not visible, but take long.
    const MOST_POINTS: usize = 200;

    let thinning = path.len().div_ceil(MOST_POINTS).max(1);
    let mut points: Vec<_> = path.iter().step_by(thinning).copied().collect();
    points.extend(path.last());
    points.dedup();
    let mut lines = Vec::new();
    for point in &points {
        let on_circle = |part: u8| {
            let angle = f32::from(part) * std::f32::consts::TAU / f32::from(PARTS);
            *point + Vec2::angled(angle) * radius
        };
        lines.extend((0..PARTS).map(|part| [on_circle(part), on_circle(part + 1)]));
    }
    for piece in points.windows(2) {
        let side = (piece[1] - piece[0]).normalized().rot90() * radius;
        for side in [side, -side] {
            lines.push([piece[0] + side, piece[1] + side]);
        }
    }
    // The middle of a line on a circle is a bit closer than the radius.
    let least = radius * 0.985;
    let is_outside = |line: &[Pos2; 2]| {
        let middle = line[0].lerp(line[1], 0.5);
        points.windows(2).all(|piece| {
            let along = piece[1] - piece[0];
            let part = (middle - piece[0]).dot(along) / along.length_sq();
            (piece[0] + along * part.clamp(0.0, 1.0)).distance(middle) >= least
        })
    };
    lines.retain(is_outside);
    lines
}

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;

    use super::*;

    #[test]
    fn test_outline_has_nothing_inside() {
        let path = [pos2(0.0, 0.0), pos2(20.0, 0.0), pos2(40.0, 0.0)];
        let lines = outline(&path, 10.0);
        let length: f32 = lines.iter().map(|[from, to]| from.distance(*to)).sum();
        // Two long sides and two half circles.
        let expected = 2.0 * 40.0 + std::f32::consts::TAU * 10.0;
        assert!((length - expected).abs() < 5.0, "{length}, {expected}");
        assert!(outline(&[], 10.0).is_empty());
    }

    #[test]
    fn kind_select_keys_match_the_previous_english() {
        let localization = Localizer::bootstrap();
        for ((kind, key), (name, hint)) in KINDS.into_iter().zip([
            (
                "Heal",
                "Use the structure of another part, with the color and brightness around the spot",
            ),
            ("Clone", "Copy another part as it is"),
            (
                "Red eye",
                "Make a red pupil dark. Everything else in the circle stays",
            ),
        ]) {
            let args = MessageArgs::new().with("kind", key);
            assert_eq!(
                localization.format(MessageId::DevelopRepairKindName, &args),
                name,
                "{kind:?}"
            );
            assert_eq!(
                localization.format(MessageId::DevelopRepairKindHint, &args),
                hint,
                "{kind:?}"
            );
        }
    }

    #[test]
    fn exact_english_for_the_repair_texts() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopRepairNew, "New repairs"),
            (MessageId::DevelopRepairSize, "Size"),
            (MessageId::DevelopRepairSoftness, "Softness"),
            (MessageId::DevelopRepairOtherSource, "Other source"),
            (
                MessageId::DevelopRepairOtherSourceHint,
                "Use another part of the photo. You can also drag the white circle",
            ),
            // Combined with its shortcut by shortcut-hint.
            (MessageId::DevelopRepairDeleteHint, "Delete this repair"),
            (MessageId::DevelopRepairDeleteAll, "Delete all"),
            (MessageId::DevelopStatusRepairDeleted, "Deleted repair"),
            (
                MessageId::DevelopRepairNote,
                "Repairs change the photo below all layers and adjustments.",
            ),
            // Reused shared messages keep their previous text.
            (MessageId::DevelopActionDelete, "Delete"),
            (MessageId::DevelopDone, "Done"),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
        // The header keeps the raw 1-based index and total as named arguments.
        let args = MessageArgs::new()
            .with("number", 2_usize)
            .with("count", 5_usize);
        assert_eq!(
            localization.format(MessageId::DevelopRepairSelected, &args),
            "Repair 2 of 5"
        );
    }

    #[test]
    fn exact_english_for_the_repair_errors() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with(crate::localization::TECHNICAL_DETAILS, "disk failure");
        for (id, expected) in [
            (
                MessageId::DevelopErrorRepairsPlace,
                "Failed to place repairs: disk failure",
            ),
            (
                MessageId::DevelopErrorRepairMove,
                "Failed to move repair: disk failure",
            ),
            (
                MessageId::DevelopErrorRepairSourceMove,
                "Failed to move source: disk failure",
            ),
            (
                MessageId::DevelopErrorNothingRepaired,
                "Nothing repaired: disk failure",
            ),
            (
                MessageId::DevelopErrorRepairDelete,
                "Failed to delete repair: disk failure",
            ),
            (
                MessageId::DevelopErrorRepairChange,
                "Failed to change repair: disk failure",
            ),
            (
                MessageId::DevelopErrorRepairsDelete,
                "Failed to delete repairs: disk failure",
            ),
            // Reused shared wrapper.
            (
                MessageId::DevelopErrorNothingChanged,
                "Nothing changed: disk failure",
            ),
        ] {
            assert_eq!(localization.format(id, &args), expected, "{id:?}");
        }
    }

    #[test]
    fn deleted_repairs_status_keeps_the_previous_plural() {
        let localization = Localizer::bootstrap();
        // The previous English used the plural for every count, also for one.
        for (count, expected) in [
            (1_usize, "Deleted 1 repairs"),
            (3_usize, "Deleted 3 repairs"),
        ] {
            let args = MessageArgs::new().with("count", count);
            assert_eq!(
                localization.format(MessageId::DevelopStatusRepairsDeleted, &args),
                expected,
                "{count}"
            );
        }
    }

    #[test]
    fn structured_errors_map_and_keep_their_fallback() {
        use crate::app::service_error_message;
        use lumenark_services::ServiceError;

        // NoRepairSource and RepairNotFound are now mapped to their shared
        // messages, byte-identical to the previous raw Display output.
        for (error, expected_id, expected) in [
            (
                ServiceError::NoRepairSource,
                MessageId::ErrorNoRepairSource,
                "There is no other part of the photo that is large enough. Use a smaller size",
            ),
            (
                ServiceError::RepairNotFound,
                MessageId::ErrorRepairNotFound,
                "The repair does not exist anymore",
            ),
        ] {
            let (id, args) = service_error_message(MessageId::DevelopErrorNothingRepaired, &error);
            assert_eq!(id, expected_id);
            let localization = Localizer::bootstrap();
            assert_eq!(localization.format(id, &args.as_args()), expected);
            assert_eq!(localization.format(id, &args.as_args()), error.to_string());
        }
        // A deferred variant keeps the operation's registered wrapper with the
        // raw diagnostic as technical details, byte-identical to the previous
        // "{context}: {error}" text.
        let deferred = ServiceError::Template(lumenark_core::CoreError::InvalidComment(
            "bad comment".into(),
        ));
        let (id, args) = service_error_message(MessageId::DevelopErrorNothingRepaired, &deferred);
        assert_eq!(id, MessageId::DevelopErrorNothingRepaired);
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.format(id, &args.as_args()),
            format!("Nothing repaired: {}", deferred)
        );
        // A mapped structured error keeps its shared mapping.
        let (id, _) = service_error_message(
            MessageId::DevelopErrorNothingRepaired,
            &ServiceError::PhotoMissing,
        );
        assert_eq!(id, MessageId::ErrorPhotoMissing);
    }

    #[test]
    fn the_repair_status_rerenders_from_its_source() {
        use crate::localization::StatusMessage;

        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with("count", 3_usize);
        let mut status = StatusMessage::localized(
            &localization,
            MessageId::DevelopStatusRepairsDeleted,
            &args,
            false,
        );
        assert_eq!(status.text(), "Deleted 3 repairs");
        status.reload(&localization);
        assert_eq!(status.text(), "Deleted 3 repairs");
    }
}
