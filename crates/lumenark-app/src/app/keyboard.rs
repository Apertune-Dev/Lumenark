//! What keyboard shortcuts do.

use eframe::egui;
use lumenark_services::ImageSession;

use crate::app::{LumenarkApp, Module};
use crate::develop::mask_tools::CanvasTool;
use crate::localization::{MessageArgs, MessageId};
use crate::shortcuts::{ShortcutAction, take_pressed};

impl LumenarkApp {
    pub(crate) fn are_shortcuts_blocked(&self, ctx: &egui::Context) -> bool {
        // Letters belong to a text field while the user types in it.
        ctx.text_edit_focused()
            // Keys must not change photos behind a dialog.
            || ctx.memory(|memory| memory.top_modal_layer().is_some())
            // Don't trigger shortcuts while rebinding in settings.
            || self.settings_window.shortcuts.is_listening()
    }

    /// Handle global keyboard shortcuts.
    pub(crate) fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        if self.are_shortcuts_blocked(ctx) {
            return;
        }
        let shortcuts = &self.settings.shortcuts;
        let has_window = self.settings_window.is_open() || self.about_open;
        if has_window
            && !egui::Popup::is_any_open(ctx)
            && shortcuts.consume(ShortcutAction::Cancel, ctx)
        {
            self.settings_window.close();
            self.about_open = false;
        }
        if shortcuts.consume(ShortcutAction::Settings, ctx) {
            self.settings_window.open(None);
        } else if shortcuts.consume(ShortcutAction::Export, ctx) {
            if self.can_export() {
                self.open_export();
            }
        } else if shortcuts.consume(ShortcutAction::Import, ctx) && self.catalog.is_some() {
            self.set_module(Module::Library);
            self.open_import_view(ctx, self.library.folder_for_import());
        }
        self.handle_capture_shortcut(ctx);
        self.handle_focus_points_shortcut(ctx);
        self.handle_camera_jpeg_shortcut(ctx);
        let shortcuts = &self.settings.shortcuts;
        if shortcuts.consume(ShortcutAction::ToggleSecondWindow, ctx) {
            self.toggle_second_window();
        }
        if self.handle_focus_mode_shortcuts(ctx) {
            return;
        }
        if self.module == Module::Library {
            self.handle_library_shortcuts(ctx);
            return;
        }

        if self.shown_opening().is_some() {
            // The others would change the photo before it.
            self.handle_neighbor_shortcuts(ctx);
            return;
        }

        let shortcuts = self.settings.shortcuts.clone();

        // Extra modifiers are ignored, so the ones with Shift come first.
        if shortcuts.consume(ShortcutAction::Redo, ctx) {
            self.travel(ImageSession::redo);
        } else if shortcuts.consume(ShortcutAction::Undo, ctx) {
            self.travel(ImageSession::undo);
        } else if shortcuts.consume(ShortcutAction::NewLayer, ctx) {
            self.set_module(Module::Develop);
            self.add_whole_layer();
        }

