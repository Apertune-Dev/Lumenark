//! Another window with the photo, for a second screen.

use std::sync::Arc;

use eframe::egui::{self, ViewportBuilder, ViewportCommand, ViewportId, vec2};
use eframe::egui_wgpu::RenderState;
use lumenark_core::ImageId;
use lumenark_services::Shown;

use crate::app::{LumenarkApp, Module};
use crate::canvas::ImageCanvas;
use crate::icon;
use crate::preview::PreviewTexture;
use crate::screen_colors::WindowScreen;
use crate::screen_hdr::WindowHdr;
use crate::screen_map::ScreenMap;
use crate::shortcuts::ShortcutAction;
use crate::theme;
use crate::tool_bar::{Icon, tool_button};

pub(crate) struct SecondWindow {
    is_open: bool,
    /// Zoom and position, independent of the main window.
    pub canvas: ImageCanvas,
    pub preview: PreviewTexture,
    /// Can be another one than that of the main window.
    pub screen: WindowScreen,
    pub hdr: WindowHdr,
    icon: Option<Arc<egui::IconData>>,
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
        let window = &mut self.second_window;
        window.is_open = !window.is_open;
        window.stop_following();
        window.canvas.reset_view();
    }

    pub(crate) fn has_second_window(&self) -> bool {
        self.second_window.is_open
    }

    pub(crate) fn ui_second_window_button(&mut self, ui: &mut egui::Ui, has_name: bool) {
        let shortcuts = &self.settings.shortcuts;
        let hint = "Show the photo in a window for another screen";
        let hint = shortcuts.hint(hint, ShortcutAction::ToggleSecondWindow);
        let label = (Icon::SecondWindow, "Second window");
        if tool_button(ui, label, self.has_second_window(), has_name)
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
        if !self.second_window.is_open {
            return;
        }
        self.follow_selection(ctx);
        // Keys must not change photos behind a dialog of the main window.
        let is_blocked = ctx.memory(|memory| memory.top_modal_layer().is_some());
        let title = match &self.session {
            Some(session) => format!("{} – Lumenark", session.image_ref().filename),
            None => "Second window – Lumenark".to_string(),
        };
        let load = || Arc::new(icon::load());
        let icon = self.second_window.icon.get_or_insert_with(load);
        let builder = ViewportBuilder::default()
            .with_title(title)
            .with_app_id(icon::APP_ID)
            .with_icon(Arc::clone(icon))
            .with_min_inner_size([320.0, 240.0])
            .with_inner_size([960.0, 640.0]);
        ctx.show_viewport_immediate(viewport_id(), builder, |ui, _| {
            let ctx = ui.ctx().clone();
            let is_hdr = self.is_any_window_hdr();
            let window = &mut self.second_window;
            let has_new_colors = window.screen.update(&ctx, is_hdr);
            if window.hdr.update(&ctx, &self.settings.hdr) || has_new_colors {
                self.apply_second_screen();
            }
            self.handle_second_window_keys(&ctx, is_blocked);
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(ui, |ui| self.ui_second_canvas(ui));
            let (is_closing, has_events) =
                ctx.input(|i| (i.viewport().close_requested(), !i.events.is_empty()));
            if is_closing {
                self.second_window.is_open = false;
            }
            if has_events || is_closing {
                // The main window was drawn before.
                ctx.request_repaint_of(ViewportId::ROOT);
            }
        });
    }

    fn handle_second_window_keys(&mut self, ctx: &egui::Context, is_blocked: bool) {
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

    fn ui_second_canvas(&mut self, ui: &mut egui::Ui) {
        let area = ui.available_rect_before_wrap();
        let Some(session) = &self.session else {
            ui.painter()
                .rect_filled(area, 0.0, theme::canvas_color(ui.ctx()));
            let color = theme::canvas_text_color(ui.ctx());
            ui.centered_and_justified(|ui| ui.colored_label(color, "No photo is open"));
            return;
        };
        let geometry = session.graph().geometry;
        let shown = Shown {
            geometry,
            mask: None,
            is_unedited: false,
        };
        let photo_size = session.photo_size();
        let size = geometry.output_size(photo_size);
        let ctx = ui.ctx().clone();
        let mut result = Ok(());
        let window = &mut self.second_window;
        window.canvas.ui(ui, size, |view| {
            let preview = &mut window.preview;
            let frame;
            (frame, result) = preview.update(&ctx, &self.renderer, session, view, shown);
            frame
        });
        let drawn = window.canvas.image_rect(area, size);
        if let Err(e) = result {
            self.show_error("Failed to update the second window", &*e);
        }
        self.paint_focus_points(ui, area, &ScreenMap::new(drawn, &geometry, photo_size));
        if ui.rect_contains_pointer(area) {
            self.ui_second_window_tools(ui, area, size);
        }
    }

    /// Render the buttons, which are only there while the pointer is in the window.
    fn ui_second_window_tools(&mut self, ui: &mut egui::Ui, area: egui::Rect, size: [u32; 2]) {
        self.second_window.canvas.ui_zoom(ui, area, size);
        let is_full_screen = is_full_screen(ui.ctx());
        let shortcuts = &self.settings.shortcuts;
        let hint = shortcuts.hint("Without a frame", ShortcutAction::ToggleFocusMode);
        let corner = egui::Rect::from_min_size(area.left_top(), vec2(200.0, 32.0));
        let builder = egui::UiBuilder::new().max_rect(corner.shrink(6.0));
        ui.scope_builder(builder, |ui| {
            let name = if is_full_screen {
                "Leave full screen"
            } else {
                "Full screen"
            };
            if ui.button(name).on_hover_text(hint).clicked() {
                let command = ViewportCommand::Fullscreen(!is_full_screen);
                ui.ctx().send_viewport_cmd(command);
            }
        });
    }
}

fn is_full_screen(ctx: &egui::Context) -> bool {
    ctx.input(|i| i.viewport().fullscreen.unwrap_or(false))
}
