//! Another window with the photo, for a second screen.

use std::sync::Arc;

use eframe::egui::{self, ViewportBuilder, ViewportCommand, ViewportId, vec2};
use eframe::egui_wgpu::RenderState;
use lumenark_core::ImageId;
use lumenark_services::Shown;

use crate::app::{LumenarkApp, Module};
use crate::develop::canvas::ImageCanvas;
use crate::develop::preview::PreviewTexture;
use crate::develop::tool_bar::{Icon, view_button};
use crate::icon;
use crate::localization::{MessageArgs, MessageId};
use crate::pen::is_finger;
use crate::screens::colors::WindowScreen;
use crate::screens::hdr::WindowHdr;
use crate::screens::map::ScreenMap;
use crate::shortcuts::ShortcutAction;
use crate::theme;

pub(crate) struct SecondWindow {
    is_open: bool,
    /// Zoom and position, independent of the main window.
    pub canvas: ImageCanvas,
    pub preview: PreviewTexture,
    /// Can be another one than that of the main window.
    pub screen: WindowScreen,
    pub hdr: WindowHdr,
    icon: Option<Arc<egui::IconData>>,
    /// The screen that the window fills when it opens, as an index.
    pub monitor: Option<usize>,
    /// Where the pen or the mouse is, on the photo.
    pub pointer: Option<[f32; 2]>,
    /// Whether a button is held there, or was released in this frame.
    is_pressed: bool,
    pub is_released: bool,
    /// The photo that is only opened to show it here, because it is selected in the Library.
    follows: Option<ImageId>,
    /// The selected photo that was opened last. Not again, in case that failed.
    tried: Option<ImageId>,
}

impl SecondWindow {
    pub fn new(render_state: Option<RenderState>, screen: WindowScreen, hdr: WindowHdr) -> Self {
        Self {
            is_open: false,
            canvas: ImageCanvas::full(),
            preview: PreviewTexture::new(render_state),
            screen,
            hdr,
            icon: None,
            monitor: None,
            pointer: None,
            is_pressed: false,
            is_released: false,
            follows: None,
            tried: None,
        }
    }

    /// The user chose a photo, so it is shown in the main window as well.
    pub fn stop_following(&mut self) {
        self.follows = None;
        self.tried = None;
    }

    /// Whether the main window keeps showing the grid when this photo is ready.
    pub fn is_only_here(&self, id: Option<ImageId>) -> bool {
        id.is_some() && self.follows == id
    }
}

pub(crate) fn viewport_id() -> ViewportId {
    ViewportId::from_hash_of("second_window")
}

impl LumenarkApp {
    pub(crate) fn toggle_second_window(&mut self) {
        self.second_screens.stop_waiting();
        if self.second_window.is_open {
            self.close_second_window();
        } else {
            self.open_second_window();
        }
    }

    /// Open the window, on the chosen screen if it is connected.
    pub(crate) fn open_second_window(&mut self) {
        let chosen = &self.settings.second_screen;
        let window = &mut self.second_window;
        window.monitor = self.second_screens.index_of(chosen);
        window.is_open = true;
        window.stop_following();
        window.canvas.reset_view();
    }

    /// Unfinished strokes stay as they are.
    pub(crate) fn close_second_window(&mut self) {
        let window = &mut self.second_window;
        window.is_open = false;
        window.stop_following();
        window.pointer = None;
        window.is_pressed = false;
        self.mask_tools.stop_painting();
        self.repair_tool.stop_painting();
    }

    /// Whether the user holds a button or the pen in one of the windows.
    pub(crate) fn is_any_pointer_down(&self, ctx: &egui::Context) -> bool {
        self.second_window.is_pressed || ctx.input(|i| i.pointer.any_down())
    }

    pub(crate) fn has_second_window(&self) -> bool {
        self.second_window.is_open
    }

