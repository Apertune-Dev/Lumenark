//! Shows only the photo, without panels.

use eframe::egui::{self, Align2, Color32, FontId, Rect, Vec2, vec2};
use lumenark_core::{Flag, ImageId};
use lumenark_services::ImageSession;

use crate::app::{LumenarkApp, Module};
use crate::develop::mask_tools::CanvasTool;
use crate::develop::tool_bar::{Icon, view_button};
use crate::library::filter::ui_stars;
use crate::shortcuts::ShortcutAction;
use crate::theme;

/// Seconds until the information fades out.
const VISIBLE_SECONDS: f64 = 2.0;
/// The tools appear when the pointer is as close to the bottom edge.
const TOOLS_HEIGHT: f32 = 110.0;

/// Exists while the panels are hidden.
pub(crate) struct FocusMode {
    /// When the user did something last, in seconds since the start.
    active_at: f64,
    before: ViewBefore,
}

/// What is shown again afterwards.
struct ViewBefore {
    photo: Option<ImageId>,
    view: (f32, Vec2),
    compare_position: Option<f32>,
    show_before: bool,
    loupe_active: bool,
    tool: CanvasTool,
}

/// Show a panel, or let it slide out of the window.
pub(crate) fn show_panel(
    ui: &mut egui::Ui,
    panel: egui::Panel,
    is_shown: bool,
    contents: impl FnOnce(&mut egui::Ui),
) {
    // Panels are only hidden by the app, not by dragging them.
    let mut is_expanded = is_shown;
    panel
        .drag_to_open(false)
        .show_collapsible(ui, &mut is_expanded, contents);
}

impl LumenarkApp {
    pub(crate) fn is_focused(&self) -> bool {
        self.focus_mode.is_some()
    }

    /// Whether there is a single photo to show.
    pub(crate) fn can_focus(&self) -> bool {
        match self.module {
            Module::Library => {
                let current = self.library.selection.current;
                current.is_some_and(|id| !self.library.with_originals(vec![id]).is_empty())
                    && !self.compare_active
                    && !self.import.is_choosing()
                    && !self.tether.is_live()
            }
            Module::Develop => self.session.is_some(),
            Module::Export | Module::Print => false,
        }
    }

    pub(crate) fn enter_focus_mode(&mut self, ctx: &egui::Context) {
        if self.is_focused() || !self.can_focus() {
            return;
        }
        if self.module == Module::Library
            && !self.loupe_active
            && let Some(id) = self.library.selection.current
        {
            self.open_from_library(ctx, id);
        }
        self.focus_mode = Some(FocusMode {
            active_at: ctx.input(|i| i.time),
            before: ViewBefore {
                photo: self.session.as_ref().map(|s| s.image_ref().id),
                view: self.canvas.view(),
                compare_position: self.canvas.compare_position,
                show_before: self.show_before,
                loupe_active: self.loupe_active,
                // Nothing can be edited without the panels.
                tool: std::mem::replace(&mut self.mask_tools.tool, CanvasTool::None),
            },
        });
        // Opening photos does not leave the Library then.
        self.loupe_active |= self.module == Module::Library;
        self.canvas.is_full = true;
        self.canvas.reset_view();
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
    }

    pub(crate) fn ui_focus_mode_button(&mut self, ui: &mut egui::Ui, has_name: bool) {
        let text = "Show only the photo, without panels";
        let hint = self
            .settings
            .shortcuts
            .hint(text, ShortcutAction::ToggleFocusMode);
        let button = ui.add_enabled_ui(self.can_focus(), |ui| {
            view_button(ui, (Icon::WholeWindow, "Focus mode"), false, has_name)
        });
        if button
            .inner
            .on_hover_text(hint)
            .on_disabled_hover_text("Select a photo first")
            .clicked()
        {
            self.enter_focus_mode(ui.ctx());
        }
    }

    pub(crate) fn leave_focus_mode(&mut self, ctx: &egui::Context) {
        let Some(FocusMode { before, .. }) = self.focus_mode.take() else {
            return;
        };
        self.canvas.is_full = false;
        self.canvas.reset_view();
        self.mask_tools.tool = before.tool;
        if self.module == Module::Library {
            self.loupe_active = before.loupe_active;
            if !self.loupe_active {
                // It would show up in Develop.
                self.cancel_opening();
            }
        }
        self.canvas.compare_position = before.compare_position;
        self.show_before = false;
        if before.photo == self.session.as_ref().map(|s| s.image_ref().id) {
            self.canvas.set_view(before.view);
            self.show_before = before.show_before;
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(true));
    }

