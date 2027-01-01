//! The bar with tools above the photo in the Develop module.

use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Vec2,
    pos2, vec2,
};

use crate::app::LumenarkApp;
use crate::controls::button_group;
use crate::develop::mask_tools::CanvasTool;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::shortcuts::ShortcutAction;
use crate::theme;
use lumenark_services::ImageSession;

const ICON: f32 = 18.0;
/// The bar shows names next to the icons if it is at least this wide.
const WIDTH_WITH_NAMES: f32 = 2100.0;

/// With less space, the tools have their own row.
const WIDTH_FOR_ONE_ROW: f32 = 925.0;
/// "Export" has its name if there is at least this much space next to the other buttons.
const WIDTH_WITH_EXPORT_NAME: f32 = 350.0;

/// Space between groups of buttons.
const GROUP_GAP: f32 = 8.0;

/// The tool, its icon, its stable name key, and how its help is composed.
struct Tool {
    tool: CanvasTool,
    icon: Icon,
    /// Stable select key of the name in `develop-tool-name`.
    key: &'static str,
    help: Help,
}

/// How the help text of a tool is composed from complete catalog messages.
/// Raw shortcut keys and the raw formatted COMMAND modifier are named
/// arguments; no prelocalized fragment is passed into another sentence.
enum Help {
    /// A plain message, combined with its shortcut by shortcut-hint.
    Shortcut(MessageId, ShortcutAction),
    /// A complete message with the raw COMMAND modifier as its only argument.
    Command(MessageId),
    /// Complete messages for a bound and an unbound shortcut, taking the raw
    /// shortcut key and the raw COMMAND modifier as arguments.
    ShortcutAndCommand {
        bound: MessageId,
        unbound: MessageId,
        action: ShortcutAction,
    },
}

/// The edge of a plaster from the bottom left to the top right.
const PLASTER: [(f32, f32); 9] = [
    (11.5, 1.8),
    (13.8, 1.8),
    (16.2, 4.2),
    (16.2, 6.5),
    (6.5, 16.2),
    (4.2, 16.2),
    (1.8, 13.8),
    (1.8, 11.5),
    (11.5, 1.8),
];

/// The curve of the arrow for undoing.
const TURN: [(f32, f32); 7] = [
    (15.0, 5.0),
    (10.0, 3.0),
    (5.0, 5.0),
    (3.0, 9.0),
    (5.0, 13.0),
    (10.0, 15.0),
    (15.0, 13.0),
];

/// Also used for the tabs beside the photo.
#[derive(Clone, Copy)]
pub enum Icon {
    Move,
    Crop,
    Repair,
    Grey,
    Brush,
    DodgeBurn,
    Eraser,
    Linear,
    Radial,
    Brightness,
    Dropper,
    Wheel,
    Subject,
    People,
    Sky,
    Before,
    Camera,
    Compare,
    Grid,
    Loupe,
    Copy,
    Paste,
    Mask,
    Focus,
    WholeWindow,
    SecondWindow,
    Hdr,
    Filmstrip,
    Undo,
    Redo,
    Export,
    Color,
    Detail,
    Lens,
    Looks,
    History,
}

