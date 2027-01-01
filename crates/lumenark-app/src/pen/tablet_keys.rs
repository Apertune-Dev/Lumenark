//! What the keys and dials of drawing tablets do, if the desktop reports them.
//!
//! Keys do the same as keyboard shortcuts, so that they work at the same places.

use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use eframe::egui::{self, Key, ViewportId};
use lumenark_pen::{DialKind, Pad, PadAction};
use serde::{Deserialize, Serialize};

use crate::app::{LumenarkApp, Module};
use crate::develop::mask_tools::CanvasTool;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::pen;
use crate::settings::window::SettingsPage;
use crate::shortcuts::{ShortcutAction, ShortcutCategory, press};

/// How much one step of a dial changes sizes and the zoom.
const STEP_FACTOR: f32 = 1.1;
const STRENGTH_STEP: f32 = 0.05;
/// Like on a keyboard.
const REPEAT_DELAY: Duration = Duration::from_millis(400);
const REPEAT_TIME: Duration = Duration::from_millis(50);
/// Turning a dial far must not undo steps long after that.
const MOST_WAITING_STEPS: f32 = 5.0;

/// What a dial, ring, or strip changes. The first direction is clockwise or up.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum DialUse {
    Nothing,
    #[default]
    BrushSize,
    BrushStrength,
    Zoom,
    Photos,
    History,
}

impl DialUse {
    const ALL: [Self; 6] = [
        Self::Nothing,
        Self::BrushSize,
        Self::BrushStrength,
        Self::Zoom,
        Self::Photos,
        Self::History,
    ];

    /// Stable, language-neutral identity for the display message. The serde
    /// value (the variant name) is unchanged.
    fn key(self) -> &'static str {
        match self {
            Self::Nothing => "nothing",
            Self::BrushSize => "brush-size",
            Self::BrushStrength => "brush-strength",
            Self::Zoom => "zoom",
            Self::Photos => "photos",
            Self::History => "history",
        }
    }

    /// The actions for turning forward and back, if it does not change a value.
    fn actions(self) -> Option<[ShortcutAction; 2]> {
        match self {
            Self::Photos => Some([ShortcutAction::NextPhoto, ShortcutAction::PreviousPhoto]),
            Self::History => Some([ShortcutAction::Redo, ShortcutAction::Undo]),
            _ => None,
        }
    }
}

/// What the user chose for each tablet, by its name.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TabletKeys(BTreeMap<String, TabletActions>);

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct TabletActions {
    /// By their numbers. The others do nothing.
    keys: BTreeMap<u32, ShortcutAction>,
    /// The others change the size of the brush.
    dials: BTreeMap<u32, DialUse>,
}

impl TabletKeys {
    fn key(&self, tablet: &str, key: u32) -> Option<ShortcutAction> {
        self.0.get(tablet)?.keys.get(&key).copied()
    }

    fn set_key(&mut self, tablet: &str, key: u32, action: Option<ShortcutAction>) {
        let keys = &mut self.0.entry(tablet.to_string()).or_default().keys;
        match action {
            Some(action) => keys.insert(key, action),
            None => keys.remove(&key),
        };
    }

    fn dial(&self, tablet: &str, dial: u32) -> DialUse {
        let actions = self.0.get(tablet);
        let chosen = actions.and_then(|actions| actions.dials.get(&dial));
        chosen.copied().unwrap_or_default()
    }