    pub(crate) fn ui_second_window_button(&mut self, ui: &mut egui::Ui, has_name: bool) {
        let localization = self.localization.clone();
        let hint = self.settings.shortcuts.localized_hint(
            &localization,
            MessageId::ScreensSecondWindowButtonHint,
            ShortcutAction::ToggleSecondWindow,
        );
        // The same button name as in the Library, for the same action.
        let name = localization.text(MessageId::LibrarySecondWindow);
        let label = (Icon::SecondWindow, name.as_str());
        if view_button(ui, label, self.has_second_window(), has_name)
            .on_hover_text(hint)
            .clicked()
        {
            self.toggle_second_window();
        }
    }

    /// Open the photo that is selected in the grid, without leaving it.
    fn follow_selection(&mut self, ctx: &egui::Context) {
        let has_grid = self.module == Module::Library
            && !self.loupe_active
            && !self.compare_active
            && !self.import.is_choosing();
        let Some(id) = self.library.selection.current.filter(|_| has_grid) else {
            return;
        };
        if self.second_window.tried == Some(id) || self.current_photo() == Some(id) {
            return;
        }
        let Some(image) = self.library.library.image(id) else {
            return;
        };
        let path = image.path.clone();
        self.second_window.follows = Some(id);
        self.second_window.tried = Some(id);
        self.load(ctx, path, Some(id));
    }

