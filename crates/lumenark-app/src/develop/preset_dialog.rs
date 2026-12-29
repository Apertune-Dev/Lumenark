//! The list for renaming and deleting presets, used by all kinds that have no list of their own.

use eframe::egui;
use lumenark_services::{Preset, PresetStore};

use crate::localization::{Localizer, MessageId};

/// What the user chose in the list.
pub(crate) enum PresetChange {
    Rename { from: String, to: String },
    Delete(String),
}

/// Render all presets. `renamed` has the old and the new name of the one that is renamed, and
/// `note` is shown beside the name.
pub(crate) fn ui_manage_presets<P: Preset>(
    ui: &mut egui::Ui,
    localization: &Localizer,
    store: &PresetStore<P>,
    renamed: &mut Option<(String, String)>,
    note: impl Fn(&P) -> String,
) -> Option<PresetChange> {
    let mut change = None;
    if store.presets().is_empty() {
        ui.weak(localization.text(MessageId::DevelopManageEmpty));
    }
    egui::ScrollArea::vertical()
        .max_height(300.0)
        .show(ui, |ui| {
            for preset in store.presets() {
                let is_renamed = |names: &&mut (String, String)| names.0 == preset.name();
                if let Some((from, to)) = renamed.as_mut().filter(is_renamed) {
                    let mut is_done = false;
                    ui.horizontal(|ui| {
                        let id = ui.scope_id().with("new_name");
                        let is_new = ui.ctx().read_response(id).is_none();
                        let field = egui::TextEdit::singleline(to).id(id).desired_width(200.0);
                        let field = ui.add(field);
                        if is_new {
                            field.request_focus();
                        }
                        let enter = field.lost_focus()
                            && ui.input(|input| input.key_pressed(egui::Key::Enter));
                        let name = to.trim();
                        let is_free = !name.is_empty() && store.find(name).is_none();
                        let button = ui
                            .add_enabled(
                                is_free,
                                egui::Button::new(
                                    localization.text(MessageId::DevelopActionRename),
                                ),
                            )
                            .on_disabled_hover_text(
                                localization.text(MessageId::DevelopRenameDisabledHint),
                            );
                        if button.clicked() || (enter && is_free) {
                            change = Some(PresetChange::Rename {
                                from: from.clone(),
                                to: name.to_string(),
                            });
                            is_done = true;
                        }
                        is_done |= ui
                            .button(localization.text(MessageId::DialogCancel))
                            .clicked();
                    });
                    if is_done {
                        *renamed = None;
                    }
                    continue;
                }
                ui.horizontal(|ui| {
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui
                            .button(localization.text(MessageId::DevelopActionDelete))
                            .clicked()
                        {
                            change = Some(PresetChange::Delete(preset.name().to_string()));
                        }
                        if ui
                            .button(localization.text(MessageId::DevelopActionRename))
                            .clicked()
                        {
                            let name = preset.name().to_string();
                            *renamed = Some((name.clone(), name));
                        }
                        ui.weak(note(preset));
                        ui.with_layout(egui::Layout::left_to_right(egui::Align::Center), |ui| {
                            ui.add(egui::Label::new(preset.name()).truncate());
                        });
                    });
                });
            }
        });
    change
}