    fn set_dial(&mut self, tablet: &str, dial: u32, chosen: DialUse) {
        let actions = self.0.entry(tablet.to_string()).or_default();
        actions.dials.insert(dial, chosen);
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Control {
    Key(u32),
    Dial(u32),
}

/// What is going on with keys and dials.
#[derive(Default)]
pub(crate) struct TabletInput {
    held: Option<HeldKey>,
    /// Turned, but not enough for a step or not handled yet.
    waiting: Option<(DialUse, f32)>,
    /// What was used last while the user looks at the settings, and whether this is new.
    found: Option<(String, Control, bool)>,
}

struct HeldKey {
    window: ViewportId,
    key: u32,
    action: ShortcutAction,
    /// When it happens again.
    next: Instant,
}

impl TabletInput {
    /// Add steps of a dial.
    fn turn(&mut self, dial: DialUse, steps: f32) {
        let rest = match self.waiting {
            // Turning back works at once.
            Some((last, rest)) if last == dial && rest * steps > 0.0 => rest,
            _ => 0.0,
        };
        let steps = (rest + steps).clamp(-MOST_WAITING_STEPS, MOST_WAITING_STEPS);
        self.waiting = Some((dial, steps));
    }

    /// The next whole step, if there is one.
    fn next_step(&mut self) -> Option<ShortcutAction> {
        let (dial, steps) = self.waiting.as_mut()?;
        let [forward, back] = dial.actions()?;
        if steps.abs() < 1.0 {
            return None;
        }
        let is_forward = *steps > 0.0;
        *steps -= steps.signum();
        Some(if is_forward { forward } else { back })
    }

    /// The action of a held key, if it is time to repeat it.
    fn repeat(&mut self, window: ViewportId, now: Instant) -> Option<ShortcutAction> {
        let held = self.held.as_mut().filter(|held| held.window == window)?;
        if now < held.next {
            return None;
        }
        held.next = now + REPEAT_TIME;
        Some(held.action)
    }
}

/// Actions that a held key repeats.
fn is_repeated(action: ShortcutAction) -> bool {
    matches!(
        action,
        ShortcutAction::BrushSizeDown | ShortcutAction::BrushSizeUp
    )
}

/// The Library has fixed keys for these.
fn library_key(action: ShortcutAction) -> Option<Key> {
    match action {
        ShortcutAction::PreviousPhoto => Some(Key::ArrowLeft),
        ShortcutAction::NextPhoto => Some(Key::ArrowRight),
        ShortcutAction::Cancel => Some(Key::Escape),
        _ => None,
    }
}

impl LumenarkApp {
    /// Turn keys and dials of tablets into actions, for the shortcuts that are handled next.
    /// Has to be called for every frame of a window.
    pub(crate) fn handle_tablet_keys(&mut self, ctx: &egui::Context, is_blocked: bool) {
        let events = pen::take_pad_events(ctx);
        let window = ctx.viewport_id();
        if !events.is_empty() && window != ViewportId::ROOT {
            // The main window was drawn before.
            ctx.request_repaint_of(ViewportId::ROOT);
        }
        // There, the keys only show where they are in the list.
        let is_choosing = self.settings_window.shows(SettingsPage::Pen);
        if !is_choosing {
            self.tablet_input.found = None;
        }
        let is_blocked = is_blocked || is_choosing || self.are_shortcuts_blocked(ctx);
        if is_blocked {
            self.tablet_input.held = None;
            self.tablet_input.waiting = None;
        }
        let now = Instant::now();
        let mut actions = Vec::new();
        for event in events {
            let control = match event.action {
                PadAction::Pressed(key) => Control::Key(key),
                PadAction::Turned { dial, .. } => Control::Dial(dial),
                PadAction::Released(key) => {
                    self.tablet_input.held.take_if(|held| held.key == key);
                    continue;
                }
            };
            if is_choosing {
                self.tablet_input.found = Some((event.tablet, control, true));
                continue;
            }
            if is_blocked {
                continue;
            }
            match event.action {
                PadAction::Turned { dial, steps } => {
                    let dial = self.settings.tablet_keys.dial(&event.tablet, dial);
                    self.turn_dial(window, dial, steps);
                }
                PadAction::Pressed(key) => {
                    let action = self.settings.tablet_keys.key(&event.tablet, key);
                    actions.extend(action);
                    let held = action.filter(|action| is_repeated(*action));
                    self.tablet_input.held = held.map(|action| HeldKey {
                        window,
                        key,
                        action,
                        next: now + REPEAT_DELAY,
                    });
                }
                PadAction::Released(_) => {}
            }
        }
        actions.extend(self.tablet_input.repeat(window, now));
        actions.extend(self.tablet_input.next_step());
        if let Some(held) = &self.tablet_input.held {
            ctx.request_repaint_after(held.next.saturating_duration_since(now));
        }
        let has_more =
            |(dial, steps): (DialUse, f32)| dial.actions().is_some() && steps.abs() >= 1.0;
        if self.tablet_input.waiting.is_some_and(has_more) {
            ctx.request_repaint();
        }
        if self.module == Module::Library {
            for key in actions.iter().filter_map(|action| library_key(*action)) {
                let event = egui::Event::Key {
                    key,
                    physical_key: None,
                    pressed: true,
                    repeat: false,
                    modifiers: egui::Modifiers::NONE,
                };
                ctx.input_mut(|input| input.events.push(event));
            }
            actions.retain(|action| library_key(*action).is_none());
        }
        press(actions, ctx);
    }

    fn turn_dial(&mut self, window: ViewportId, dial: DialUse, steps: f32) {
        if dial.actions().is_some() {
            self.tablet_input.turn(dial, steps);
            return;
        }
        if self.module != Module::Develop {
            return;
        }
        let factor = STEP_FACTOR.powf(steps);
        let is_repair = self.mask_tools.tool == CanvasTool::Repair;
        match dial {
            DialUse::BrushSize if is_repair => self.multiply_repair_size(factor),
            DialUse::BrushSize => self.mask_tools.brush.multiply_size(factor),
            DialUse::BrushStrength if !is_repair => {
                let strength = &mut self.mask_tools.brush.strength;
                *strength = (*strength + STRENGTH_STEP * steps).clamp(0.0, 1.0);
            }
            DialUse::Zoom => self.zoom_window(window, factor),
            _ => {}
        }
    }

    fn zoom_window(&mut self, window: ViewportId, factor: f32) {
        if window == ViewportId::ROOT {
            self.canvas.zoom_by(factor);
            return;
        }
        let moves_main = self.second_window_moves_main();
        let canvas = &mut self.second_window.canvas;
        canvas.zoom_by(factor);
        if moves_main && !self.mask_tools.tool.is_crop() {
            self.canvas.set_view(canvas.view());
        }
    }

    /// Render the choices for all keys and dials that the desktop reports.
    pub(crate) fn ui_tablet_keys(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let pads = pen::pads(ui.ctx());
        if pads.is_empty() {
            ui.weak(no_keys_help(&localization));
            ui.add_space(4.0);
            if ui
                .button(localization.text(MessageId::PenTabletKeysShortcutsButton))
                .clicked()
            {
                self.settings_window.open(Some(SettingsPage::Shortcuts));
            }
            return;
        }
        ui.weak(localization.text(MessageId::PenTabletKeysHint));
        for (index, pad) in pads.iter().enumerate() {
            ui.add_space(6.0);
            // The tablet name the desktop reports stays raw; only the
            // fallback for an empty name is app-owned.
            if pad.tablet.is_empty() {
                ui.label(localization.text(MessageId::PenTabletFallbackName));
            } else {
                ui.label(pad.tablet.as_str());
            }
            egui::Grid::new(("tablet_keys", index))
                .num_columns(2)
                .spacing([16.0, 6.0])
                .show(ui, |ui| self.ui_pad(ui, pad));
        }
        if let Some((_, _, is_new)) = &mut self.tablet_input.found {
            *is_new = false;
        }
    }

    fn ui_pad(&mut self, ui: &mut egui::Ui, pad: &Pad) {
        let localization = self.localization.clone();
        let chosen = &mut self.settings.tablet_keys;
        let found = self.tablet_input.found.as_ref();
        let found = found.filter(|(tablet, ..)| *tablet == pad.tablet);
        let found = found.map(|(_, control, is_new)| (*control, *is_new));
        for (index, kind) in pad.dials.iter().enumerate() {
            let dial = index as u32;
            let name = dial_name(&localization, &pad.dials, index, *kind);
            ui_name(ui, &name, Control::Dial(dial), found);
            let mut current = chosen.dial(&pad.tablet, dial);
            egui::ComboBox::from_id_salt((&pad.tablet, "dial", dial))
                .selected_text(dial_use_label(&localization, current))
                .width(240.0)
                .show_ui(ui, |ui| {
                    for choice in DialUse::ALL {
                        ui.selectable_value(
                            &mut current,
                            choice,
                            dial_use_label(&localization, choice),
                        );
                    }
                });
            if current != chosen.dial(&pad.tablet, dial) {
                chosen.set_dial(&pad.tablet, dial, current);
            }
            ui.end_row();
        }
        for key in &pad.keys {
            // The key number is pre-formatted in Rust to preserve the legacy
            // display exactly.
            let number = (key + 1).to_string();
            let args = MessageArgs::new().with("number", number.as_str());
            let name = localization.format(MessageId::PenKeyName, &args);
            ui_name(ui, &name, Control::Key(*key), found);
            let old = chosen.key(&pad.tablet, *key);
            let new = ui_action(ui, (&pad.tablet, "key", key), old, &localization);
            if new != old {
                chosen.set_key(&pad.tablet, *key, new);
            }
            ui.end_row();
        }
    }
}

/// The name of a key or dial, which stands out after it was used.
fn ui_name(ui: &mut egui::Ui, name: &str, control: Control, found: Option<(Control, bool)>) {
    let Some((_, is_new)) = found.filter(|(found, _)| *found == control) else {
        ui.label(name);
        return;
    };
    let text = egui::RichText::new(name).color(ui.visuals().selection.stroke.color);
    let response = ui.label(text.background_color(ui.visuals().selection.bg_fill));
    if is_new {
        response.scroll_to_me(Some(egui::Align::Center));
    }
}

/// The display label of a dial-use choice, from its stable key.
fn dial_use_label(localization: &Localizer, chosen: DialUse) -> String {
    let args = MessageArgs::new().with("use", chosen.key());
    localization.format(MessageId::PenDialUse, &args)
}

/// The stable key of a dial kind, mapped at the app boundary. `DialKind` is
/// defined in the pen crate's pad module and keeps no display text there.
fn dial_kind_key(kind: DialKind) -> &'static str {
    match kind {
        DialKind::Dial => "dial",
        DialKind::Ring => "ring",
        DialKind::Strip => "strip",
    }
}

fn dial_name(localization: &Localizer, dials: &[DialKind], index: usize, kind: DialKind) -> String {
    let is_same = |other: &&DialKind| **other == kind;
    if dials.iter().filter(is_same).count() == 1 {
        let args = MessageArgs::new().with("kind", dial_kind_key(kind));
        return localization.format(MessageId::PenDialKindName, &args);
    }
    // The number is pre-formatted in Rust to preserve the legacy display
    // exactly, without locale grouping.
    let number = dials[..=index].iter().filter(is_same).count();
    let number = number.to_string();
    let args = MessageArgs::new()
        .with("kind", dial_kind_key(kind))
        .with("number", number.as_str());
    localization.format(MessageId::PenDialKindNameNumbered, &args)
}

/// Let the user choose an action, or none.
fn ui_action(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    old: Option<ShortcutAction>,
    localization: &Localizer,
) -> Option<ShortcutAction> {
    let nothing = localization.text(MessageId::PenKeyActionNothing);
    let selected = old.map_or_else(|| nothing.clone(), |action| action.label(localization));
    let mut chosen = old;
    egui::ComboBox::from_id_salt(id)
        .selected_text(selected)
        .width(240.0)
        .height(320.0)
        .show_ui(ui, |ui| {
            ui.selectable_value(&mut chosen, None, nothing);
            for category in ShortcutCategory::ALL {
                ui.add_space(4.0);
                ui.weak(category.label(localization));
                let actions = ShortcutAction::ALL.iter().copied();
                for action in actions.filter(|action| action.category_id() == category) {
                    ui.selectable_value(&mut chosen, Some(action), action.label(localization));
                }
            }
        });
    chosen
}

/// The stable platform key for the no-keys help message.
fn keys_help_platform() -> &'static str {
    if cfg!(target_os = "linux") {
        "linux"
    } else {
        "other"
    }
}