impl LumenarkApp {
    /// Render the tools on the left and what to show on the right.
    pub(crate) fn ui_tool_bar(&mut self, ui: &mut egui::Ui) {
        let has_names = ui.available_width() >= WIDTH_WITH_NAMES;
        let command = ui.ctx().format_modifiers(egui::Modifiers::COMMAND);
        let is_narrow = ui.available_width() < WIDTH_FOR_ONE_ROW;
        let can_edit = self.session.is_some() && !self.is_open_photo_locked();
        if is_narrow {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = GROUP_GAP;
                ui.add_enabled_ui(can_edit, |ui| {
                    self.ui_tools(ui, has_names, &command);
                });
            });
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = GROUP_GAP;
            ui.add_enabled_ui(can_edit, |ui| {
                if !is_narrow {
                    self.ui_tools(ui, has_names, &command);
                }
                self.ui_history_buttons(ui, has_names);
                button_group(ui, |ui| {
                    ui.spacing_mut().item_spacing.x = 2.0;
                    self.ui_copy_buttons(ui, has_names);
                });
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                self.ui_view_buttons(ui, has_names);
            });
        });
    }

    fn ui_tools(&mut self, ui: &mut egui::Ui, has_names: bool, command: &str) {
        let tools: [Tool; 10] = [
            Tool {
                tool: CanvasTool::None,
                icon: Icon::Move,
                key: "cursor",
                help: Help::Shortcut(MessageId::DevelopToolCursorHelp, ShortcutAction::ToolCursor),
            },
            Tool {
                tool: CanvasTool::Repair,
                icon: Icon::Repair,
                key: "repair",
                help: Help::Shortcut(MessageId::DevelopToolRepairHelp, ShortcutAction::ToolRepair),
            },
            Tool {
                tool: CanvasTool::PickGrey,
                icon: Icon::Grey,
                key: "gray",
                help: Help::Shortcut(MessageId::DevelopToolGreyHelp, ShortcutAction::ToolGrey),
            },
            Tool {
                tool: CanvasTool::Brush,
                icon: Icon::Brush,
                key: "brush",
                help: Help::ShortcutAndCommand {
                    bound: MessageId::DevelopToolBrushHelp,
                    unbound: MessageId::DevelopToolBrushHelpNoShortcut,
                    action: ShortcutAction::ToolBrush,
                },
            },
            Tool {
                tool: CanvasTool::DrawLinear,
                icon: Icon::Linear,
                key: "linear",
                help: Help::Command(MessageId::DevelopToolLinearHelp),
            },
            Tool {
                tool: CanvasTool::DrawRadial,
                icon: Icon::Radial,
                key: "radial",
                help: Help::Command(MessageId::DevelopToolRadialHelp),
            },
            Tool {
                tool: CanvasTool::PickLuminance,
                icon: Icon::Brightness,
                key: "brightness",
                help: Help::Command(MessageId::DevelopToolBrightnessHelp),
            },
            Tool {
                tool: CanvasTool::PickRangeColor,
                icon: Icon::Dropper,
                key: "color",
                help: Help::Command(MessageId::DevelopToolColorHelp),
            },
            Tool {
                tool: CanvasTool::PickHue,
                icon: Icon::Wheel,
                key: "wheel",
                help: Help::Command(MessageId::DevelopToolWheelHelp),
            },
            Tool {
                tool: CanvasTool::DrawSubject,
                icon: Icon::Subject,
                key: "subject",
                help: Help::Command(MessageId::DevelopToolSubjectHelp),
            },
        ];
        // Tools for the whole photo, then those for layers.
        let (whole, layers) = tools.split_at(3);
        button_group(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for tool in whole {
                self.ui_tool(ui, tool, has_names, command);
            }
            let localization = self.localization.clone();
            let help = self.settings.shortcuts.localized_hint(
                &localization,
                MessageId::DevelopToolDodgeHelp,
                ShortcutAction::ToolDodgeBurn,
            );
            let name = tool_name(&localization, "dodge");
            let look = (Icon::DodgeBurn, name.as_str());
            if tool_button(ui, look, self.is_dodging(), has_names)
                .on_hover_text(help)
                .clicked()
            {
                self.toggle_dodge_burn();
            }
        });
        button_group(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            for tool in layers {
                self.ui_tool(ui, tool, has_names, command);
            }
            self.ui_area_buttons(ui, has_names, command);
        });
    }

    fn ui_tool(&mut self, ui: &mut egui::Ui, tool: &Tool, has_names: bool, command: &str) {
        let localization = self.localization.clone();
        let name = tool_name(&localization, tool.key);
        let help = match &tool.help {
            Help::Shortcut(id, action) => {
                self.settings
                    .shortcuts
                    .localized_hint(&localization, *id, *action)
            }
            Help::Command(id) => {
                let args = MessageArgs::new().with("command", command);
                localization.format(*id, &args)
            }
            Help::ShortcutAndCommand {
                bound,
                unbound,
                action,
            } => match self.settings.shortcuts.get(*action) {
                Some(binding) => {
                    // The raw formatted key stays verbatim in its argument.
                    let shortcut = binding.format();
                    let args = MessageArgs::new()
                        .with("shortcut", shortcut.as_str())
                        .with("command", command);
                    localization.format(*bound, &args)
                }
                None => {
                    let args = MessageArgs::new().with("command", command);
                    localization.format(*unbound, &args)
                }
            },
        };
        let is_active = self.mask_tools.tool == tool.tool && !self.is_dodging();
        if tool_button(ui, (tool.icon, name.as_str()), is_active, has_names)
            .on_hover_text(help)
            .clicked()
        {
            let next = if is_active {
                CanvasTool::None
            } else {
                tool.tool
            };
            self.choose_tool(next);
        }
    }

    /// Select areas that the app finds.
    fn ui_area_buttons(&mut self, ui: &mut egui::Ui, has_names: bool, command: &str) {
        let localization = self.localization.clone();
        let args = MessageArgs::new().with("command", command);
        let is_searching = self.sky_search.is_some();
        let help = localization.format(MessageId::DevelopToolSkyHelp, &args);
        let name = tool_name(&localization, "sky");
        if tool_button(ui, (Icon::Sky, name.as_str()), is_searching, has_names)
            .on_hover_text(help)
            .clicked()
        {
            self.select_sky(ui.ctx());
        }
        let help = localization.format(MessageId::DevelopToolPeopleHelp, &args);
        // The people name reuses the shared message of the people tool.
        let name = localization.text(MessageId::DevelopPeopleName);
        let button = tool_button(ui, (Icon::People, name.as_str()), false, has_names);
        egui::Popup::menu(&button).show(|ui| {
            self.ui_retouch_menu(ui);
            ui.separator();
            ui.weak(localization.text(MessageId::DevelopToolPeopleSelectLabel));
            self.ui_people_menu(ui);
        });
        button.on_hover_text(help);
    }

    fn ui_history_buttons(&mut self, ui: &mut egui::Ui, has_names: bool) {
        let localization = self.localization.clone();
        let shortcuts = self.settings.shortcuts.clone();
        let session = self.session.as_ref();
        let can_undo = session.is_some_and(ImageSession::can_undo);
        let can_redo = session.is_some_and(ImageSession::can_redo);
        button_group(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            ui.add_enabled_ui(can_undo, |ui| {
                let hint = shortcuts.localized_hint(
                    &localization,
                    MessageId::LibraryUndo,
                    ShortcutAction::Undo,
                );
                let name = localization.text(MessageId::LibraryUndo);
                if tool_button(ui, (Icon::Undo, name.as_str()), false, has_names)
                    .on_hover_text(hint)
                    .clicked()
                {
                    self.travel(ImageSession::undo);
                }
            });
            ui.add_enabled_ui(can_redo, |ui| {
                let hint = shortcuts.localized_hint(
                    &localization,
                    MessageId::LibraryRedo,
                    ShortcutAction::Redo,
                );
                let name = localization.text(MessageId::LibraryRedo);
                if tool_button(ui, (Icon::Redo, name.as_str()), false, has_names)
                    .on_hover_text(hint)
                    .clicked()
                {
                    self.travel(ImageSession::redo);
                }
            });
        });
    }

    /// From right to left.
    fn ui_view_buttons(&mut self, ui: &mut egui::Ui, has_names: bool) {
        let localization = self.localization.clone();
        let has_export_name = ui.available_width() >= WIDTH_WITH_EXPORT_NAME;
        let is_shown = self.settings.show_filmstrip;
        let shortcuts = self.settings.shortcuts.clone();
        let hint = shortcuts.localized_hint(
            &localization,
            MessageId::DevelopToolFilmstripHint,
            ShortcutAction::ToggleFilmstrip,
        );
        let name = tool_name(&localization, "filmstrip");
        button_group(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if view_button(ui, (Icon::Filmstrip, name.as_str()), is_shown, has_names)
                .on_hover_text(hint)
                .clicked()
            {
                self.settings.show_filmstrip = !is_shown;
            }
            self.ui_second_window_button(ui, has_names);
            self.ui_hdr_button(ui);
            self.ui_focus_mode_button(ui, has_names);
        });
        button_group(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            self.ui_focus_points_button(ui, has_names);
            self.ui_camera_jpeg_button(ui, has_names);
            self.ui_edit_view_buttons(ui, has_names);
        });
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            let button = export_button(ui, &localization, has_export_name);
            if button
                .on_hover_text(localization.text(MessageId::DevelopToolExportHint))
                .clicked()
            {
                self.add_open_photo_to_export();
            }
        });
    }

    /// What of the edits is shown. From right to left.
    fn ui_edit_view_buttons(&mut self, ui: &mut egui::Ui, has_names: bool) {
        let localization = self.localization.clone();
        let shortcuts = self.settings.shortcuts.clone();
        ui.add_enabled_ui(self.session.is_some(), |ui| {
            let is_shown = self.mask_tools.show_mask;
            // The complete help with its shortcut and the fixed suffix comes
            // from one message, bound or unbound.
            let help = match shortcuts.get(ShortcutAction::ToggleMaskOverlay) {
                Some(binding) => {
                    let shortcut = binding.format();
                    let args = MessageArgs::new().with("shortcut", shortcut.as_str());
                    localization.format(MessageId::DevelopToolMaskHelp, &args)
                }
                None => localization.text(MessageId::DevelopToolMaskHelpNoShortcut),
            };
            let name = localization.text(MessageId::DevelopToolMaskName);
            if view_button(ui, (Icon::Mask, name.as_str()), is_shown, has_names)
                .on_hover_text(help)
                .clicked()
            {
                self.mask_tools.show_mask = !is_shown;
            }
            // The before button and its hint reuse the focus mode messages.
            let hint = shortcuts.localized_hint(
                &localization,
                MessageId::DevelopFocusBeforeHint,
                ShortcutAction::ShowBefore,
            );
            let name = localization.text(MessageId::DevelopFocusBefore);
            if view_button(
                ui,
                (Icon::Before, name.as_str()),
                self.show_before,
                has_names,
            )
            .on_hover_text(hint)
            .clicked()
            {
                self.toggle_before();
            }
            let hint = shortcuts.localized_hint(
                &localization,
                MessageId::DevelopToolCompareHint,
                ShortcutAction::ToggleCompare,
            );
            // The compare name reuses the shared library message.
            let name = localization.text(MessageId::LibraryCompare);
            let comparing = self.canvas.compare_position.is_some();
            if view_button(ui, (Icon::Compare, name.as_str()), comparing, has_names)
                .on_hover_text(hint)
                .clicked()
            {
                self.toggle_compare();
            }
        });
    }
}

