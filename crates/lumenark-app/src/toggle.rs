//! Switches for settings that are on or off. They look like a sliding knob, and are used instead
//! of the check boxes of `egui`.

use eframe::egui::{
    Atom, Atoms, Color32, IdSalt, IntoAtoms, Rect, Response, Role, Sense, Stroke, StrokeKind, Ui,
    Visuals, Widget, WidgetAtom, WidgetInfo, lerp, pos2, vec2, widget_style,
};

use crate::controls::ROW_WIDTH;

/// Width of a switch, compared with its height.
const WIDTH: f32 = 1.75;
/// Space between the knob and the border, compared with the height.
const GAP: f32 = 0.16;

/// A switch with a text next to it. A click on either changes the value.
#[must_use = "Add it with `ui.add`"]
pub struct Toggle<'a> {
    is_on: &'a mut bool,
    atoms: Atoms<'a>,
    is_mixed: bool,
    is_row: bool,
}

impl<'a> Toggle<'a> {
    pub fn new(is_on: &'a mut bool, text: impl IntoAtoms<'a>) -> Self {
        Self {
            is_on,
            atoms: text.into_atoms(),
            is_mixed: false,
            is_row: false,
        }
    }

    /// Use the whole width, with the text at the start and the switch at the end.
    pub fn row(mut self) -> Self {
        self.is_row = true;
        self
    }

    /// Show that the value differs between several things. A click still changes it.
    pub fn mixed(mut self, is_mixed: bool) -> Self {
        self.is_mixed = is_mixed;
        self
    }
}

impl Widget for Toggle<'_> {
    fn ui(self, ui: &mut Ui) -> Response {
        let Self {
            is_on,
            mut atoms,
            is_mixed,
            is_row,
        } = self;
        // Everything around the switch is the same as for a check box.
        let id = ui.next_auto_id();
        let widget_style::CheckboxStyle {
            atom_layout,
            checkbox_size,
            ..
        } = ui.widget_style(id, &Default::default());
        let height = checkbox_size * 1.15;
        let mut least = vec2(0.0, atom_layout.min_size.y.max(height));
        let text = atoms.text().map(String::from).unwrap_or_default();
        let place = IdSalt::new("toggle");
        let switch = Atom::custom(place, vec2(height * WIDTH, least.y));
        if is_row {
            least = vec2(ui.available_width().min(ROW_WIDTH), least.y + 4.0);
            atoms.push_right(Atom::grow());
            atoms.push_right(switch);
        } else {
            atoms.push_left(switch);
        }
        let layout = WidgetAtom::new(atoms).sense(Sense::click());
        let mut prepared = atom_layout.apply(layout).min_size(least).allocate(ui);
        if prepared.response.clicked() {
            *is_on = !*is_on;
            prepared.response.mark_changed();
        }
        let is_on = *is_on;
        prepared.response.widget_info(|| {
            let (kind, is_enabled) = (Role::CheckBox, ui.is_enabled());
            if is_mixed {
                WidgetInfo::labeled(kind, is_enabled, &text)
            } else {
                WidgetInfo::selected(kind, is_enabled, is_on, &text)
            }
        });
        if !ui.is_rect_visible(prepared.response.rect) {
            return prepared.response;
        }
        let painted = prepared.paint(ui);
        if let Some(rect) = painted.rect(place) {
            let rect = Rect::from_center_size(rect.center(), vec2(height * WIDTH, height));
            let target = match (is_mixed, is_on) {
                (true, _) => 0.5,
                (false, true) => 1.0,
                (false, false) => 0.0,
            };
            let time = ui.style().animation_time;
            let id = painted.response.id.with("knob");
            let share = ui.ctx().animate_value_with_time(id, target, time);
            paint(ui, rect, share, &painted.response);
        }
        painted.response
    }
}

/// Draw a switch. `share` is 0 if it is off, and 1 if it is on.
fn paint(ui: &Ui, rect: Rect, share: f32, response: &Response) {
    let visuals = ui.visuals();
    let [track, border, knob] = colors(visuals, share);
    let is_active = response.hovered() || response.has_focus();
    let border = if is_active {
        visuals.widgets.hovered.fg_stroke.color
    } else {
        border
    };
    let radius = rect.height() / 2.0;
    let painter = ui.painter();
    painter.rect(
        rect,
        radius,
        track,
        Stroke::new(1.0_f32, border),
        StrokeKind::Inside,
    );
    let x = lerp((rect.left() + radius)..=(rect.right() - radius), share);
    let mut knob_radius = radius - GAP * rect.height();
    if response.is_pointer_button_down_on() {
        knob_radius *= 1.12;
    }
    painter.circle_filled(pos2(x, rect.center().y), knob_radius, knob);
}

