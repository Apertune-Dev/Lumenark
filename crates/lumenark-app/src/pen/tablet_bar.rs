//! Tools for a pen in the second window, so that photos can be painted on a tablet with a screen.

use eframe::egui::{self, Color32, Rect, Sense, Slider, Stroke, Vec2, ViewportCommand};
use lumenark_core::Repair;
use lumenark_services::ImageSession;
use serde::{Deserialize, Serialize};

use crate::app::LumenarkApp;
use crate::controls::segmented;
use crate::develop::mask_tools::{BrushSettings, CanvasTool};
use crate::develop::tool_bar::Icon;
use crate::localization::{Localizer, MessageId};
use crate::pen;
use crate::screens::map::ScreenMap;
use crate::screens::second_window::{is_full_screen, viewport_id};
use crate::shortcuts::ShortcutAction;
use crate::toggle::ToggleUi;

/// Side of the buttons in points, which is about 9 mm. That is easy to hit with a pen.
const BUTTON: f32 = 44.0;
const ICON: f32 = 22.0;
/// Of the sliders.
const THICKNESS: f32 = 26.0;
const SLIDER_LENGTHS: std::ops::RangeInclusive<f32> = 60.0..=150.0;

/// When the second window has tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum TabletTools {
    /// After a pen was used in it.
    #[default]
    WithPen,
    Always,
    Never,
}

impl TabletTools {
    const ALL: [Self; 3] = [Self::WithPen, Self::Always, Self::Never];

    /// Stable, language-neutral identity for the display message. The serde
    /// value (the variant name) is unchanged.
    fn key(self) -> &'static str {
        match self {
            Self::WithPen => "with-pen",
            Self::Always => "always",
            Self::Never => "never",
        }
    }
}

/// The display label of a tools choice, from its stable key.
fn tools_label(localization: &Localizer, tools: TabletTools) -> String {
    let args = crate::localization::MessageArgs::new().with("tools", tools.key());
    localization.format(MessageId::PenTabletTools, &args)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct SecondWindowSettings {
    pub tools: TabletTools,
    /// For people who hold the pen in the left hand.
    pub is_bar_right: bool,
    /// Whether the main window shows where the pen is.
    pub main_shows_pen: bool,
    /// Whether the main window shows the same part of the photo.
    pub main_follows: bool,
    /// Whether fingers move and zoom the photo in both windows, instead of painting.
    pub fingers_move: bool,
}

impl Default for SecondWindowSettings {
    fn default() -> Self {
        Self {
            tools: TabletTools::default(),
            is_bar_right: false,
            main_shows_pen: true,
            main_follows: false,
            fingers_move: true,
        }
    }
}

/// A large button. Returns whether it was clicked.
fn button(ui: &mut egui::Ui, icon: Icon, is_active: bool, hint: &str) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(BUTTON), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), is_active, hint)
    });
    let visuals = ui.visuals();
    let mut color = visuals.text_color();
    if is_active {
        color = visuals.selection.stroke.color;
        ui.painter()
            .rect_filled(rect, 6.0, visuals.selection.bg_fill);
    } else if response.hovered() || response.has_focus() {
        let fill = visuals.widgets.hovered.weak_bg_fill;
        ui.painter().rect_filled(rect, 6.0, fill);
    }
    let place = Rect::from_center_size(rect.center(), Vec2::splat(ICON));
    icon.paint(ui.painter(), place, color);
    response.on_hover_text(hint).clicked()
}

/// A vertical slider with a name below. Returns whether the value changed.
fn slider(ui: &mut egui::Ui, name: &str, length: f32, slider: Slider<'_>) -> bool {
    ui.scope(|ui| {
        ui.spacing_mut().slider_width = length;
        ui.spacing_mut().interact_size.y = THICKNESS;
        let is_changed = ui
            .horizontal(|ui| {
                ui.add_space((ui.available_width() - THICKNESS) / 2.0);
                ui.add(slider.vertical().show_value(false)).changed()
            })
            .inner;
        ui.small(name);
        is_changed
    })
    .inner
}

impl LumenarkApp {
    pub(crate) fn has_tablet_tools(&self, ctx: &egui::Context) -> bool {
        // They would edit the photo of the main window, which can be another one.
        if self.follows_latest_capture() {
            return false;
        }
        match self.settings.second_window.tools {
            TabletTools::WithPen => pen::was_used_in(ctx, viewport_id()),
            TabletTools::Always => true,
            TabletTools::Never => false,
        }
    }