/// The display name of a tool bar button, from the stable key select.
fn tool_name(localization: &Localizer, key: &str) -> String {
    localization.format(
        MessageId::DevelopToolName,
        &MessageArgs::new().with("tool", key),
    )
}

/// Usually has its name, because it does more than showing something.
fn export_button(ui: &mut egui::Ui, localization: &Localizer, has_name: bool) -> egui::Response {
    let name = localization.text(MessageId::DevelopToolExportName);
    button_group(ui, |ui| {
        icon_button(ui, (Icon::Export, name.as_str()), Look::Normal, has_name)
    })
}

/// How a button shows that it is active.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Normal,
    /// The tool that a click on the photo uses.
    Tool,
    /// Something that is shown or hidden. Several can be on, so they stand out less.
    Shown,
}

/// A button with an icon, and its name if there is room for it.
pub(crate) fn tool_button(
    ui: &mut egui::Ui,
    icon: (Icon, &str),
    is_active: bool,
    has_name: bool,
) -> egui::Response {
    let look = if is_active { Look::Tool } else { Look::Normal };
    icon_button(ui, icon, look, has_name)
}

/// The same for something that is shown or hidden.
pub(crate) fn view_button(
    ui: &mut egui::Ui,
    icon: (Icon, &str),
    is_shown: bool,
    has_name: bool,
) -> egui::Response {
    let look = if is_shown { Look::Shown } else { Look::Normal };
    icon_button(ui, icon, look, has_name)
}

