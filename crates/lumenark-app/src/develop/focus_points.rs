//! Shows where the camera focused.

use std::collections::HashSet;

use eframe::egui::{self, Color32, Pos2, Rect, Shape, Stroke, vec2};
use lumenark_core::{FocusArea, FocusInfo, ImageId};

use crate::app::{LumenarkApp, Module};
use crate::develop::tool_bar::{Icon, view_button};
use crate::localization::{MessageArgs, MessageId};
use crate::screens::map::ScreenMap;
use crate::shortcuts::ShortcutAction;

/// The photos whose focus points are shown, until the app closes.
#[derive(Default)]
pub(crate) struct FocusPoints {
    shown: HashSet<ImageId>,
}

impl LumenarkApp {
    fn has_focus_points(&self) -> bool {
        let session = self.session.as_ref();
        session.is_some_and(|session| !session.focus().areas.is_empty())
    }

    fn shows_focus_points(&self) -> bool {
        let session = self.session.as_ref();
        session.is_some_and(|session| self.focus_points.shown.contains(&session.image_ref().id))
    }

    /// Show or hide them for the open photo.
    pub(crate) fn toggle_focus_points(&mut self) {
        if !self.has_focus_points() {
            return self.show_message(
                MessageId::DevelopFocusPointsUnavailable,
                &MessageArgs::new(),
            );
        }
        let Some(session) = &self.session else { return };
        let id = session.image_ref().id;
        if !self.focus_points.shown.remove(&id) {
            self.focus_points.shown.insert(id);
        }
    }

    /// The shortcut works wherever a single photo is shown.
    pub(crate) fn handle_focus_points_shortcut(&mut self, ctx: &egui::Context) {
        let is_photo_shown = match self.module {
            Module::Library => self.loupe_active,
            Module::Develop => true,
            Module::Export | Module::Print => false,
        };
        if is_photo_shown
            && self.session.is_some()
            && self
                .settings
                .shortcuts
                .consume(ShortcutAction::ToggleFocusPoints, ctx)
        {
            self.toggle_focus_points();
        }
    }

    pub(crate) fn ui_focus_points_button(&mut self, ui: &mut egui::Ui, has_name: bool) {
        let localization = self.localization.clone();
        let shortcuts = self.settings.shortcuts.clone();
        let is_shown = self.shows_focus_points();
        let name = localization.text(MessageId::DevelopFocusPointsName);
        let button = ui.add_enabled_ui(self.has_focus_points(), |ui| {
            view_button(ui, (Icon::Focus, name.as_str()), is_shown, has_name)
        });
        if button
            .inner
            .on_hover_text(shortcuts.localized_hint(
                &localization,
                MessageId::DevelopFocusPointsHint,
                ShortcutAction::ToggleFocusPoints,
            ))
            .on_disabled_hover_text(localization.text(MessageId::DevelopFocusPointsUnavailable))
            .clicked()
        {
            self.toggle_focus_points();
        }
    }

    /// Paint the focus points on the photo, if they are switched on.
    pub(crate) fn paint_focus_points(&self, ui: &egui::Ui, area: Rect, map: &ScreenMap) {
        if let Some(session) = &self.session
            && self.shows_focus_points()
        {
            paint(ui, area, map, session.focus());
        }
    }
}

fn paint(ui: &egui::Ui, area: Rect, map: &ScreenMap, focus: &FocusInfo) {
    let painter = ui.painter_at(area);
    let accent = ui.visuals().selection.bg_fill.to_opaque();
    // The main areas are painted last, on top of the others.
    for is_primary in [false, true] {
        let areas = focus.areas.iter();
        for area in areas.filter(|area| area.is_primary == is_primary) {
            let (color, width) = if is_primary {
                (accent.gamma_multiply(0.9), 2.5)
            } else {
                (accent.gamma_multiply(0.6), 1.0)
            };
            // Visible on photos with the same color as well.
            let dark = Stroke::new(width + 2.0, Color32::from_black_alpha(90));
            for line in outline(area, map) {
                painter.add(Shape::line(line.clone(), dark));
                painter.add(Shape::line(line, Stroke::new(width, color)));
            }
        }
    }
}

/// A rectangle, or a cross if only the position is known.
fn outline(area: &FocusArea, map: &ScreenMap) -> Vec<Vec<Pos2>> {
    /// Half the length of a line in points.
    const CROSS: f32 = 12.0;

    let [x, y] = area.center;
    let Some([width, height]) = area.size else {
        let center = map.to_screen(area.center);
        return [vec2(CROSS, 0.0), vec2(0.0, CROSS)]
            .map(|step| vec![center - step, center + step])
            .into();
    };
    let corner = |across: f32, down: f32| map.to_screen([x + width * across, y + height * down]);
    let corners = [
        (-0.5, -0.5),
        (0.5, -0.5),
        (0.5, 0.5),
        (-0.5, 0.5),
        (-0.5, -0.5),
    ];
    vec![corners.map(|(across, down)| corner(across, down)).into()]
}

#[cfg(test)]
mod tests {
    use eframe::egui::pos2;
    use lumenark_core::Geometry;

    use super::*;
    use crate::localization::{Localizer, StatusMessage};

    #[test]
    fn test_outline_follows_a_turned_photo() {
        let shown = Rect::from_min_size(pos2(100.0, 50.0), vec2(200.0, 400.0));
        let mut geometry = Geometry::default();
        geometry.turn(true);
        let map = ScreenMap::new(shown, &geometry, [800, 400]);
        let mut area = FocusArea {
            center: [0.25, 0.5],
            size: Some([0.1, 0.1]),
            is_primary: true,
        };
        let outlines = outline(&area, &map);
        let bounds = Rect::from_points(&outlines[0]);
        assert!((bounds.center() - pos2(200.0, 150.0)).length() < 0.1);
        assert!((bounds.size() - vec2(20.0, 40.0)).length() < 0.1);

        area.size = None;
        let outlines = outline(&area, &map);
        assert_eq!(outlines.len(), 2);
        assert_eq!(Rect::from_points(&outlines[0]).width(), 24.0);
    }

    #[test]
    fn exact_english_for_the_focus_points_texts() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (MessageId::DevelopFocusPointsName, "Focus points"),
            (
                MessageId::DevelopFocusPointsHint,
                "Show where the camera focused",
            ),
            (
                MessageId::DevelopFocusPointsUnavailable,
                "The camera stored no focus points in this photo",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }

    #[test]
    fn the_unavailable_status_rerenders_from_its_source() {
        let localization = Localizer::bootstrap();
        let mut status = StatusMessage::localized(
            &localization,
            MessageId::DevelopFocusPointsUnavailable,
            &MessageArgs::new(),
            false,
        );
        assert_eq!(
            status.text(),
            "The camera stored no focus points in this photo"
        );
        status.reload(&localization);
        assert_eq!(
            status.text(),
            "The camera stored no focus points in this photo"
        );
    }
}