fn no_keys_help(localization: &Localizer) -> String {
    let args = MessageArgs::new().with("platform", keys_help_platform());
    localization.format(MessageId::PenNoKeysHelp, &args)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_choices_are_kept_for_each_tablet() {
        let mut keys = TabletKeys::default();
        keys.set_key("Artist", 2, Some(ShortcutAction::Undo));
        keys.set_key("Artist", 3, Some(ShortcutAction::Redo));
        keys.set_key("Artist", 3, None);
        keys.set_dial("Artist", 1, DialUse::Zoom);
        let json = serde_json::to_string(&keys).unwrap();
        let keys: TabletKeys = serde_json::from_str(&json).unwrap();
        assert_eq!(keys.key("Artist", 2), Some(ShortcutAction::Undo));
        assert_eq!(keys.key("Artist", 3), None);
        assert_eq!(keys.key("Intuos", 2), None);
        assert_eq!(keys.dial("Artist", 1), DialUse::Zoom);
        assert_eq!(keys.dial("Artist", 0), DialUse::BrushSize);
    }

    #[test]
    fn test_dials_make_whole_steps() {
        let mut input = TabletInput::default();
        input.turn(DialUse::History, -0.6);
        assert_eq!(input.next_step(), None);
        input.turn(DialUse::History, -1.6);
        let undo = Some(ShortcutAction::Undo);
        let steps = [input.next_step(), input.next_step(), input.next_step()];
        assert_eq!(steps, [undo, undo, None]);
        // Turning back does not need to make up for the rest.
        input.turn(DialUse::History, 1.0);
        assert_eq!(input.next_step(), Some(ShortcutAction::Redo));
        input.turn(DialUse::History, 100.0);
        let count = std::iter::from_fn(|| input.next_step()).count();
        assert_eq!(count, 5);
    }

    #[test]
    fn test_held_keys_repeat_in_their_window() {
        let start = Instant::now();
        let mut input = TabletInput {
            held: Some(HeldKey {
                window: ViewportId::ROOT,
                key: 1,
                action: ShortcutAction::BrushSizeUp,
                next: start + REPEAT_DELAY,
            }),
            ..TabletInput::default()
        };
        let later = start + REPEAT_DELAY;
        let other = crate::screens::second_window::viewport_id();
        assert_eq!(input.repeat(ViewportId::ROOT, start), None);
        assert_eq!(input.repeat(other, later), None);
        let up = Some(ShortcutAction::BrushSizeUp);
        assert_eq!(input.repeat(ViewportId::ROOT, later), up);
        assert_eq!(input.repeat(ViewportId::ROOT, later), None);
        assert_eq!(input.repeat(ViewportId::ROOT, later + REPEAT_TIME), up);
    }

    #[test]
    fn test_keys_work_like_shortcuts() {
        let ctx = egui::Context::default();
        let shortcuts = crate::shortcuts::Shortcuts::default();
        press(vec![ShortcutAction::Undo, ShortcutAction::ToolBrush], &ctx);
        assert!(!shortcuts.consume(ShortcutAction::Redo, &ctx));
        assert!(shortcuts.consume(ShortcutAction::Undo, &ctx));
        assert!(!shortcuts.consume(ShortcutAction::Undo, &ctx));
        // Without a use at this place, it must not happen later.
        press(Vec::new(), &ctx);
        assert!(!shortcuts.consume(ShortcutAction::ToolBrush, &ctx));
    }

    #[test]
    fn test_dials_have_numbers_if_needed() {
        let localization = Localizer::bootstrap();
        let dials = [DialKind::Ring, DialKind::Dial, DialKind::Ring];
        let names = [0, 1, 2].map(|i| dial_name(&localization, &dials, i, dials[i]));
        assert_eq!(names, ["Ring 1", "Dial", "Ring 2"]);
    }

    #[test]
    fn exact_english_for_the_tablet_keys_messages() {
        let localization = Localizer::bootstrap();
        let text = |id: MessageId| localization.text(id);
        let arg = |id: MessageId, name: &str, value: &str| {
            let args = MessageArgs::new().with(name, value);
            localization.format(id, &args)
        };

        // Dial-use choices map through the stable key; the serde value (the
        // variant name) is unchanged.
        for (choice, expected) in [
            (DialUse::Nothing, "Nothing"),
            (DialUse::BrushSize, "Brush size"),
            (DialUse::BrushStrength, "Brush strength"),
            (DialUse::Zoom, "Zoom"),
            (DialUse::Photos, "Next and previous photo"),
            (DialUse::History, "Redo and undo"),
        ] {
            assert_eq!(
                dial_use_label(&localization, choice),
                expected,
                "{choice:?}"
            );
        }
        let json = serde_json::to_string(&DialUse::BrushSize).unwrap();
        assert_eq!(json, "\"BrushSize\"");

        // Dial-kind names, numbered and not, keep the exact previous English.
        for (kind, expected) in [
            (DialKind::Dial, "Dial"),
            (DialKind::Ring, "Ring"),
            (DialKind::Strip, "Strip"),
        ] {
            assert_eq!(
                arg(MessageId::PenDialKindName, "kind", dial_kind_key(kind)),
                expected
            );
            let args = MessageArgs::new()
                .with("kind", dial_kind_key(kind))
                .with("number", "2");
            assert_eq!(
                localization.format(MessageId::PenDialKindNameNumbered, &args),
                format!("{expected} 2")
            );
        }
        assert_eq!(arg(MessageId::PenKeyName, "number", "3"), "Key 3");

        for (id, expected) in [
            (MessageId::PenTabletKeysShortcutsButton, "Shortcuts…"),
            (
                MessageId::PenTabletKeysHint,
                "Press a key or turn the dial to find it here. Meanwhile, they do nothing else.",
            ),
            (MessageId::PenTabletFallbackName, "Tablet"),
            (MessageId::PenKeyActionNothing, "Nothing"),
        ] {
            assert_eq!(text(id), expected, "{id:?}");
        }

        // The no-keys help keeps the exact previous English for both keys.
        for (platform, expected) in [
            (
                "linux",
                "The desktop reports no keys or dial. It does so on Wayland for tablets that it knows, as long as they have no other use in its settings. If a driver sends keyboard shortcuts for them, choose these in the driver, and look them up or change them here:",
            ),
            (
                "other",
                "On this system, the driver of the tablet sends keyboard shortcuts for its keys and dial. Choose these in the driver, and look them up or change them here:",
            ),
        ] {
            assert_eq!(
                arg(MessageId::PenNoKeysHelp, "platform", platform),
                expected,
                "{platform}"
            );
        }
    }
}