fn icon_button(
    ui: &mut egui::Ui,
    (icon, name): (Icon, &str),
    look: Look,
    has_name: bool,
) -> egui::Response {
    let is_active = look != Look::Normal;
    let font = FontId::proportional(13.0);
    let color = match look {
        Look::Tool => ui.visuals().selection.stroke.color,
        Look::Shown => ui.visuals().strong_text_color(),
        Look::Normal => ui.visuals().text_color(),
    };
    let text = ui.painter().layout_no_wrap(name.into(), font, color);
    let text_width = if has_name { text.size().x + 5.0 } else { 0.0 };
    let height = theme::sized(ui.ctx(), 28.0, 24.0);
    let size = vec2(ICON + 12.0 + text_width, height);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::Role::Button, ui.is_enabled(), is_active, name)
    });

    let visuals = ui.visuals();
    let is_hot = response.hovered() || response.has_focus();
    let fill = match look {
        Look::Tool => Some(visuals.selection.bg_fill),
        _ if is_hot => Some(visuals.widgets.hovered.weak_bg_fill),
        Look::Shown => Some(visuals.widgets.inactive.weak_bg_fill),
        Look::Normal => None,
    };
    if let Some(fill) = fill {
        ui.painter().rect_filled(rect, 4.0, fill);
    }
    if look == Look::Shown {
        let line = Rect::from_min_max(pos2(rect.left(), rect.bottom() - 2.0), rect.max);
        let line = line.shrink2(vec2(6.0, 0.0));
        ui.painter()
            .rect_filled(line, 1.0, visuals.selection.bg_fill);
    }
    let place = Rect::from_center_size(
        pos2(rect.left() + 6.0 + ICON / 2.0, rect.center().y),
        Vec2::splat(ICON),
    );
    icon.paint(ui.painter(), place, color);
    if has_name {
        let position = pos2(place.right() + 5.0, rect.center().y);
        let position = Align2::LEFT_CENTER.anchor_size(position, text.size()).min;
        ui.painter().galley(position, text, color);
    }
    response
}

impl Icon {
    /// Paint with lines on a grid of 18 points.
    pub fn paint(self, painter: &Painter, rect: Rect, color: Color32) {
        let stroke = Stroke::new(1.5_f32, color);
        let at = |x: f32, y: f32| rect.min + vec2(x, y) * (rect.width() / 18.0);
        let line = |points: &[(f32, f32)]| {
            let points: Vec<Pos2> = points.iter().map(|(x, y)| at(*x, *y)).collect();
            painter.add(Shape::line(points, stroke));
        };
        match self {
            Self::Move => {
                // Cursor arrow pointer.
                let arrow = [
                    (3.0, 1.5),
                    (3.0, 14.0),
                    (7.0, 10.5),
                    (10.0, 16.5),
                    (12.5, 15.5),
                    (9.5, 9.5),
                    (15.0, 9.0),
                ];
                let arrow = arrow.map(|(x, y)| at(x, y)).to_vec();
                painter.add(Shape::convex_polygon(arrow, color, Stroke::NONE));
            }
            Self::Crop => {
                line(&[(4.5, 1.0), (4.5, 13.5), (17.0, 13.5)]);
                line(&[(1.0, 4.5), (13.5, 4.5), (13.5, 17.0)]);
            }
            Self::Repair => {
                line(&PLASTER);
                for (x, y) in [(9.0, 7.0), (11.0, 9.0), (7.0, 9.0), (9.0, 11.0)] {
                    painter.circle_filled(at(x, y), 0.9, color);
                }
            }
            Self::Brush => paint_brush(painter, rect, stroke),
            Self::DodgeBurn => paint_dodge_burn(painter, rect, stroke),
            Self::Grey => paint_grey(painter, rect, color),
            Self::Export => paint_export(painter, rect, stroke),
            Self::Eraser => paint_eraser(painter, rect, stroke),
            Self::Linear => {
                for (y, alpha) in [(3.0, 1.0), (7.0, 0.7), (11.0, 0.4), (15.0, 0.2)] {
                    let stroke = Stroke::new(2.5_f32, color.gamma_multiply(alpha));
                    painter.line_segment([at(2.0, y), at(16.0, y)], stroke);
                }
            }
            Self::Radial => {
                painter.circle_stroke(at(9.0, 9.0), 7.5, stroke);
                painter.circle_filled(at(9.0, 9.0), 3.0, color);
            }
            Self::Brightness => {
                painter.circle_stroke(at(9.0, 9.0), 3.5, stroke);
                for step in 0..8 {
                    let direction = Vec2::angled(step as f32 * std::f32::consts::FRAC_PI_4);
                    let center = at(9.0, 9.0);
                    painter
                        .line_segment([center + direction * 6.0, center + direction * 8.0], stroke);
                }
            }
            Self::Dropper => {
                line(&[
                    (10.5, 5.5),
                    (3.5, 12.5),
                    (2.5, 15.5),
                    (5.5, 14.5),
                    (12.5, 7.5),
                ]);
                line(&[(8.5, 3.5), (14.5, 9.5)]);
                let bulb = [(10.8, 5.2), (13.5, 2.0), (16.0, 4.5), (12.8, 7.2)];
                let bulb = bulb.map(|(x, y)| at(x, y)).to_vec();
                painter.add(Shape::convex_polygon(bulb, color, Stroke::NONE));
            }
            Self::Wheel => paint_wheel(painter, rect, stroke),
            Self::Subject => paint_subject(painter, rect, stroke),
            Self::People => paint_people(painter, rect, stroke),
            Self::Sky => paint_sky(painter, rect, stroke),
            Self::Before => {
                let frame = Rect::from_min_max(at(1.5, 3.0), at(16.5, 15.0));
                let left = Rect::from_min_max(frame.min, at(9.0, 15.0));
                painter.rect_filled(left, 0.0, color.gamma_multiply(0.5));
                painter.rect_stroke(frame, 1.0, stroke, StrokeKind::Middle);
                line(&[(9.0, 1.0), (9.0, 17.0)]);
            }
            Self::Camera
            | Self::Compare
            | Self::Grid
            | Self::Copy
            | Self::Paste
            | Self::Loupe
            | Self::SecondWindow
            | Self::Filmstrip => self.paint_windows(painter, rect, color),
            Self::Mask => {
                let frame = Rect::from_min_max(at(1.5, 3.0), at(16.5, 15.0));
                painter.rect_stroke(frame, 1.0, stroke, StrokeKind::Middle);
                painter.circle_filled(at(9.0, 9.0), 3.5, color);
            }
            Self::Focus => paint_focus(painter, rect, stroke),
            Self::WholeWindow => paint_arrows(painter, rect, stroke),
            Self::Hdr => paint_hdr(painter, rect, color),
            Self::Color => {
                for (x, y, alpha) in [(9.0, 6.0, 0.9), (5.8, 11.5, 0.55), (12.2, 11.5, 0.3)] {
                    painter.circle_filled(at(x, y), 4.5, color.gamma_multiply(alpha));
                    painter.circle_stroke(at(x, y), 4.5, Stroke::new(1.0_f32, color));
                }
            }
            Self::Detail => {
                // A triangle that is blurred on the left and sharp on the right.
                line(&[(9.0, 2.5), (16.0, 15.0), (2.0, 15.0), (9.0, 2.5)]);
                let right = [(9.0, 2.5), (16.0, 15.0), (9.0, 15.0)].map(|(x, y)| at(x, y));
                painter.add(Shape::convex_polygon(right.into(), color, Stroke::NONE));
            }
            Self::Lens => {
                painter.circle_stroke(at(9.0, 9.0), 7.5, stroke);
                painter.circle_stroke(at(9.0, 9.0), 4.5, stroke);
                painter.circle_filled(at(7.5, 7.5), 1.3, color);
            }
            Self::Looks => {
                // A large star and a small one, as for effects that are applied with one click.
                for (x, y, size) in [(7.5, 10.5, 6.5), (14.5, 4.0, 3.0)] {
                    let inner = size * 0.28;
                    line(&[
                        (x, y - size),
                        (x + inner, y - inner),
                        (x + size, y),
                        (x + inner, y + inner),
                        (x, y + size),
                        (x - inner, y + inner),
                        (x - size, y),
                        (x - inner, y - inner),
                        (x, y - size),
                    ]);
                }
            }
            Self::History => {
                // A clock: a circle with two hands, drawn as one polyline.
                painter.circle_stroke(at(9.0, 9.0), 7.5, stroke);
                line(&[(9.0, 4.5), (9.0, 9.0), (12.5, 10.5)]);
            }
            Self::Undo => {
                // Curved arrow pointing left.
                line(&TURN);
                line(&[(3.0, 9.0), (7.0, 6.0)]);
                line(&[(3.0, 9.0), (7.0, 12.0)]);
            }
            Self::Redo => {
                // Curved arrow pointing right.
                painter.add(Shape::line(
                    vec![
                        at(3.0, 5.0),
                        at(8.0, 3.0),
                        at(13.0, 5.0),
                        at(15.0, 9.0),
                        at(13.0, 13.0),
                        at(8.0, 15.0),
                        at(3.0, 13.0),
                    ],
                    stroke,
                ));
                line(&[(15.0, 9.0), (11.0, 6.0)]);
                line(&[(15.0, 9.0), (11.0, 12.0)]);
            }
        }
    }