    /// Render the tools of the second window.
    pub(crate) fn ui_tablet_bar(&mut self, ui: &mut egui::Ui) {
        let panel = if self.settings.second_window.is_bar_right {
            egui::Panel::right("tablet_bar")
        } else {
            egui::Panel::left("tablet_bar")
        };
        panel
            .resizable(false)
            .exact_size(BUTTON + 16.0)
            .show(ui, |ui| {
                // Everything but the sliders.
                let rest = 8.0 * (BUTTON + 4.0) + 90.0;
                let length = (ui.available_height() - rest) / 2.0;
                let length = length.clamp(*SLIDER_LENGTHS.start(), *SLIDER_LENGTHS.end());
                egui::ScrollArea::vertical()
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing.y = 4.0;
                        ui.vertical_centered(|ui| {
                            ui.add_space(4.0);
                            ui.add_enabled_ui(self.session.is_some(), |ui| {
                                self.ui_tablet_tools(ui);
                                ui.separator();
                                self.ui_tablet_sliders(ui, length);
                                ui.separator();
                                self.ui_tablet_steps(ui);
                            });
                            self.ui_tablet_full_screen(ui);
                        });
                    });
            });
    }

    fn ui_tablet_tools(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let tool = self.mask_tools.tool;
        let is_brush = tool == CanvasTool::Brush;
        let erases = self.mask_tools.erase;
        let shortcuts = self.settings.shortcuts.clone();
        let hint = shortcuts.localized_hint(
            &localization,
            MessageId::PenTabletMovePhotoHint,
            ShortcutAction::ToolCursor,
        );
        if button(ui, Icon::Move, !tool.paints(), &hint) {
            self.choose_tool(CanvasTool::None);
        }
        let hint = shortcuts.localized_hint(
            &localization,
            MessageId::PenTabletBrushHint,
            ShortcutAction::ToolBrush,
        );
        if button(ui, Icon::Brush, is_brush && !erases, &hint) {
            self.choose_tablet_brush(false);
        }
        let erase_hint = localization.text(MessageId::PenTabletEraseHint);
        if button(ui, Icon::Eraser, is_brush && erases, &erase_hint) {
            self.choose_tablet_brush(true);
        }
        // The repair hint reuses the Develop tool help: same concept and text.
        let hint = shortcuts.localized_hint(
            &localization,
            MessageId::DevelopToolRepairHelp,
            ShortcutAction::ToolRepair,
        );
        if button(ui, Icon::Repair, tool == CanvasTool::Repair, &hint) {
            self.choose_tool(CanvasTool::Repair);
        }
    }

    fn choose_tablet_brush(&mut self, erase: bool) {
        if self.mask_tools.tool != CanvasTool::Brush {
            self.choose_tool(CanvasTool::Brush);
        }
        self.mask_tools.erase = erase;
    }

    fn ui_tablet_sliders(&mut self, ui: &mut egui::Ui, length: f32) {
        let localization = self.localization.clone();
        if self.mask_tools.tool == CanvasTool::Repair {
            let mut radius = self.repair_radius();
            let range = Slider::new(&mut radius, Repair::RADIUS_RANGE).logarithmic(true);
            if slider(
                ui,
                &localization.text(MessageId::PenTabletSliderSize),
                length,
                range,
            ) {
                self.set_repair_radius(radius);
            }
        } else {
            let size = &mut self.mask_tools.brush.size;
            let range = Slider::new(size, BrushSettings::SIZE_RANGE).logarithmic(true);
            slider(
                ui,
                &localization.text(MessageId::PenTabletSliderSize),
                length,
                range,
            );
        }
        ui.add_enabled_ui(self.mask_tools.tool != CanvasTool::Repair, |ui| {
            let strength = &mut self.mask_tools.brush.strength;
            slider(
                ui,
                &localization.text(MessageId::PenTabletSliderStrength),
                length,
                Slider::new(strength, 0.0..=1.0),
            );
        });
    }

    fn ui_tablet_steps(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let shortcuts = self.settings.shortcuts.clone();
        let is_shown = self.mask_tools.show_mask;
        let hint = shortcuts.localized_hint(
            &localization,
            MessageId::PenTabletMaskHint,
            ShortcutAction::ToggleMaskOverlay,
        );
        if button(ui, Icon::Mask, is_shown, &hint) {
            self.mask_tools.show_mask = !is_shown;
        }
        let session = self.session.as_ref();
        let can_undo = session.is_some_and(ImageSession::can_undo);
        let can_redo = session.is_some_and(ImageSession::can_redo);
        // Undo and redo reuse the Library labels: same concept and text.
        ui.add_enabled_ui(can_undo, |ui| {
            let hint = shortcuts.localized_hint(
                &localization,
                MessageId::LibraryUndo,
                ShortcutAction::Undo,
            );
            if button(ui, Icon::Undo, false, &hint) {
                self.travel(ImageSession::undo);
            }
        });
        ui.add_enabled_ui(can_redo, |ui| {
            let hint = shortcuts.localized_hint(
                &localization,
                MessageId::LibraryRedo,
                ShortcutAction::Redo,
            );
            if button(ui, Icon::Redo, false, &hint) {
                self.travel(ImageSession::redo);
            }
        });
    }

    fn ui_tablet_full_screen(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let is_full = is_full_screen(ui.ctx());
        let shortcuts = &self.settings.shortcuts;
        // The full-screen hint reuses the second-window button label: same
        // concept and text.
        let hint = shortcuts.localized_hint(
            &localization,
            MessageId::ScreensSecondWindowFullScreen,
            ShortcutAction::ToggleFocusMode,
        );
        if button(ui, Icon::WholeWindow, is_full, &hint) {
            let command = ViewportCommand::Fullscreen(!is_full);
            ui.ctx().send_viewport_cmd(command);
        }
    }

    /// Show in the main window where the pen is in the second one. It is only a sign there.
    pub(crate) fn show_pen_of_second_window(&self, ui: &mut egui::Ui, area: Rect, map: &ScreenMap) {
        let is_shown =
            self.settings.second_window.main_shows_pen && !self.mask_tools.tool.is_crop();
        let Some(position) = self.second_window.pointer.filter(|_| is_shown) else {
            return;
        };
        let builder = egui::UiBuilder::new().max_rect(area);
        let mut ui = ui.new_child(builder);
        ui.set_clip_rect(area);
        match self.mask_tools.tool {
            CanvasTool::Brush => self.mask_tools.draw_brush(&ui, map, position),
            CanvasTool::Repair => self.repair_tool.draw_pointer(&ui, map, position),
            _ => {
                let center = map.to_screen(position);
                let shadow = Stroke::new(3.0_f32, Color32::from_black_alpha(130));
                ui.painter().circle_stroke(center, 5.0, shadow);
                let line = Stroke::new(1.5_f32, Color32::WHITE);
                ui.painter().circle_stroke(center, 5.0, line);
            }
        }
    }

    /// Render the settings of the second window.
    pub(crate) fn ui_second_window_settings(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.weak(localization.text(MessageId::PenSecondWindowDescription));
        ui.add_space(4.0);
        egui::Grid::new("second_window_settings")
            .num_columns(2)
            .spacing([16.0, 6.0])
            .show(ui, |ui| {
                ui.label(localization.text(MessageId::ScreensSecondWindowSource));
                self.ui_second_window_source(ui);
                ui.end_row();

                ui.label(localization.text(MessageId::PenSecondWindowScreen));
                self.ui_second_screen(ui);
                ui.end_row();

                let settings = &mut self.settings.second_window;
                ui.label(localization.text(MessageId::PenSecondWindowTools));
                egui::ComboBox::from_id_salt("tablet_tools")
                    .selected_text(tools_label(&localization, settings.tools))
                    .width(240.0)
                    .show_ui(ui, |ui| {
                        for tools in TabletTools::ALL {
                            ui.selectable_value(
                                &mut settings.tools,
                                tools,
                                tools_label(&localization, tools),
                            );
                        }
                    })
                    .response
                    .on_hover_text(localization.text(MessageId::PenSecondWindowToolsHint));
                ui.end_row();

                ui.label(localization.text(MessageId::PenSecondWindowSideLabel));
                ui.add_enabled_ui(settings.tools != TabletTools::Never, |ui| {
                    ui.horizontal(|ui| {
                        let left = localization.text(MessageId::PenSecondWindowSideLeft);
                        let right = localization.text(MessageId::PenSecondWindowSideRight);
                        let choices = [(false, left.as_str()), (true, right.as_str())];
                        segmented(ui, &mut settings.is_bar_right, &choices);
                    });
                });
                ui.end_row();
            });
        ui.add_space(4.0);
        let has_screen = self.settings.second_screen.screen.is_some();
        let opens = &mut self.settings.second_screen.opens_with_app;
        ui.add_enabled_ui(has_screen, |ui| {
            ui.toggle(
                opens,
                localization.text(MessageId::PenSecondWindowOpenWithApp),
            )
            .on_disabled_hover_text(
                localization.text(MessageId::PenSecondWindowOpenWithAppDisabled),
            );
        });
        let settings = &mut self.settings.second_window;
        ui.toggle(
            &mut settings.main_shows_pen,
            localization.text(MessageId::PenSecondWindowShowPen),
        );
        ui.toggle(
            &mut settings.main_follows,
            localization.text(MessageId::PenSecondWindowMainFollows),
        )
        .on_hover_text(localization.text(MessageId::PenSecondWindowMainFollowsHint));
        let label = if self.has_second_window() {
            localization.text(MessageId::PenSecondWindowClose)
        } else {
            localization.text(MessageId::PenSecondWindowOpen)
        };
        ui.add_space(4.0);
        if ui.button(label).clicked() {
            self.toggle_second_window();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::MessageArgs;

    #[test]
    fn exact_english_for_the_tablet_bar_messages() {
        let localization = Localizer::bootstrap();
        let text = |id: MessageId| localization.text(id);

        // The tools choices map through the stable key; the serde value (the
        // variant name) is unchanged.
        for (tools, expected) in [
            (TabletTools::WithPen, "When a pen is used there"),
            (TabletTools::Always, "Always"),
            (TabletTools::Never, "Never"),
        ] {
            assert_eq!(tools_label(&localization, tools), expected, "{tools:?}");
        }
        let json = serde_json::to_string(&TabletTools::WithPen).unwrap();
        assert_eq!(json, "\"WithPen\"");

        for (id, expected) in [
            (MessageId::PenTabletMovePhotoHint, "Move the photo"),
            (MessageId::PenTabletBrushHint, "Paint the mask of the layer"),
            (MessageId::PenTabletEraseHint, "Erase from the mask"),
            (MessageId::PenTabletSliderSize, "Size"),
            (MessageId::PenTabletSliderStrength, "Strength"),
            (
                MessageId::PenTabletMaskHint,
                "Color the mask of the selected layer red",
            ),
            // The reused hints keep their exact shared English.
            (
                MessageId::DevelopToolRepairHelp,
                "Remove dust, blemishes, and thin lines",
            ),
            (MessageId::LibraryUndo, "Undo"),
            (MessageId::LibraryRedo, "Redo"),
            (MessageId::ScreensSecondWindowFullScreen, "Full screen"),
            (
                MessageId::PenSecondWindowDescription,
                "Shows the same photo, for a tablet with a screen or any other one. The desktop has to extend the main screen, not mirror it.",
            ),
            (MessageId::PenSecondWindowScreen, "Screen"),
            (MessageId::PenSecondWindowTools, "Tools"),
            (
                MessageId::PenSecondWindowToolsHint,
                "Brush, eraser, and repair in the second window",
            ),
            (MessageId::PenSecondWindowSideLabel, "Side of the tools"),
            (MessageId::PenSecondWindowSideLeft, "Left"),
            (MessageId::PenSecondWindowSideRight, "Right"),
            (
                MessageId::PenSecondWindowOpenWithApp,
                "Open it with the app if the screen is connected",
            ),
            (
                MessageId::PenSecondWindowOpenWithAppDisabled,
                "Choose a screen first",
            ),
            (
                MessageId::PenSecondWindowShowPen,
                "Show the pen in the main window as well",
            ),
            (
                MessageId::PenSecondWindowMainFollows,
                "The main window shows the same part of the photo",
            ),
            (
                MessageId::PenSecondWindowMainFollowsHint,
                "Zooming and moving in the second window does the same in the main one",
            ),
            (MessageId::PenSecondWindowClose, "Close the second window"),
            (MessageId::PenSecondWindowOpen, "Open the second window"),
        ] {
            assert_eq!(text(id), expected, "{id:?}");
        }

        // The localized hint wraps the action and its key as one message.
        let mut shortcuts = crate::shortcuts::Shortcuts::default();
        shortcuts.set(ShortcutAction::ToolCursor, None);
        assert_eq!(
            shortcuts.localized_hint(
                &localization,
                MessageId::PenTabletMovePhotoHint,
                ShortcutAction::ToolCursor,
            ),
            "Move the photo"
        );
        let args = MessageArgs::new()
            .with("action", "Move the photo")
            .with("shortcut", "C");
        assert_eq!(
            localization.format(MessageId::ShortcutHint, &args),
            "Move the photo (C)"
        );
    }
}