    /// Leave the mode if there is nothing to show any more, for example because the photo was
    /// removed or a camera started its live view.
    pub(crate) fn check_focus_mode(&mut self, ctx: &egui::Context) {
        let is_opening = self.opening.is_some();
        if self.is_focused() && !self.can_focus() && !is_opening {
            self.leave_focus_mode(ctx);
        }
    }

    /// Returns whether the other shortcuts must not be used.
    pub(crate) fn handle_focus_mode_shortcuts(&mut self, ctx: &egui::Context) -> bool {
        let shortcuts = self.settings.shortcuts.clone();
        let toggles = shortcuts.consume(ShortcutAction::ToggleFocusMode, ctx);
        if !self.is_focused() {
            if toggles {
                self.enter_focus_mode(ctx);
            }
            return self.is_focused();
        }
        // Escape works as well if the shortcut for closing was changed.
        let escape =
            |i: &mut egui::InputState| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
        if toggles || shortcuts.consume(ShortcutAction::Cancel, ctx) || ctx.input_mut(escape) {
            self.leave_focus_mode(ctx);
            return true;
        }
        if shortcuts.consume(ShortcutAction::PreviousPhoto, ctx) {
            self.open_neighbor(ctx, -1);
        } else if shortcuts.consume(ShortcutAction::NextPhoto, ctx) {
            self.open_neighbor(ctx, 1);
        } else if shortcuts.consume(ShortcutAction::ShowBefore, ctx) {
            self.toggle_before();
        } else if shortcuts.consume(ShortcutAction::ToggleCompare, ctx) {
            self.toggle_compare();
        } else if shortcuts.consume(ShortcutAction::Redo, ctx) {
            self.travel(ImageSession::redo);
        } else if shortcuts.consume(ShortcutAction::Undo, ctx) {
            self.travel(ImageSession::undo);
        }
        if let Some(id) = self.current_photo()
            && self.library.library.image(id).is_some()
        {
            self.handle_mark_shortcuts(ctx, &[id]);
        }
        true
    }

    pub(crate) fn toggle_before(&mut self) {
        self.show_before = !self.show_before && self.session.is_some();
        self.camera_jpeg.close();
        if self.show_before {
            self.canvas.compare_position = None;
        }
    }

    /// Render the photo in the whole window, with what is known about it on top.
    pub(crate) fn ui_focus_mode(&mut self, ui: &mut egui::Ui) {
        self.reload_library();
        let area = ui.available_rect_before_wrap();
        if self.session.is_some() {
            self.ui_canvas(ui);
        } else {
            ui.painter()
                .rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
        }

        let ctx = ui.ctx().clone();
        let (now, is_active, pointer) = ctx.input(|i| {
            let is_active = !i.events.is_empty() || i.pointer.is_moving() || i.pointer.any_down();
            (i.time, is_active, i.pointer.latest_pos())
        });
        let Some(mode) = &mut self.focus_mode else {
            return;
        };
        if is_active || self.opening.is_some() {
            mode.active_at = now;
        }
        let left = mode.active_at + VISIBLE_SECONDS - now;
        let is_visible = left > 0.0;
        if is_visible {
            ctx.request_repaint_after_secs(left as f32 + 0.01);
        }
        let opacity = ctx.animate_bool(egui::Id::unique("focus_mode_info"), is_visible);
        self.paint_focus_info(ui, area, opacity);

        let tools = Rect::from_min_max(area.left_bottom() - vec2(0.0, TOOLS_HEIGHT), area.max);
        let is_near = pointer.is_some_and(|pointer| tools.contains(pointer));
        let id = egui::Id::unique("focus_mode_tools");
        let opacity = ctx.animate_bool(id, is_visible && is_near);
        if opacity > 0.0 {
            self.ui_focus_tools(&ctx, area, opacity);
        }
    }