    /// The icons for ways to show photos, and for copying.
    fn paint_windows(self, painter: &Painter, rect: Rect, color: Color32) {
        let stroke = Stroke::new(1.5_f32, color);
        let at = |x: f32, y: f32| rect.min + vec2(x, y) * (rect.width() / 18.0);
        let line = |points: &[(f32, f32)]| {
            let points: Vec<Pos2> = points.iter().map(|(x, y)| at(*x, *y)).collect();
            painter.add(Shape::line(points, stroke));
        };
        match self {
            Self::Camera => {
                let body = Rect::from_min_max(at(1.5, 5.0), at(16.5, 15.0));
                painter.rect_stroke(body, 2.0, stroke, StrokeKind::Middle);
                painter.circle_stroke(at(9.0, 10.0), 3.0, stroke);
                line(&[(6.0, 5.0), (7.0, 3.0), (11.0, 3.0), (12.0, 5.0)]);
            }
            Self::Compare => {
                // Two photos next to each other.
                for (left, right) in [(1.0, 8.0), (10.0, 17.0)] {
                    let photo = Rect::from_min_max(at(left, 4.0), at(right, 14.0));
                    painter.rect_stroke(photo, 1.0, stroke, StrokeKind::Middle);
                }
                line(&[(2.0, 12.0), (4.5, 8.0), (7.0, 12.0)]);
                line(&[(11.0, 12.0), (13.5, 8.0), (16.0, 12.0)]);
            }
            Self::Grid => {
                for (x, y) in [(2.0, 2.0), (10.0, 2.0), (2.0, 10.0), (10.0, 10.0)] {
                    let photo = Rect::from_min_size(at(x, y), vec2(6.0, 6.0));
                    painter.rect_filled(photo, 1.0, color);
                }
            }
            Self::Copy => {
                let back = Rect::from_min_max(at(2.0, 2.0), at(11.0, 12.0));
                painter.rect_stroke(back, 1.0, stroke, StrokeKind::Middle);
                let front = Rect::from_min_max(at(6.5, 6.0), at(16.0, 16.5));
                painter.rect_filled(front, 1.0, color);
            }
            Self::Paste => {
                // A clipboard with an arrow into the photo.
                let board = Rect::from_min_max(at(3.0, 3.0), at(15.0, 16.5));
                painter.rect_stroke(board, 1.0, stroke, StrokeKind::Middle);
                let clip = Rect::from_min_max(at(6.0, 1.0), at(12.0, 5.0));
                painter.rect_filled(clip, 1.0, color);
                line(&[(9.0, 7.0), (9.0, 13.5)]);
                line(&[(6.2, 10.8), (9.0, 13.5), (11.8, 10.8)]);
            }
            Self::Loupe => {
                painter.circle_stroke(at(7.5, 7.5), 5.0, stroke);
                painter.line_segment(
                    [at(11.2, 11.2), at(16.0, 16.0)],
                    Stroke::new(2.5_f32, color),
                );
            }
            Self::SecondWindow => {
                let back = Rect::from_min_max(at(5.5, 2.5), at(16.5, 11.0));
                painter.rect_stroke(back, 1.0, stroke, StrokeKind::Middle);
                let front = Rect::from_min_max(at(1.5, 7.5), at(10.5, 15.5));
                painter.rect_filled(front, 1.0, color);
            }
            Self::Filmstrip => {
                let frame = Rect::from_min_max(at(1.5, 3.0), at(16.5, 15.0));
                painter.rect_stroke(frame, 1.0, stroke, StrokeKind::Middle);
                for x in [4.0, 7.5, 11.0] {
                    let photo = Rect::from_min_size(at(x, 11.0), vec2(2.5, 2.5));
                    painter.rect_filled(photo, 0.0, color);
                }
            }
            _ => {}
        }
    }
}