/// The colors of the track, its border, and the knob.
fn colors(visuals: &Visuals, share: f32) -> [Color32; 3] {
    let off = [
        visuals.extreme_bg_color,
        visuals.widgets.inactive.fg_stroke.color,
        visuals.widgets.inactive.fg_stroke.color,
    ];
    let accent = visuals.selection.bg_fill;
    let on = [accent, accent, visuals.selection.stroke.color];
    std::array::from_fn(|i| off[i].lerp_to_gamma(on[i], share))
}

/// Adds switches to a part of the user interface.
pub trait ToggleUi {
    /// Show a switch with a text. Below each other, the switches are at the end of the row.
    fn toggle<'a>(&mut self, is_on: &'a mut bool, text: impl IntoAtoms<'a>) -> Response;
}

impl ToggleUi for Ui {
    fn toggle<'a>(&mut self, is_on: &'a mut bool, text: impl IntoAtoms<'a>) -> Response {
        let toggle = Toggle::new(is_on, text);
        if self.layout().is_horizontal() {
            self.add(toggle)
        } else {
            self.add(toggle.row())
        }
    }
}

#[cfg(test)]
mod tests {
    use eframe::egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Vec2};

    use super::*;

    /// Show a switch once. Returns where it is and whether it changed.
    fn show(ctx: &Context, is_on: &mut bool, is_mixed: bool, events: Vec<Event>) -> (Rect, bool) {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::splat(300.0))),
            events,
            ..Default::default()
        };
        let mut result = (Rect::NOTHING, false);
        let mut output = ctx.run_ui(input, |ui| {
            let response = ui.add(Toggle::new(is_on, "Name").mixed(is_mixed));
            result = (response.rect, response.changed());
        });
        output.textures_delta.clear();
        result
    }

    fn click(at: Pos2) -> [Vec<Event>; 2] {
        [true, false].map(|pressed| {
            vec![
                Event::PointerMoved(at),
                Event::PointerButton {
                    pos: at,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::NONE,
                },
            ]
        })
    }

    #[test]
    fn test_clicks_on_the_switch_and_its_text() {
        let ctx = Context::default();
        let mut is_on = false;
        let (rect, _) = show(&ctx, &mut is_on, false, Vec::new());
        for (x, expected) in [(rect.left() + 5.0, true), (rect.right() - 3.0, false)] {
            let mut has_changed = false;
            for events in click(pos2(x, rect.center().y)) {
                has_changed |= show(&ctx, &mut is_on, false, events).1;
            }
            assert!(has_changed);
            assert_eq!(is_on, expected);
        }
        // Only a click changes it.
        assert!(!show(&ctx, &mut is_on, false, Vec::new()).1);
    }

    #[test]
    fn test_rows_use_the_whole_width() {
        let ctx = Context::default();
        let mut is_on = false;
        let mut show = |events| {
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::splat(300.0))),
                events,
                ..Default::default()
            };
            let mut rect = Rect::NOTHING;
            let mut output = ctx.run_ui(input, |ui| {
                let space = ui.available_width();
                rect = ui.toggle(&mut is_on, "Name").rect;
                assert!((rect.width() - space).abs() < 1.0);
            });
            output.textures_delta.clear();
            (rect, is_on)
        };
        let (rect, _) = show(Vec::new());
        // The switch at the end, the text, and the space between them.
        for (x, expected) in [
            (rect.right() - 5.0, true),
            (rect.left() + 5.0, false),
            (rect.center().x, true),
        ] {
            for events in click(pos2(x, rect.center().y)) {
                show(events);
            }
            assert_eq!(show(Vec::new()).1, expected);
        }
    }

    #[test]
    fn test_keyboard() {
        let ctx = Context::default();
        let mut is_on = false;
        show(&ctx, &mut is_on, true, Vec::new());
        for key in [Key::Tab, Key::Space] {
            for pressed in [true, false] {
                let event = Event::Key {
                    key,
                    physical_key: None,
                    pressed,
                    repeat: false,
                    modifiers: Modifiers::NONE,
                };
                show(&ctx, &mut is_on, true, vec![event]);
            }
        }
        assert!(is_on);
    }

    #[test]
    fn test_states_are_easy_to_distinguish() {
        use lumenark_services::theme::{Palette, Theme};

        for palette in Palette::ALL {
            let ctx = Context::default();
            crate::theme::apply(&ctx, &Theme::built_in(palette));
            let visuals = ctx.global_style().visuals.clone();
            let [off, on] = [0.0, 1.0].map(|share| colors(&visuals, share));
            assert_ne!(off[0], on[0], "{palette:?}");
            for [track, _, knob] in [off, on] {
                let difference = track.intensity() - knob.intensity();
                assert!(difference.abs() > 0.25, "{palette:?}: {difference}");
            }
        }
    }
}