    /// Paint the name of the photo and the zoom. The status bar with errors is hidden as well.
    fn paint_focus_info(&self, ui: &egui::Ui, area: Rect, opacity: f32) {
        if opacity <= 0.0 {
            return;
        }
        let image = self
            .current_photo()
            .and_then(|id| self.library.library.image(id))
            .or(self.session.as_ref().map(ImageSession::image_ref));
        let mut text = image
            .map(|image| image.filename.clone())
            .unwrap_or_default();
        if self.opening.is_some() {
            text += "  ·  Opening…";
        } else if let Some(session) = &self.session {
            let size = session.size();
            text += &format!("  ·  {}", self.canvas.zoom_text(ui.ctx(), area, size));
        }
        let mut lines = vec![(text, Color32::WHITE)];
        if let Some(error) = self.shown_error() {
            lines.push((error.to_string(), Color32::from_rgb(255, 130, 130)));
        }

        let painter = ui.painter_at(area);
        let mut corner = area.min + vec2(16.0, 16.0);
        for (text, color) in lines {
            let color = color.gamma_multiply(opacity);
            let font = FontId::proportional(14.0);
            let text = painter.layout(text, font, color, area.width() - 60.0);
            let place = Rect::from_min_size(corner, text.size() + vec2(20.0, 12.0));
            let background = Color32::from_black_alpha(170).gamma_multiply(opacity);
            painter.rect_filled(place, 4.0, background);
            painter.galley(place.min + vec2(10.0, 6.0), text, color);
            corner.y = place.bottom() + 6.0;
        }
    }

    /// Render common tools at the bottom.
    fn ui_focus_tools(&mut self, ctx: &egui::Context, area: Rect, opacity: f32) {
        egui::Area::new(egui::Id::unique("focus_mode_toolbar"))
            .order(egui::Order::Foreground)
            .pivot(Align2::CENTER_BOTTOM)
            .fixed_pos(area.center_bottom() - vec2(0.0, 24.0))
            .show(ctx, |ui| {
                ui.set_opacity(opacity);
                egui::Frame::popup(ui.style()).show(ui, |ui| {
                    ui.horizontal(|ui| {
                        // The icons are higher than the text.
                        ui.set_min_height(28.0);
                        self.ui_focus_buttons(ui, area);
                    });
                });
            });
    }

    fn ui_focus_buttons(&mut self, ui: &mut egui::Ui, area: Rect) {
        let shortcuts = self.settings.shortcuts.clone();
        let hint = |text: &str, action| shortcuts.hint(text, action);
        for (name, text, action, distance) in [
            ("⏴", "Previous photo", ShortcutAction::PreviousPhoto, -1),
            ("⏵", "Next photo", ShortcutAction::NextPhoto, 1),
        ] {
            if ui.button(name).on_hover_text(hint(text, action)).clicked() {
                self.open_neighbor(ui.ctx(), distance);
            }
        }
        let current = self.current_photo();
        if let Some(image) = current.and_then(|id| self.library.library.image(id)) {
            let (ids, rating, old_flag) = ([image.id], image.rating, image.flag);
            ui.separator();
            if let Some(rating) = ui_stars(ui, rating) {
                self.change_library(|library, catalog| library.set_rating(catalog, &ids, rating));
            }
            for (flag, name, action) in [
                (Flag::Pick, "Pick", ShortcutAction::FlagPick),
                (Flag::Reject, "Reject", ShortcutAction::FlagReject),
            ] {
                let is_on = old_flag == flag;
                let button = ui.selectable_label(is_on, name);
                if button.on_hover_text(hint(name, action)).clicked() {
                    let flag = if is_on { Flag::None } else { flag };
                    self.change_library(|library, catalog| library.set_flag(catalog, &ids, flag));
                }
            }
        }
        ui.separator();
        let before = ui.selectable_label(self.show_before, "Before");
        let text = hint("Show the photo without edits", ShortcutAction::ShowBefore);
        if before.on_hover_text(text).clicked() {
            self.toggle_before();
        }
        let is_comparing = self.canvas.compare_position.is_some();
        let compare = ui.selectable_label(is_comparing, "Compare");
        let text = hint("Unedited left, edited right", ShortcutAction::ToggleCompare);
        if compare.on_hover_text(text).clicked() {
            self.toggle_compare();
        }
        self.ui_camera_jpeg_button(ui, false);
        self.ui_focus_points_button(ui, false);
        self.ui_second_window_button(ui, false);
        ui.separator();
        if let Some(size) = self.session.as_ref().map(ImageSession::size) {
            // The buttons are made for a corner on the right.
            let layout = egui::Layout::right_to_left(egui::Align::Center);
            let place = vec2(132.0, ui.available_height());
            ui.allocate_ui_with_layout(place, layout, |ui| {
                self.canvas.ui_zoom_buttons(ui, area, size);
            });
            ui.separator();
        }
        let text = hint("Show the panels again", ShortcutAction::ToggleFocusMode);
        if ui.button("Exit").on_hover_text(text + " or Esc").clicked() {
            self.leave_focus_mode(ui.ctx());
        }
    }
}