/// A gray card: one half is filled, and the frame belongs to both.
fn paint_grey(painter: &Painter, rect: Rect, color: Color32) {
    let scale = rect.width() / 18.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * scale;
    painter.circle_stroke(at(9.0, 9.0), 7.0 * scale, Stroke::new(1.5_f32, color));
    let half = (0..=16).map(|step| {
        let angle = std::f32::consts::PI * (0.5 + step as f32 / 16.0);
        at(9.0, 9.0) + Vec2::angled(angle) * 7.0 * scale
    });
    let half = half.collect();
    painter.add(Shape::convex_polygon(
        half,
        color.gamma_multiply(0.6),
        Stroke::NONE,
    ));
    painter.circle_filled(at(9.0, 9.0), 2.2 * scale, color);
}

/// A person with a frame around it.
fn paint_subject(painter: &Painter, rect: Rect, stroke: Stroke) {
    let at = |(x, y): (f32, f32)| rect.min + vec2(x, y) * (rect.width() / 18.0);
    let line = |points: &[(f32, f32)]| {
        let points = points.iter().copied().map(at).collect();
        painter.add(Shape::line(points, stroke));
    };
    painter.circle_stroke(at((9.0, 7.0)), 2.5, stroke);
    line(&[(4.5, 14.0), (6.0, 11.5), (12.0, 11.5), (13.5, 14.0)]);
    for (x, y) in [(1.5, 1.5), (16.5, 1.5), (1.5, 16.5), (16.5, 16.5)] {
        let inward = |side: f32| if side < 9.0 { 3.5 } else { -3.5 };
        line(&[(x + inward(x), y), (x, y), (x, y + inward(y))]);
    }
}

/// Two people next to each other.
fn paint_people(painter: &Painter, rect: Rect, stroke: Stroke) {
    let at = |(x, y): (f32, f32)| rect.min + vec2(x, y) * (rect.width() / 18.0);
    let line = |points: &[(f32, f32)]| {
        let points = points.iter().copied().map(at).collect();
        painter.add(Shape::line(points, stroke));
    };
    painter.circle_stroke(at((6.5, 5.5)), 3.0, stroke);
    line(&[(1.0, 15.5), (2.5, 11.5), (10.5, 11.5), (12.0, 15.5)]);
    line(&[
        (11.5, 3.0),
        (13.5, 3.5),
        (14.0, 5.5),
        (13.0, 7.5),
        (11.5, 8.0),
    ]);
    line(&[(13.5, 11.0), (15.5, 11.5), (17.0, 15.5)]);
}

/// A cloud above the horizon.
fn paint_wheel(painter: &Painter, rect: Rect, stroke: Stroke) {
    let radius = rect.width() * 7.0 / 18.0;
    let at = |degrees: f32| {
        let (sine, cosine) = degrees.to_radians().sin_cos();
        rect.center() + vec2(cosine, -sine) * radius
    };
    let mut sector = vec![rect.center()];
    sector.extend((0..=6).map(|i| at(30.0 + 10.0 * i as f32)));
    painter.add(Shape::convex_polygon(sector, stroke.color, stroke));
    painter.circle_stroke(rect.center(), radius, stroke);
}

fn paint_sky(painter: &Painter, rect: Rect, stroke: Stroke) {
    let at = |(x, y): (f32, f32)| rect.min + vec2(x, y) * (rect.width() / 18.0);
    let line = |points: &[(f32, f32)]| {
        let points = points.iter().copied().map(at).collect();
        painter.add(Shape::line(points, stroke));
    };
    line(&[
        (4.5, 11.0),
        (2.5, 10.0),
        (2.5, 7.5),
        (5.0, 6.5),
        (6.0, 3.5),
        (9.0, 2.5),
        (11.5, 4.0),
        (12.0, 6.0),
        (14.5, 6.5),
        (15.5, 8.5),
        (14.5, 10.5),
        (13.0, 11.0),
        (4.5, 11.0),
    ]);
    line(&[(1.0, 15.0), (17.0, 15.0)]);
}

