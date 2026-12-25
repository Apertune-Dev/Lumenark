//! Copying edits to other photos, and develop presets.

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{
    CopiedAdjustments, DevelopPreset, EditChange, ImageSession, ImportPreset, StartingEdits,
    change_edits, copy_edits, rename_develop_preset,
};

use crate::app::LumenarkApp;
use crate::library_sidebar::ui_confirm;
use crate::library_view::{LibraryView, PhotoAction, photo_count};
use crate::preset_dialog::{PresetChange, ui_manage_presets};
use crate::shortcuts::ShortcutAction;
use crate::tool_bar::{Icon, tool_button};

const COPY_HINT: &str = "Copy the adjustments and the look of this photo. Not its layers, crop, \
                         lens correction, and repairs";

pub(crate) enum PresetWindow {
    Save {
        name: String,
        has_focus: bool,
    },
    Manage {
        /// The old and the new name of the preset that is renamed.
        renamed: Option<(String, String)>,
    },
}

fn setting_count(count: usize) -> String {
    format!("{count} setting{}", if count == 1 { "" } else { "s" })
}

impl LumenarkApp {
    /// Render the buttons in the toolbar of Develop.
    pub(crate) fn ui_copy_buttons(&mut self, ui: &mut egui::Ui, has_names: bool) {
        let shortcuts = &self.settings.shortcuts;
        let copy_hint = shortcuts.hint(COPY_HINT, ShortcutAction::CopyAdjustments);
        let paste_hint = shortcuts.hint(
            "Use the copied adjustments for this photo",
            ShortcutAction::PasteAdjustments,
        );
        let copy = tool_button(ui, (Icon::Copy, "Copy edits"), false, has_names);
        if copy.on_hover_text(copy_hint).clicked() {
            self.copy_adjustments(ui.ctx());
        }
        ui.add_enabled_ui(self.copied_adjustments.is_some(), |ui| {
            let paste = tool_button(ui, (Icon::Paste, "Paste edits"), false, has_names);
            let paste = paste
                .on_hover_text(paste_hint)
                .on_disabled_hover_text("Copy the edits of another photo first");
            if paste.clicked() {
                self.paste_adjustments();
            }
        });
    }

    /// Copy the adjustments of the photo that is shown, or selected in the Library.
    pub(crate) fn copy_adjustments(&mut self, ctx: &egui::Context) {
        let current = self.photo_to_copy();
        let open = self.session.as_ref();
        let open = open.filter(|session| current.is_none_or(|id| id == session.image_ref().id));
        let copied = match (open, &self.catalog, current) {
            (Some(session), ..) => Ok(CopiedAdjustments::from_graph(session.graph())),
            (None, Some(catalog), Some(id)) => copy_edits(catalog, id),
            _ => return,
        };
        match copied {
            Ok(Some(copied)) => {
                self.show_status(format!("Copied {}", setting_count(copied.count())));
                self.copied_adjustments = Some(copied);
                self.library.can_paste_edits = true;
                // The key for pasting does not reach the app if the clipboard is empty.
                ctx.copy_text("Lumenark adjustments".into());
            }
            Ok(None) => self.show_status("This photo has no adjustments to copy"),
            Err(e) => self.show_error("Failed to copy the adjustments", &e),
        }
    }

    /// `None` for the open photo.
    fn photo_to_copy(&self) -> Option<ImageId> {
        let is_library = self.module == crate::app::Module::Library;
        let selected = || self.library.selected().first().copied();
        let current = self.library.selection.current;
        is_library.then(|| current.or_else(selected)).flatten()
    }

    /// Use the copied adjustments for the open photo.
    pub(crate) fn paste_adjustments(&mut self) {
        let Some(id) = self.session.as_ref().map(|s| s.image_ref().id) else {
            return;
        };
        self.paste_adjustments_to(&[id]);
    }

    pub(crate) fn paste_adjustments_to(&mut self, ids: &[ImageId]) {
        let Some(copied) = self.copied_adjustments.clone() else {
            return self.show_status("Nothing to paste. Copy the edits of a photo first");
        };
        let what = format!("Pasted {} into", setting_count(copied.count()));
        self.change_edits_of(ids, &EditChange::Paste(Box::new(copied)), &what);
    }

    pub(crate) fn apply_preset_to(&mut self, name: &str, ids: &[ImageId]) {
        if let Some(preset) = self.preset_store.find(name) {
            let change = EditChange::Paste(Box::new(preset.to_copied()));
            self.change_edits_of(ids, &change, &format!("Used “{name}” for"));
        }
    }