    /// Show the window if it is open. It has to be called for every frame of the main window.
    pub(crate) fn ui_second_window(&mut self, ctx: &egui::Context) {
        self.second_window.is_released = false;
        if !self.second_window.is_open {
            return;
        }
        self.follow_selection(ctx);
        // Keys must not change photos behind a dialog of the main window.
        let is_blocked = ctx.memory(|memory| memory.top_modal_layer().is_some());
        let localization = self.localization.clone();
        // Complete messages keep the previous titles byte-identical, with the
        // raw file name as a named argument. The shared window_title helper is
        // not used: it would add the development suffix that these titles
        // never had.
        let title = match &self.session {
            Some(session) => {
                let filename = &session.image_ref().filename;
                let args = MessageArgs::new().with("filename", filename.as_str());
                localization.format(MessageId::ScreensSecondWindowTitlePhoto, &args)
            }
            None => localization.text(MessageId::ScreensSecondWindowTitleNoPhoto),
        };
        let load = || Arc::new(icon::load());
        let icon = self.second_window.icon.get_or_insert_with(load);
        let mut builder = ViewportBuilder::default()
            .with_title(title)
            .with_app_id(icon::APP_ID)
            .with_icon(Arc::clone(icon))
            .with_min_inner_size([320.0, 240.0])
            .with_inner_size([960.0, 640.0]);
        if let Some(monitor) = self.second_window.monitor {
            builder = builder.with_monitor(monitor);
        }
        ctx.show_viewport_immediate(viewport_id(), builder, |ui, _| {
            let ctx = ui.ctx().clone();
            let is_hdr = self.is_any_window_hdr();
            let window = &mut self.second_window;
            let has_new_colors = window.screen.update(&ctx, is_hdr);
            if window.hdr.update(&ctx, &self.settings.hdr) || has_new_colors {
                self.apply_second_screen();
            }
            self.handle_second_window_keys(&ctx, is_blocked);
            let has_tools = self.has_tablet_tools(&ctx);
            if has_tools {
                self.ui_tablet_bar(ui);
            }
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| self.ui_second_canvas(ui, has_tools && !is_blocked));
            let (is_closing, has_events) =
                ctx.input(|i| (i.viewport().close_requested(), !i.events.is_empty()));
            let window = &mut self.second_window;
            window.is_pressed = ctx.input(|i| i.pointer.any_down());
            window.is_released = ctx.input(|i| i.pointer.any_released());
            if is_closing {
                self.close_second_window();
            }
            if has_events || is_closing {
                // The main window was drawn before.
                ctx.request_repaint_of(ViewportId::ROOT);
            }
        });
    }

    fn handle_second_window_keys(&mut self, ctx: &egui::Context, is_blocked: bool) {
        self.handle_tablet_keys(ctx, is_blocked);
        let shortcuts = &self.settings.shortcuts;
        let is_full_screen = is_full_screen(ctx);
        // The focus mode belongs to the main window. This is the same for this one.
        if shortcuts.consume(ShortcutAction::ToggleFocusMode, ctx) {
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(!is_full_screen));
        }
        let escape =
            |i: &mut egui::InputState| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape);
        if ctx.input_mut(escape) && is_full_screen {
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
        }
        if !is_blocked {
            self.handle_keyboard_shortcuts(ctx);
        }
    }

    /// Render the photo, and the tool that is used if `has_tools`.
    fn ui_second_canvas(&mut self, ui: &mut egui::Ui, has_tools: bool) {
        let localization = self.localization.clone();
        self.second_window.pointer = None;
        let area = ui.available_rect_before_wrap();
        let Some(session) = &self.session else {
            ui.painter()
                .rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
            let color = theme::canvas_text_color(ui.ctx());
            ui.centered_and_justified(|ui| {
                ui.colored_label(color, localization.text(MessageId::DevelopNoPhotoOpen))
            });
            return;
        };
        let geometry = session.graph().geometry;
        // Cropping shows another part of the photo in the main window.
        let is_editing = has_tools
            && self.module == Module::Develop
            && !self.show_before
            && !self.mask_tools.tool.is_crop()
            && self.shown_opening().is_none();
        let layer = self.selection.primary().filter(|_| is_editing);
        let shown = Shown {
            geometry,
            mask: layer.and_then(|layer| self.shown_mask_of(layer)),
            is_unedited: false,
        };
        let photo_size = session.photo_size();
        let size = geometry.output_size(photo_size);
        let ctx = ui.ctx().clone();
        let mut result = Ok(());
        let window = &mut self.second_window;
        window.canvas.fingers_move = self.settings.second_window.fingers_move;
        let view = window.canvas.view();
        window.canvas.ui(ui, size, |view| {
            let preview = &mut window.preview;
            let frame;
            (frame, result) = preview.update(&ctx, &self.renderer, session, view, shown);
            frame
        });
        let drawn = window.canvas.image_rect(area, size);
        let new_view = window.canvas.view();
        let is_followed = self.settings.second_window.main_follows;
        if is_followed && view != new_view && !self.mask_tools.tool.is_crop() {
            self.canvas.set_view(new_view);
        }
        if let Err(e) = result {
            self.show_message_error(MessageId::ErrorSecondWindowUpdate, &*e);
        }
        let map = ScreenMap::new(drawn, &geometry, photo_size);
        self.paint_focus_points(ui, area, &map);
        if is_editing && self.mask_tools.tool.paints() {
            self.ui_canvas_tools(ui, area, &map);
        }
        let pointer = ui.input(|i| i.pointer.hover_pos());
        let pointer = pointer.filter(|at| has_tools && area.contains(*at));
        self.second_window.pointer = pointer
            .filter(|_| !is_finger(ui.ctx()))
            .map(|at| map.to_photo(at));
        if has_tools {
            // The bar has a button for the full screen.
            self.second_window
                .canvas
                .ui_zoom_localized(ui, &localization, area, size);
        } else if ui.rect_contains_pointer(area) {
            self.ui_second_window_tools(ui, area, size);
        }
    }

    /// Render the buttons, which are only there while the pointer is in the window.
    fn ui_second_window_tools(&mut self, ui: &mut egui::Ui, area: egui::Rect, size: [u32; 2]) {
        let localization = self.localization.clone();
        self.second_window
            .canvas
            .ui_zoom_localized(ui, &localization, area, size);
        let is_full_screen = is_full_screen(ui.ctx());
        let hint = self.settings.shortcuts.localized_hint(
            &localization,
            MessageId::ScreensSecondWindowFullScreenHint,
            ShortcutAction::ToggleFocusMode,
        );
        let corner = egui::Rect::from_min_size(area.left_top(), vec2(200.0, 32.0));
        let builder = egui::UiBuilder::new().max_rect(corner.shrink(6.0));
        ui.scope_builder(builder, |ui| {
            let name = if is_full_screen {
                localization.text(MessageId::ScreensSecondWindowLeaveFullScreen)
            } else {
                localization.text(MessageId::ScreensSecondWindowFullScreen)
            };
            if ui.button(name).on_hover_text(hint).clicked() {
                let command = ViewportCommand::Fullscreen(!is_full_screen);
                ui.ctx().send_viewport_cmd(command);
            }
        });
    }
}