/// The corners of a photo with an area in the middle.
fn paint_focus(painter: &Painter, rect: Rect, stroke: Stroke) {
    let scale = rect.width() / 18.0;
    let center = rect.center();
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let at = |across: f32, down: f32| center + vec2(x * across, y * down) * scale;
        painter.add(Shape::line(
            vec![at(4.0, 5.5), at(7.0, 5.5), at(7.0, 2.5)],
            stroke,
        ));
    }
    let area = Rect::from_center_size(center, Vec2::splat(4.5 * scale));
    painter.rect_stroke(area, 0.0, stroke, StrokeKind::Middle);
}

/// Letters, because there is no known sign for it.
fn paint_hdr(painter: &egui::Painter, rect: Rect, color: Color32) {
    let font = FontId::proportional(9.5);
    painter.text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        "HDR",
        font,
        color,
    );
}

fn paint_brush(painter: &Painter, rect: Rect, stroke: Stroke) {
    let at = |(x, y): (f32, f32)| rect.min + vec2(x, y) * (rect.width() / 18.0);
    painter.line_segment([at((16.0, 2.0)), at((8.0, 10.0))], stroke);
    let tip = [
        (8.0, 9.0),
        (10.0, 11.0),
        (7.0, 15.5),
        (2.0, 16.0),
        (4.0, 11.5),
    ];
    let tip = tip.map(at).to_vec();
    painter.add(Shape::convex_polygon(tip, stroke.color, Stroke::NONE));
}

/// The paddle of a darkroom, half light and half dark.
fn paint_dodge_burn(painter: &Painter, rect: Rect, stroke: Stroke) {
    let at = |(x, y): (f32, f32)| rect.min + vec2(x, y) * (rect.width() / 18.0);
    let radius = 5.0 * rect.width() / 18.0;
    let center = at((11.0, 7.0));
    painter.circle_stroke(center, radius, stroke);
    let half = (0..=12).map(|step| {
        let angle = std::f32::consts::FRAC_PI_4 + step as f32 / 12.0 * std::f32::consts::PI;
        center + Vec2::angled(angle) * radius
    });
    let half = half.collect();
    painter.add(Shape::convex_polygon(half, stroke.color, Stroke::NONE));
    painter.line_segment([at((7.5, 10.5)), at((2.0, 16.0))], stroke);
}

/// An arrow that leaves an open box.
fn paint_export(painter: &Painter, rect: Rect, stroke: Stroke) {
    let lines: [&[(f32, f32)]; 3] = [
        &[(9.0, 11.5), (9.0, 2.5)],
        &[(5.5, 6.0), (9.0, 2.5), (12.5, 6.0)],
        &[(2.5, 10.5), (2.5, 15.5), (15.5, 15.5), (15.5, 10.5)],
    ];
    for points in lines {
        let points = points.iter();
        let points = points.map(|(x, y)| rect.min + vec2(*x, *y) * (rect.width() / 18.0));
        painter.add(Shape::line(points.collect(), stroke));
    }
}

/// A block that is held at an angle above a line.
fn paint_eraser(painter: &Painter, rect: Rect, stroke: Stroke) {
    let lines: [&[(f32, f32)]; 3] = [
        &[
            (6.0, 15.5),
            (2.0, 11.5),
            (11.0, 2.5),
            (16.0, 7.5),
            (8.0, 15.5),
        ],
        &[(6.5, 7.0), (11.5, 12.0)],
        &[(5.0, 15.5), (16.0, 15.5)],
    ];
    for line in lines {
        let at = |(x, y): &(f32, f32)| rect.min + vec2(*x, *y) * (rect.width() / 18.0);
        let points = line.iter().map(at).collect();
        painter.add(Shape::line(points, stroke));
    }
}

/// Arrows into the corners.
fn paint_arrows(painter: &Painter, rect: Rect, stroke: Stroke) {
    let scale = rect.width() / 18.0;
    for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        let at = |across: f32, down: f32| rect.center() + vec2(x * across, y * down) * scale;
        let tip = vec![at(2.5, 6.0), at(7.0, 6.0), at(7.0, 1.5)];
        painter.add(Shape::line(tip, stroke));
        painter.line_segment([at(7.0, 6.0), at(2.5, 1.8)], stroke);
    }
}