    /// Change the edits of photos as one step of their history. The message starts with `what`.
    fn change_edits_of(&mut self, ids: &[ImageId], change: &EditChange, what: &str) {
        let mut changed = 0;
        let mut failed = 0;
        for id in ids {
            let open = self.session.as_mut();
            if let Some(session) = open.filter(|session| session.image_ref().id == *id) {
                changed += usize::from(change_session(session, change));
                self.selection.retain_existing(session);
                self.repair_tool.select(None);
                self.mark_edits_dirty();
                continue;
            }
            let Some(catalog) = &self.catalog else { return };
            match change_edits(catalog, *id, change) {
                Ok(false) => {}
                Ok(true) => {
                    changed += 1;
                    self.library.thumbnails.invalidate(*id);
                }
                Err(e) => {
                    tracing::warn!(error = %e, "Cannot change the edits of a photo");
                    failed += 1;
                }
            }
        }
        if self.compare_photo_id.is_some_and(|id| ids.contains(&id)) {
            // It is loaded again with the new edits.
            self.compare_session = None;
        }
        let mut message = match changed {
            0 => "Nothing changed. The photos already look like that".to_string(),
            _ => format!("{what} {}", photo_count(changed)),
        };
        if failed > 0 {
            message += &format!(". {} failed", photo_count(failed));
        }
        self.show_status(message);
    }

    /// Ask before all edits of photos are removed.
    pub(crate) fn ui_reset_photos(&mut self, ctx: &egui::Context) {
        let ids = &self.library.photos_to_reset;
        if ids.is_empty() {
            return;
        }
        let title = format!("Reset the edits of {}?", photo_count(ids.len()));
        let text = "Adjustments, layers, crop, and repairs are removed. The history of each photo \
                    in Develop keeps the earlier edits.";
        let Some(is_confirmed) = ui_confirm(ctx, &title, text, "Reset edits") else {
            return;
        };
        let ids = std::mem::take(&mut self.library.photos_to_reset);
        if is_confirmed {
            self.change_edits_of(&ids, &EditChange::Reset, "Reset");
        }
    }