pub(crate) fn is_full_screen(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::{Localizer, StatusMessage, TECHNICAL_DETAILS};
    use crate::shortcuts::Shortcuts;

    #[test]
    fn exact_english_for_the_second_window_messages() {
        let localization = Localizer::bootstrap();
        // The titles keep their previous bytes, including the en dash.
        let args = MessageArgs::new().with("filename", "photo.jpg");
        assert_eq!(
            localization.format(MessageId::ScreensSecondWindowTitlePhoto, &args),
            "photo.jpg – Lumenark"
        );
        assert_eq!(
            localization.text(MessageId::ScreensSecondWindowTitleNoPhoto),
            "Second window – Lumenark"
        );
        // The button label and the empty canvas reuse the shared messages.
        assert_eq!(
            localization.text(MessageId::LibrarySecondWindow),
            "Second window"
        );
        assert_eq!(
            localization.text(MessageId::DevelopNoPhotoOpen),
            "No photo is open"
        );
        for (id, expected) in [
            (
                MessageId::ScreensSecondWindowButtonHint,
                "Show the photo in a window for another screen",
            ),
            (
                MessageId::ScreensSecondWindowFullScreenHint,
                "Without a frame",
            ),
            (MessageId::ScreensSecondWindowFullScreen, "Full screen"),
            (
                MessageId::ScreensSecondWindowLeaveFullScreen,
                "Leave full screen",
            ),
        ] {
            assert_eq!(localization.text(id), expected, "{id:?}");
        }
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::ErrorSecondWindowUpdate, &args),
            "Failed to update the second window: disk failure"
        );
    }

    #[test]
    fn hints_combine_the_text_with_the_shortcut() {
        let localization = Localizer::bootstrap();
        let mut shortcuts = Shortcuts::default();
        // Without a key, the hint is the complete message alone.
        shortcuts.set(ShortcutAction::ToggleSecondWindow, None);
        assert_eq!(
            shortcuts.localized_hint(
                &localization,
                MessageId::ScreensSecondWindowButtonHint,
                ShortcutAction::ToggleSecondWindow,
            ),
            "Show the photo in a window for another screen"
        );
        shortcuts.set(ShortcutAction::ToggleFocusMode, None);
        assert_eq!(
            shortcuts.localized_hint(
                &localization,
                MessageId::ScreensSecondWindowFullScreenHint,
                ShortcutAction::ToggleFocusMode,
            ),
            "Without a frame"
        );
        // With a key, the previous wrapper adds it in parentheses. The key
        // token itself is platform-specific, so only the text is exact here.
        let shortcuts = Shortcuts::default();
        let hint = shortcuts.localized_hint(
            &localization,
            MessageId::ScreensSecondWindowButtonHint,
            ShortcutAction::ToggleSecondWindow,
        );
        assert!(
            hint.starts_with("Show the photo in a window for another screen (")
                && hint.ends_with(')'),
            "{hint}"
        );
    }

    #[test]
    fn the_update_error_owns_its_arguments_and_rerenders_from_its_source() {
        let localization = Localizer::bootstrap();
        let details = String::from("disk failure");
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, details.as_str());
        let mut status = StatusMessage::localized(
            &localization,
            MessageId::ErrorSecondWindowUpdate,
            &args,
            true,
        );
        // The status owns its arguments; the borrowed values can go away.
        drop(args);
        drop(details);
        assert_eq!(
            status.text(),
            "Failed to update the second window: disk failure"
        );
        assert!(status.is_error());
        // A language change re-renders from the retained ID and arguments.
        status.reload(&localization);
        assert_eq!(
            status.text(),
            "Failed to update the second window: disk failure"
        );
    }

    #[test]
    fn the_viewport_identity_is_unchanged() {
        assert_eq!(
            viewport_id(),
            egui::ViewportId::from_hash_of("second_window")
        );
    }
}