/// The hamburger icon of the app menu: three bars on the same 18-point
/// grid as the painted icons, at twice the size so that it stays sharp
/// on high-DPI screens. White, tinted where it is drawn.
pub(crate) fn menu_icon_image() -> egui::ColorImage {
    const SIZE: usize = 36;
    let mut pixels = vec![egui::Color32::TRANSPARENT; SIZE * SIZE];
    for center_y in [9_usize, 18, 27] {
        for y in center_y - 1..center_y + 2 {
            for x in 5..31 {
                pixels[y * SIZE + x] = egui::Color32::WHITE;
            }
        }
    }
    egui::ColorImage::new([SIZE, SIZE], pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::Localizer;

    #[test]
    fn menu_icon_has_three_bars() {
        let image = menu_icon_image();
        assert_eq!(image.width(), 36);
        assert_eq!(image.height(), 36);
        let rgba = image.as_raw();
        let white = |x: usize, y: usize| {
            let at = (y * 36 + x) * 4;
            rgba[at..at + 4] == [255, 255, 255, 255]
        };
        // The middle of each bar is white, the gaps between are not.
        for y in [9, 18, 27] {
            assert!(white(18, y), "bar at y={y}");
        }
        for y in [13, 22] {
            assert!(!white(18, y), "gap at y={y}");
        }
        // And nothing outside the bars horizontally.
        assert!(!white(2, 9));
        assert!(!white(33, 9));
    }

    #[test]
    fn tool_names_match_the_previous_english() {
        let localization = Localizer::bootstrap();
        for (key, expected) in [
            ("cursor", "Cursor"),
            ("repair", "Repair"),
            ("gray", "Gray"),
            ("brush", "Brush"),
            ("linear", "Linear"),
            ("radial", "Radial"),
            ("brightness", "Brightness"),
            ("color", "Color"),
            ("wheel", "Wheel"),
            ("subject", "Subject"),
            ("dodge", "Dodge"),
            ("sky", "Sky"),
            ("filmstrip", "Filmstrip"),
        ] {
            assert_eq!(tool_name(&localization, key), expected, "{key}");
        }
        // Reused name messages keep their previous text.
        for (id, expected) in [
            (MessageId::DevelopPeopleName, "People"),
            (MessageId::DevelopFocusBefore, "Before"),
            (MessageId::LibraryCompare, "Compare"),
            (MessageId::LibraryUndo, "Undo"),
            (MessageId::LibraryRedo, "Redo"),
            (MessageId::DevelopToolExportName, "Export"),
            (MessageId::DevelopToolMaskName, "Mask"),
            (MessageId::DevelopToolPeopleSelectLabel, "Select"),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }

    #[test]
    fn plain_help_messages_match_the_previous_english() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (
                MessageId::DevelopToolCursorHelp,
                "Select layers and drag mask handles",
            ),
            (
                MessageId::DevelopToolRepairHelp,
                "Remove dust, blemishes, and thin lines",
            ),
            (
                MessageId::DevelopToolGreyHelp,
                "Click on something that should be neutral gray to set the white balance",
            ),
            (
                MessageId::DevelopToolDodgeHelp,
                "Dodge and burn: paint parts of the photo lighter or darker, little by little",
            ),
            (
                MessageId::DevelopToolCompareHint,
                "Split view: unedited left, edited right. Drag the divider",
            ),
            (
                MessageId::DevelopToolFilmstripHint,
                "Show the photos of the library below",
            ),
            (
                MessageId::DevelopToolExportHint,
                "Add the open photo to the export queue",
            ),
            // Reused hint messages.
            (
                MessageId::DevelopFocusBeforeHint,
                "Show the photo without edits",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
    }

    #[test]
    fn command_help_messages_are_byte_exact() {
        let localization = Localizer::bootstrap();
        let suffix = "\nAdds to the mask of the selected layer. If the background is selected, it creates a layer (Ctrl+Z removes it).";
        for (id, base) in [
            (
                MessageId::DevelopToolLinearHelp,
                "Drag on the photo for a gradient from one side to another.",
            ),
            (
                MessageId::DevelopToolRadialHelp,
                "Drag on the photo for a round gradient.",
            ),
            (
                MessageId::DevelopToolBrightnessHelp,
                "Click on the photo to select everything with that brightness.",
            ),
            (
                MessageId::DevelopToolColorHelp,
                "Click on the photo to select everything with that color.",
            ),
            (
                MessageId::DevelopToolWheelHelp,
                "Select a range of colors in a color wheel.",
            ),
            (
                MessageId::DevelopToolSubjectHelp,
                "Draw a box around something to select it.",
            ),
            (
                MessageId::DevelopToolSkyHelp,
                "Select the sky, without its reflections.",
            ),
        ] {
            let args = MessageArgs::new().with("command", "Ctrl");
            assert_eq!(
                localization.format(id, &args),
                format!("{base}{suffix}"),
                "{id:?}"
            );
        }
        // The people help says "Selecting adds" instead of "Adds".
        let args = MessageArgs::new().with("command", "Ctrl");
        assert_eq!(
            localization.format(MessageId::DevelopToolPeopleHelp, &args),
            "Retouch people, or select their hair, skin, eyes, or other parts.\nSelecting adds to the mask of the selected layer. If the background is selected, it creates a layer (Ctrl+Z removes it)."
        );
    }

    #[test]
    fn brush_help_covers_bound_and_unbound() {
        let localization = Localizer::bootstrap();
        let suffix = "\nAdds to the mask of the selected layer. If the background is selected, it creates a layer (Ctrl+Z removes it).";
        // With a bound shortcut, byte-identical to hint(text, action) + suffix.
        let args = MessageArgs::new()
            .with("shortcut", "B")
            .with("command", "Ctrl");
        assert_eq!(
            localization.format(MessageId::DevelopToolBrushHelp, &args),
            format!("Paint the area that a layer changes (B).{suffix}")
        );
        // Without a binding, the previous hint returned the plain text.
        let args = MessageArgs::new().with("command", "Ctrl");
        assert_eq!(
            localization.format(MessageId::DevelopToolBrushHelpNoShortcut, &args),
            format!("Paint the area that a layer changes.{suffix}")
        );
    }

    #[test]
    fn mask_help_covers_bound_and_unbound() {
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new().with("shortcut", "M");
        assert_eq!(
            localization.format(MessageId::DevelopToolMaskHelp, &args),
            "Color the mask of the selected layer red (M).\nLayers without any changes always show it."
        );
        assert_eq!(
            localization.text(MessageId::DevelopToolMaskHelpNoShortcut),
            "Color the mask of the selected layer red.\nLayers without any changes always show it."
        );
    }

    #[test]
    fn shortcut_hint_format_matches_the_previous_raw_hint() {
        let localization = Localizer::bootstrap();
        // localized_hint formats through this wrapper, like the previous
        // raw format!("{text} ({key})").
        let args = MessageArgs::new()
            .with("action", "Undo")
            .with("shortcut", "Z");
        assert_eq!(
            localization.format(MessageId::ShortcutHint, &args),
            "Undo (Z)"
        );
    }
}