    /// Render the presets in the panel beside the photo.
    pub(crate) fn ui_presets(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let id = session.image_ref().id;
        let can_save = CopiedAdjustments::from_graph(session.graph()).is_some();
        egui::CollapsingHeader::new("Presets")
            .default_open(false)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let save = ui
                        .add_enabled(can_save, egui::Button::new("Save as preset…"))
                        .on_hover_text("Save the adjustments and the look for other photos")
                        .on_disabled_hover_text("This photo has no adjustments to save");
                    if save.clicked() {
                        self.preset_window = Some(PresetWindow::Save {
                            name: String::new(),
                            has_focus: false,
                        });
                    }
                    let manage = egui::Button::new("Rename or delete…");
                    let has_presets = !self.preset_store.presets().is_empty();
                    if ui.add_enabled(has_presets, manage).clicked() {
                        self.preset_window = Some(PresetWindow::Manage { renamed: None });
                    }
                });
                ui.add_space(4.0);
                let mut chosen = None;
                for preset in self.preset_store.presets() {
                    if ui.button(&preset.name).clicked() {
                        chosen = Some(preset.name.clone());
                    }
                }
                if self.preset_store.presets().is_empty() {
                    ui.weak("No saved presets");
                }
                if let Some(name) = chosen {
                    self.apply_preset_to(&name, &[id]);
                }
            });
        ui.add_space(4.0);
    }

    /// Render the dialogs for presets.
    pub(crate) fn ui_preset_window(&mut self, ctx: &egui::Context) {
        let Some(window) = &mut self.preset_window else {
            return;
        };
        let store = &self.preset_store;
        let mut saved = None;
        let mut change = None;
        let mut is_done = false;
        let modal = egui::Modal::new(egui::Id::unique("develop presets")).show(ctx, |ui| {
            ui.set_width(380.0);
            match window {
                PresetWindow::Save { name, has_focus } => {
                    ui.heading("Save as preset");
                    ui.add_space(8.0);
                    let field = egui::TextEdit::singleline(name).hint_text("Name");
                    let field = ui.add(field.desired_width(f32::INFINITY));
                    if !std::mem::replace(has_focus, true) {
                        field.request_focus();
                    }
                    let is_enter =
                        field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let name = name.trim();
                    let is_known = store.find(name).is_some();
                    if is_known {
                        let text = "This replaces the preset with the same name";
                        ui.colored_label(ui.visuals().warn_fg_color, text);
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let label = if is_known { "Replace" } else { "Save" };
                        let button = ui.add_enabled(!name.is_empty(), egui::Button::new(label));
                        if button.clicked() || (is_enter && !name.is_empty()) {
                            saved = Some(name.to_string());
                        }
                        is_done = ui.button("Cancel").clicked();
                    });
                }
                PresetWindow::Manage { renamed } => {
                    ui.heading("Presets");
                    ui.add_space(8.0);
                    change = ui_manage_presets(ui, store, renamed, |preset| {
                        setting_count(preset.to_copied().count())
                    });
                    ui.add_space(8.0);
                    is_done = ui.button("Close").clicked();
                }
            }
        });
        if is_done || saved.is_some() || modal.should_close() {
            self.preset_window = None;
        }
        if let Some(name) = saved {
            self.save_preset(name);
        }
        if let Some(change) = change {
            self.change_preset(change);
        }
    }

    fn save_preset(&mut self, name: String) {
        let Some(session) = &self.session else { return };
        if let Some(preset) = DevelopPreset::from_graph(name, session.graph()) {
            let message = format!("Saved the preset “{}”", preset.name);
            self.preset_store.upsert(preset);
            self.save_presets(message);
        }
    }

    fn change_preset(&mut self, change: PresetChange) {
        match change {
            PresetChange::Rename { from, to } => {
                let (store, catalog) = (&mut self.preset_store, self.catalog.as_ref());
                match rename_develop_preset(store, catalog, &from, &to) {
                    Ok(true) => self.show_status(format!("Renamed the preset to “{to}”")),
                    Ok(false) => self.show_status("There already is a preset with this name"),
                    Err(e) => self.show_error("Failed to rename the preset", &e),
                }
                self.rename_starting_edits(&from, &to);
            }
            PresetChange::Delete(name) => {
                self.preset_store.remove(&name);
                self.save_presets(format!("Deleted the preset “{name}”"));
            }
        }
    }

    /// Import presets can use a develop preset.
    fn rename_starting_edits(&mut self, from: &str, to: &str) {
        let uses = |preset: &&ImportPreset| preset.edits == StartingEdits::Preset(from.into());
        let presets = self.import_presets.presets().iter().filter(uses);
        let changed: Vec<_> = presets.cloned().collect();
        for preset in changed {
            let edits = StartingEdits::Preset(to.to_string());
            self.import_presets.upsert(ImportPreset { edits, ..preset });
        }
        if let Err(e) = self.import_presets.save() {
            self.show_error("Failed to save the import presets", &e);
        }
    }

    fn save_presets(&mut self, message: String) {
        match self.preset_store.save() {
            Ok(()) => self.show_status(message),
            Err(e) => self.show_error("Failed to save the presets", &e),
        }
    }

    /// The names for the menus of the Library.
    pub(crate) fn update_preset_names(&mut self) {
        let names = self.preset_store.presets().iter().map(|p| &p.name);
        if !self.library.develop_presets.iter().eq(names.clone()) {
            self.library.develop_presets = names.cloned().collect();
        }
    }
}

/// Returns whether the edits of an open photo are different now.
fn change_session(session: &mut ImageSession, change: &EditChange) -> bool {
    // Changes until now are a step of their own.
    session.finish_step();
    let before = session.history().current_position();
    change.apply(session.graph_mut());
    session.finish_step();
    session.history().current_position() != before
}

impl LibraryView {
    /// Render what can be done with the edits of the selected photos.
    pub(crate) fn ui_edit_actions(&self, ui: &mut egui::Ui, action: &mut Option<PhotoAction>) {
        if ui.button("Copy edits").on_hover_text(COPY_HINT).clicked() {
            *action = Some(PhotoAction::CopyEdits);
        }
        let paste = ui
            .add_enabled(self.can_paste_edits, egui::Button::new("Paste edits"))
            .on_hover_text("Use the copied adjustments for all selected photos")
            .on_disabled_hover_text("Copy the edits of a photo first");
        if paste.clicked() {
            *action = Some(PhotoAction::PasteEdits);
        }
        if self.can_paste_repairs && ui.button("Paste repairs").clicked() {
            *action = Some(PhotoAction::PasteRepairs);
        }
        if !self.develop_presets.is_empty() {
            ui.menu_button("Use preset", |ui| {
                for name in &self.develop_presets {
                    if ui.button(name).clicked() {
                        *action = Some(PhotoAction::ApplyPreset(name.clone()));
                    }
                }
            });
        }
        self.ui_template_choice(ui, action);
        if ui.button("Reset edits…").clicked() {
            *action = Some(PhotoAction::AskToReset);
        }
    }
}