        // Elsewhere, the tools and the selected layers are not visible.
        if self.module == Module::Develop {
            self.handle_develop_shortcuts(ctx);
        }
    }

    fn handle_neighbor_shortcuts(&mut self, ctx: &egui::Context) {
        // On the keyboard, they change a slider that has the focus.
        let has_focus = ctx.memory(|memory| memory.focused().is_some());
        let shortcuts = &self.settings.shortcuts;
        let is_pressed =
            |action| take_pressed(action, ctx) || (!has_focus && shortcuts.consume(action, ctx));
        if is_pressed(ShortcutAction::PreviousPhoto) {
            self.open_neighbor(ctx, -1);
        } else if is_pressed(ShortcutAction::NextPhoto) {
            self.open_neighbor(ctx, 1);
        }
    }

    fn handle_develop_shortcuts(&mut self, ctx: &egui::Context) {
        self.handle_neighbor_shortcuts(ctx);
        let shortcuts = self.settings.shortcuts.clone();
        if let Some(id) = self.session.as_ref().map(|s| s.image_ref().id)
            && self.library.library.image(id).is_some()
        {
            self.handle_mark_shortcuts(ctx, &[id]);
        }
        if shortcuts.consume(ShortcutAction::UngroupLayers, ctx) {
            self.ungroup_selected_layers();
        } else if shortcuts.consume(ShortcutAction::GroupLayers, ctx) {
            self.group_selected_layers();
        } else if shortcuts.consume(ShortcutAction::DuplicateLayer, ctx) {
            self.duplicate_selected_layers();
        } else if shortcuts.consume(ShortcutAction::ToggleLayer, ctx) {
            self.toggle_selected_layers();
        } else if shortcuts.consume(ShortcutAction::Delete, ctx) {
            if self.mask_tools.tool == CanvasTool::Repair {
                self.remove_selected_repair();
            } else {
                self.delete_selected_layers();
            }
        } else if shortcuts.consume(ShortcutAction::CopyAdjustments, ctx) {
            self.copy_adjustments(ctx);
        } else if shortcuts.consume(ShortcutAction::PasteAdjustments, ctx) {
            self.paste_adjustments(ctx);
        } else if shortcuts.consume(ShortcutAction::BrushSizeDown, ctx) {
            self.change_brush_size(false);
        } else if shortcuts.consume(ShortcutAction::BrushSizeUp, ctx) {
            self.change_brush_size(true);
        } else if shortcuts.consume(ShortcutAction::ShowBefore, ctx) && self.session.is_some() {
            self.toggle_before();
        } else if shortcuts.consume(ShortcutAction::ToggleCompare, ctx) && self.session.is_some() {
            self.toggle_compare();
        } else if shortcuts.consume(ShortcutAction::ToggleMaskOverlay, ctx) {
            self.mask_tools.show_mask = !self.mask_tools.show_mask;
        } else if shortcuts.consume(ShortcutAction::ToggleFilmstrip, ctx) {
            self.settings.show_filmstrip = !self.settings.show_filmstrip;
            self.save_settings();
        } else if shortcuts.consume(ShortcutAction::ToolCrop, ctx) {
            self.choose_tool(CanvasTool::Crop);
        } else if shortcuts.consume(ShortcutAction::ToolBrush, ctx) {
            self.choose_tool(CanvasTool::Brush);
        } else if shortcuts.consume(ShortcutAction::ToolDodgeBurn, ctx) {
            self.switch_dodge_burn();
        } else if shortcuts.consume(ShortcutAction::ToolRepair, ctx) {
            self.choose_tool(CanvasTool::Repair);
        } else if shortcuts.consume(ShortcutAction::ToolGrey, ctx) {
            self.toggle_grey_picker();
        } else if shortcuts.consume(ShortcutAction::ToolCursor, ctx)
            || shortcuts.consume(ShortcutAction::Cancel, ctx)
            || (self.mask_tools.tool.is_crop() && shortcuts.consume(ShortcutAction::OpenPhoto, ctx))
        {
            self.choose_tool(CanvasTool::None);
        }
    }

    /// Change the size of the tool that is used.
    fn change_brush_size(&mut self, is_larger: bool) {
        if self.mask_tools.tool == CanvasTool::Repair {
            self.change_repair_size(is_larger);
        } else {
            let step = if is_larger { 0.01 } else { -0.01 };
            self.mask_tools.brush.change_size(step);
        }
    }

    /// Toggle the before/after comparison slider on the canvas.
    pub(crate) fn toggle_compare(&mut self) {
        self.canvas.compare_position = match self.canvas.compare_position {
            Some(_) => None,
            None => Some(0.5),
        };
        self.show_before = false;
        self.camera_jpeg.close();
        let message = if self.canvas.compare_position.is_some() {
            MessageId::StatusCompareOn
        } else {
            MessageId::StatusCompareOff
        };
        self.show_message(message, &MessageArgs::new());
    }
}
