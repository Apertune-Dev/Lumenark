//! Copying edits to other photos, and develop presets.

use std::collections::HashSet;

use eframe::egui;
use lumenark_core::{CameraProfile, ImageId};
use lumenark_services::{
    CopiedAdjustments, CopiedEdits, DevelopPreset, EditChange, ImageSession, ImportPreset,
    ProfileCheck, StartingEdits, change_edits, copy_edits, rename_develop_preset,
};

use crate::app::LumenarkApp;
use crate::controls::section_localized;
use crate::develop::preset_dialog::{PresetChange, ui_manage_presets};
use crate::develop::profile_text::{imported_profile_hint, profile_hint, profile_name};
use crate::develop::tool_bar::{Icon, tool_button};
use crate::library::sidebar::ui_confirm_localized;
use crate::library::view::{LibraryView, PhotoAction};
use crate::localization::{Localizer, MessageArgs, MessageId, OwnedMessageArgs};
use crate::shortcuts::ShortcutAction;
use crate::tasks::{TaskError, TaskResult};

/// The operation behind a change of edits. It is owned and presentation-neutral,
/// so the result status renders again in a new catalog without recomputing the
/// change. Names are raw values and stay verbatim.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PendingOperation {
    /// Paste copied adjustments with this many settings.
    Paste { settings: usize },
    /// Use the camera profile with this raw name.
    Profile { name: String },
    /// Apply the develop preset with this raw name.
    Preset { name: String },
    /// Remove all edits.
    Reset,
}

/// Edits that wait until it is known which photos can use their camera profile.
pub struct PendingEdits {
    ids: Vec<ImageId>,
    change: EditChange,
    operation: PendingOperation,
}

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

/// The stable select key for whether a count is zero, for the result messages.
pub(crate) fn presence(count: usize) -> &'static str {
    if count == 0 { "zero" } else { "nonzero" }
}

/// The complete result message of a change of edits, with owned arguments so
/// the status renders again after a language change. `changed`, `unfit`, and
/// `failed` are numeric arguments with their own plurals; the `*-kind`
/// arguments are stable select keys that include or omit the complete clauses.
/// No preformatted count or translated clause is embedded.
pub(crate) fn change_result_message(
    operation: &PendingOperation,
    changed: usize,
    unfit: usize,
    failed: usize,
) -> (MessageId, OwnedMessageArgs) {
    if changed == 0 {
        // This shape does not name the operation.
        let args = MessageArgs::new()
            .with("unfit-kind", presence(unfit))
            .with("unfit", unfit)
            .with("failed-kind", presence(failed))
            .with("failed", failed);
        return (MessageId::DevelopStatusNothingChanged, args.to_owned());
    }
    let args = MessageArgs::new()
        .with("changed", changed)
        .with("unfit-kind", presence(unfit))
        .with("unfit", unfit)
        .with("failed-kind", presence(failed))
        .with("failed", failed);
    let (id, args) = match operation {
        PendingOperation::Paste { settings } => (
            MessageId::DevelopStatusPasted,
            args.with("settings", *settings),
        ),
        PendingOperation::Profile { name } => (
            MessageId::DevelopStatusProfileUsed,
            args.with("name", name.as_str()),
        ),
        PendingOperation::Preset { name } => (
            MessageId::DevelopStatusPresetUsed,
            args.with("name", name.as_str()),
        ),
        PendingOperation::Reset => (MessageId::DevelopStatusReset, args),
    };
    (id, args.to_owned())
}

impl LumenarkApp {
    /// Render the buttons in the toolbar of Develop.
    pub(crate) fn ui_copy_buttons(&mut self, ui: &mut egui::Ui, has_names: bool) {
        let localization = self.localization.clone();
        let shortcuts = &self.settings.shortcuts;
        let copy_hint = shortcuts.localized_hint(
            &localization,
            MessageId::DevelopCopyEditsHint,
            ShortcutAction::CopyAdjustments,
        );
        let paste_hint = shortcuts.localized_hint(
            &localization,
            MessageId::DevelopPasteEditsHint,
            ShortcutAction::PasteAdjustments,
        );
        let copy_label = localization.text(MessageId::DevelopCopyEdits);
        let copy = tool_button(ui, (Icon::Copy, &copy_label), false, has_names);
        if copy.on_hover_text(copy_hint).clicked() {
            self.copy_adjustments(ui.ctx());
        }
        ui.add_enabled_ui(self.copied_adjustments.is_some(), |ui| {
            let paste_label = localization.text(MessageId::DevelopPasteEdits);
            let paste = tool_button(ui, (Icon::Paste, &paste_label), false, has_names);
            let paste = paste.on_hover_text(paste_hint).on_disabled_hover_text(
                localization.text(MessageId::DevelopPasteEditsDisabledHint),
            );
            if paste.clicked() {
                self.paste_adjustments(ui.ctx());
            }
        });
    }

    /// Copy the adjustments of the photo that is shown, or selected in the Library.
    pub(crate) fn copy_adjustments(&mut self, ctx: &egui::Context) {
        let current = self.photo_to_copy();
        let open = self.session.as_ref();
        let open = open.filter(|session| current.is_none_or(|id| id == session.image_ref().id));
        let copied = match (open, &self.catalog, current) {
            (Some(session), ..) => Ok(CopiedEdits::from_graph(session.graph())),
            (None, Some(catalog), Some(id)) => copy_edits(catalog, id),
            _ => return,
        };
        match copied {
            Ok(Some(copied)) => {
                let args = MessageArgs::new().with("count", copied.count());
                self.show_message(MessageId::DevelopStatusCopiedSettings, &args);
                self.copied_adjustments = Some(copied);
                self.library.can_paste_edits = true;
                // The key for pasting does not reach the app if the clipboard is empty.
                ctx.copy_text("Lumenark adjustments".into());
            }
            Ok(None) => {
                self.show_message(MessageId::DevelopStatusNothingToCopy, &MessageArgs::new());
            }
            Err(e) => self.show_service_error(MessageId::DevelopErrorCopyEdits, &e),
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
    pub(crate) fn paste_adjustments(&mut self, ctx: &egui::Context) {
        let Some(id) = self.session.as_ref().map(|s| s.image_ref().id) else {
            return;
        };
        self.paste_adjustments_to(ctx, &[id]);
    }

    pub(crate) fn paste_adjustments_to(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        let Some(copied) = self.copied_adjustments.clone() else {
            return self.show_message(MessageId::DevelopStatusNothingToPaste, &MessageArgs::new());
        };
        let operation = PendingOperation::Paste {
            settings: copied.count(),
        };
        self.start_change(ctx, ids, EditChange::Paste(Box::new(copied)), operation);
    }

    /// Use a camera profile for all photos that can use it.
    pub(crate) fn use_profile_for(
        &mut self,
        ctx: &egui::Context,
        profile: CameraProfile,
        ids: &[ImageId],
    ) {
        // The stored profile name is a raw value and stays verbatim.
        let operation = PendingOperation::Profile {
            name: profile.name().to_string(),
        };
        let change = EditChange::Paste(Box::new(CopiedEdits::only_profile(profile)));
        self.start_change(ctx, ids, change, operation);
    }

    /// Change edits, after checking which photos can use the camera profile if there is one.
    fn start_change(
        &mut self,
        ctx: &egui::Context,
        ids: &[ImageId],
        change: EditChange,
        operation: PendingOperation,
    ) {
        let check = match (change.profile(), &self.catalog) {
            (Some(profile), Some(catalog)) => ProfileCheck::new(catalog, profile.clone(), ids),
            (None, _) => return self.change_edits_of(ids, &change, &operation),
            // Without a library, nobody knows whether it fits.
            (_, None) => {
                return self.change_fitting(ids, &change, &operation, Some(&HashSet::new()));
            }
        };
        let check = match check {
            Ok(check) => check,
            Err(e) => return self.show_service_error(MessageId::DevelopErrorChangeEdits, &e),
        };
        let pending = PendingEdits {
            ids: ids.to_vec(),
            change,
            operation,
        };
        if check.is_slow() {
            let pending = Box::new(pending);
            let args = MessageArgs::new().with("count", ids.len());
            self.show_message(MessageId::DevelopStatusCheckingProfile, &args);
            let done = |fitting| TaskResult::ProfileChecked { pending, fitting };
            self.tasks.run(ctx, move || Ok(check.run()), done);
        } else {
            self.finish_profile_check(&pending, Ok(check.run()));
        }
    }

    pub(crate) fn finish_profile_check(
        &mut self,
        pending: &PendingEdits,
        fitting: Result<HashSet<ImageId>, TaskError>,
    ) {
        let PendingEdits {
            ids,
            change,
            operation,
        } = pending;
        let fitting = match fitting {
            Ok(fitting) => fitting,
            Err(e) => return self.show_task_error(MessageId::DevelopErrorCheckProfile, e.as_ref()),
        };
        self.change_fitting(ids, change, operation, Some(&fitting));
    }

    pub(crate) fn apply_preset_to(&mut self, ctx: &egui::Context, name: &str, ids: &[ImageId]) {
        if let Some(preset) = self.preset_store.find(name) {
            let change = EditChange::Paste(Box::new(preset.to_copied().into()));
            let operation = PendingOperation::Preset {
                name: name.to_string(),
            };
            self.start_change(ctx, ids, change, operation);
        }
    }

    /// Change the edits of photos as one step of their history.
    fn change_edits_of(
        &mut self,
        ids: &[ImageId],
        change: &EditChange,
        operation: &PendingOperation,
    ) {
        self.change_fitting(ids, change, operation, None);
    }

    /// Photos that are not in `fitting` do not get the camera profile.
    fn change_fitting(
        &mut self,
        ids: &[ImageId],
        change: &EditChange,
        operation: &PendingOperation,
        fitting: Option<&HashSet<ImageId>>,
    ) {
        let without_profile = change.without_profile();
        let mut changed = 0;
        let mut failed = 0;
        let mut unfit = 0;
        for id in ids {
            let fits = fitting.is_none_or(|fitting| fitting.contains(id));
            unfit += usize::from(!fits);
            let change = if fits { change } else { &without_profile };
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
        let (id, args) = change_result_message(operation, changed, unfit, failed);
        self.show_message(id, &args.as_args());
    }

    /// Ask before all edits of photos are removed.
    pub(crate) fn ui_reset_photos(&mut self, ctx: &egui::Context) {
        let ids = &self.library.photos_to_reset;
        if ids.is_empty() {
            return;
        }
        let localization = self.localization.clone();
        let args = MessageArgs::new().with("count", ids.len());
        let title = localization.format(MessageId::DevelopResetQuestion, &args);
        let text = localization.text(MessageId::DevelopResetText);
        let accept = localization.text(MessageId::DevelopResetAccept);
        let Some(is_confirmed) = ui_confirm_localized(ctx, &localization, &title, &text, &accept)
        else {
            return;
        };
        let ids = std::mem::take(&mut self.library.photos_to_reset);
        if is_confirmed {
            self.change_edits_of(&ids, &EditChange::Reset, &PendingOperation::Reset);
        }
    }

    /// Render the presets in the Looks tab.
    pub(crate) fn ui_presets(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let id = session.image_ref().id;
        let can_save = CopiedAdjustments::from_graph(session.graph()).is_some();
        let localization = self.localization.clone();
        section_localized(
            ui,
            &localization,
            "presets_section",
            localization.text(MessageId::DevelopPresetsTitle),
            true,
            false,
            |ui| {
                // Long words would widen the whole panel otherwise.
                ui.horizontal_wrapped(|ui| {
                    let save = ui
                        .add_enabled(
                            can_save,
                            egui::Button::new(localization.text(MessageId::DevelopSaveAsPreset)),
                        )
                        .on_hover_text(localization.text(MessageId::DevelopSaveAsPresetHint))
                        .on_disabled_hover_text(
                            localization.text(MessageId::DevelopSaveAsPresetDisabledHint),
                        );
                    if save.clicked() {
                        self.preset_window = Some(PresetWindow::Save {
                            name: String::new(),
                            has_focus: false,
                        });
                    }
                    let manage =
                        egui::Button::new(localization.text(MessageId::DevelopRenameOrDelete));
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
                    ui.weak(localization.text(MessageId::DevelopNoPresets));
                }
                if let Some(name) = chosen {
                    self.apply_preset_to(ui.ctx(), &name, &[id]);
                }
            },
        );
        ui.add_space(4.0);
    }

    /// Render the dialogs for presets.
    pub(crate) fn ui_preset_window(&mut self, ctx: &egui::Context) {
        let Some(window) = &mut self.preset_window else {
            return;
        };
        let localization = self.localization.clone();
        let store = &self.preset_store;
        let mut saved = None;
        let mut change = None;
        let mut is_done = false;
        let modal = egui::Modal::new(egui::Id::unique("develop presets")).show(ctx, |ui| {
            ui.set_width(380.0);
            match window {
                PresetWindow::Save { name, has_focus } => {
                    ui.heading(localization.text(MessageId::DevelopSavePresetTitle));
                    ui.add_space(8.0);
                    let field = egui::TextEdit::singleline(name)
                        .hint_text(localization.text(MessageId::DevelopPresetNameHint));
                    let field = ui.add(field.desired_width(f32::INFINITY));
                    if !std::mem::replace(has_focus, true) {
                        field.request_focus();
                    }
                    let is_enter =
                        field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                    let name = name.trim();
                    let is_known = store.find(name).is_some();
                    if is_known {
                        let text = localization.text(MessageId::DevelopPresetReplaceWarning);
                        ui.colored_label(ui.visuals().warn_fg_color, text);
                    }
                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        let label = if is_known {
                            localization.text(MessageId::DevelopActionReplace)
                        } else {
                            localization.text(MessageId::DevelopActionSave)
                        };
                        let button = ui.add_enabled(!name.is_empty(), egui::Button::new(label));
                        if button.clicked() || (is_enter && !name.is_empty()) {
                            saved = Some(name.to_string());
                        }
                        is_done = ui
                            .button(localization.text(MessageId::DialogCancel))
                            .clicked();
                    });
                }
                PresetWindow::Manage { renamed } => {
                    ui.heading(localization.text(MessageId::DevelopPresetsTitle));
                    ui.add_space(8.0);
                    change = ui_manage_presets(ui, &localization, store, renamed, |preset| {
                        // A standalone count label beside the name, formatted for
                        // this widget; it is never embedded in a status sentence.
                        let args = MessageArgs::new().with("count", preset.to_copied().count());
                        localization.format(MessageId::DevelopSettingCount, &args)
                    });
                    ui.add_space(8.0);
                    is_done = ui
                        .button(localization.text(MessageId::DevelopActionClose))
                        .clicked();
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
            // The raw preset name is an owned argument, so the saved status
            // renders again after a language change.
            let args = MessageArgs::new()
                .with("name", preset.name.as_str())
                .to_owned();
            self.preset_store.upsert(preset);
            self.save_presets(MessageId::DevelopStatusPresetSaved, &args.as_args());
        }
    }

    fn change_preset(&mut self, change: PresetChange) {
        match change {
            PresetChange::Rename { from, to } => {
                let (store, catalog) = (&mut self.preset_store, self.catalog.as_ref());
                match rename_develop_preset(store, catalog, &from, &to) {
                    Ok(true) => {
                        let args = MessageArgs::new().with("name", to.as_str());
                        self.show_message(MessageId::DevelopStatusPresetRenamed, &args);
                    }
                    Ok(false) => {
                        self.show_message(
                            MessageId::DevelopStatusPresetNameTaken,
                            &MessageArgs::new(),
                        );
                    }
                    Err(e) => self.show_service_error(MessageId::DevelopErrorPresetRename, &e),
                }
                self.rename_starting_edits(&from, &to);
            }
            PresetChange::Delete(name) => {
                self.preset_store.remove(&name);
                let args = MessageArgs::new().with("name", name.as_str());
                self.save_presets(MessageId::DevelopStatusPresetDeleted, &args);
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
            self.show_message_error(MessageId::DevelopErrorImportPresetsSave, &e);
        }
    }

    fn save_presets(&mut self, id: MessageId, args: &MessageArgs) {
        match self.preset_store.save() {
            Ok(()) => self.show_message(id, args),
            Err(e) => self.show_message_error(MessageId::DevelopErrorPresetsSave, &e),
        }
    }

    /// The names for the menus of the Library.
    pub(crate) fn update_preset_names(&mut self) {
        let names = self.preset_store.presets().iter().map(|p| &p.name);
        if !self.library.develop_presets.iter().eq(names.clone()) {
            self.library.develop_presets = names.cloned().collect();
        }
        self.library.camera_profiles = self.look_panel.imported_profiles();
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
    /// Menu to choose the camera profile of the selected photos.
    fn ui_profile_choice(
        &self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        let mut images = self
            .selection
            .ids
            .iter()
            .filter_map(|id| self.library.image(*id));
        let has_raw = images.any(|image| image.format.is_raw());
        let menu = ui.add_enabled_ui(has_raw, |ui| {
            ui.menu_button(
                localization.text(MessageId::DevelopCameraProfileMenu),
                |ui| {
                    let mut choose = |ui: &mut egui::Ui, profile: &CameraProfile, hint: &str| {
                        if ui
                            .button(profile_name(localization, profile))
                            .on_hover_text(hint)
                            .clicked()
                        {
                            *action = Some(PhotoAction::UseProfile(profile.clone()));
                        }
                    };
                    for profile in &CameraProfile::BUILT_IN {
                        choose(ui, profile, &profile_hint(localization, profile));
                    }
                    let embedded = CameraProfile::Embedded;
                    choose(ui, &embedded, &profile_hint(localization, &embedded));
                    if !self.camera_profiles.is_empty() {
                        ui.separator();
                    }
                    for (profile, camera) in &self.camera_profiles {
                        choose(
                            ui,
                            profile,
                            &imported_profile_hint(localization, camera.as_deref()),
                        );
                    }
                },
            );
        });
        menu.response
            .on_disabled_hover_text(localization.text(MessageId::DevelopCameraProfileDisabledHint));
    }

    /// Render what can be done with the edits of the selected photos.
    pub(crate) fn ui_edit_actions(
        &self,
        ui: &mut egui::Ui,
        localization: &Localizer,
        action: &mut Option<PhotoAction>,
    ) {
        if ui
            .button(localization.text(MessageId::DevelopCopyEdits))
            .on_hover_text(localization.text(MessageId::DevelopCopyEditsHint))
            .clicked()
        {
            *action = Some(PhotoAction::CopyEdits);
        }
        let paste = ui
            .add_enabled(
                self.can_paste_edits,
                egui::Button::new(localization.text(MessageId::DevelopPasteEdits)),
            )
            .on_hover_text(localization.text(MessageId::DevelopPasteEditsHintSelection))
            .on_disabled_hover_text(
                localization.text(MessageId::DevelopPasteEditsDisabledHintSelection),
            );
        if paste.clicked() {
            *action = Some(PhotoAction::PasteEdits);
        }
        if self.can_paste_repairs
            && ui
                .button(localization.text(MessageId::DevelopPasteRepairs))
                .clicked()
        {
            *action = Some(PhotoAction::PasteRepairs);
        }
        if !self.develop_presets.is_empty() {
            ui.menu_button(localization.text(MessageId::DevelopUsePresetMenu), |ui| {
                for name in &self.develop_presets {
                    if ui.button(name).clicked() {
                        *action = Some(PhotoAction::ApplyPreset(name.clone()));
                    }
                }
            });
        }
        self.ui_profile_choice(ui, localization, action);
        self.ui_template_choice(ui, localization, action);
        if ui
            .button(localization.text(MessageId::DevelopResetEdits))
            .clicked()
        {
            *action = Some(PhotoAction::AskToReset);
        }
    }
}

/// Test fixtures live here, not in production catalogs.
#[cfg(test)]
pub(crate) mod tests_support {
    use crate::localization::{
        CatalogEntry, CatalogMetadata, CatalogRegistry, Direction, Localizer, Origin, Review,
        Technical, app_message_registry,
    };

    /// Synthetic formatting tokens, including reordered arguments, not a
    /// natural-language translation. Missing messages fall back to English per
    /// message. Independent reviewer `develop-lens-review`
    /// (child-93c6484dff4450eac8853e88) technically validated the ORIGINAL 17
    /// entries (develop-profile-name through develop-lens-not-found) on
    /// 2026-12-28 solely as formatting-test tokens, not as native-language,
    /// rights, production, or complete branch-coverage approval.
    ///
    /// Independent reviewer `develop-final-review`
    /// (child-a269571c160a7132068be980) technically validated the 11 NEW entries
    /// after develop-lens-not-found on 2026-12-28 with the same limited scope.
    /// All 28 entries are technically validated as formatting-test tokens;
    /// subset key coverage and untested branches are not complete branch-
    /// coverage approval. `review = unreviewed`; this test fixture creates no
    /// translation batch or production catalog.
    const SYNTHETIC: &str = r#"# lumenark: tag = de
# lumenark: autonym = Synthetic
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

develop-profile-name = { $profile ->
    [standard] profile-standard
    [neutral] profile-neutral
    [flat] profile-flat
    [linear] profile-linear
    [embedded] profile-embedded
   *[file] { $name }
}
develop-profile-hint = { $profile ->
    [standard] hint-standard
    [neutral] hint-neutral
    [flat] hint-flat
    [linear] hint-linear
    [embedded] hint-embedded
   *[file] hint-file
}
develop-profile-imported-hint = { $camera-kind ->
    [known] imported-known:{ $camera }
   *[any] imported-any
}
develop-status-pasted = { $changed ->
    [one] C1={ $changed };
   *[other] C={ $changed };
} { $settings ->
    [one] S1={ $settings }
   *[other] S={ $settings }
}{ $unfit-kind ->
    [zero] { "" }
   *[nonzero] { ". " }U={ $unfit }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }F={ $failed }
}
develop-status-nothing-changed = { $unfit-kind ->
    [zero] N0
   *[nonzero] N={ $unfit }
}{ $failed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }F={ $failed }
}
develop-status-preset-saved = saved:{ $name }
develop-status-template-saved = template:{ $name }
develop-status-checking-profile = check:{ $count }…
develop-status-templates-imported = import:{ $count }:{ $path }{ $renamed-kind ->
    [zero] { "" }
   *[nonzero] { ". " }R={ $names }
}{ $mask-check-kind ->
    [zero] { "" }
   *[nonzero] { ". " }M
}
develop-mask-doubt-hint = { $doubt ->
    [painted] D-painted
    [found-subject] D-found
   *[missing-subject] D-missing
}.{ "\u000A" }D-click
develop-status-lens-profiles-imported = L{ $added }|{ $renamed-shape }|{ $old-1 }>{ $new-1 }|{ $old-2 }>{ $new-2 }|{ $old-3 }>{ $new-3 }|M{ $more }
develop-status-look-imported = { $kind ->
    [look] KL:{ $name }
    [profile-camera] PC:{ $name }@{ $camera }
   *[profile] P:{ $name }
}
develop-look-section-title = { $look-kind ->
    [none] T-none
   *[some] T:{ $name }
}
develop-look-group = { $group ->
    [color] G-color
    [film] G-film
    [cinema] G-cinema
    [black-white] G-bw
   *[imported] G-imported
}
develop-lens-search-count = { $found-kind ->
    [none] F0
    [some] F={ $count }
   *[capped] F={ $shown }/{ $count }
}
develop-lens-choice-name = { $source ->
    [imported] I:{ $name }
   *[lensfun] L:{ $name }
}
develop-lens-not-found = { $stored-kind ->
    [known] NF:{ $lens }
   *[unknown] NF-none
}

# History descriptor tokens (H-). Independently validated as formatting tokens;
# see the provenance note on this fixture.
develop-history-unedited = H-unedited
develop-history-author = H:{ $step }@{ $author }
develop-history-two-parts = H2:{ $second }+{ $first }
develop-history-count = { $count ->
    [one] H1={ $count }
   *[other] H={ $count }
}
develop-adjustment-name = { $kind ->
    [light] HA-light
    [color] HA-color
   *[grain] HA-grain
}
develop-light-slider-name = { $slider ->
    [exposure] HS-exposure
   *[blacks] HS-blacks
}
develop-status-variant-shown = { $kind ->
    [original] HV-original
   *[copy] HV-copy:{ $number }
}

# Color-chart tokens (C-). Independently validated as formatting tokens.
develop-chart-problem = { $kind ->
    [not-found] ⚠ C-not-found
    [too-bright] ⚠ C-too-bright
    [too-dark] ⚠ C-too-dark
    [unusable] ⚠ C-unusable
   *[other] ⚠ C-other:{ $technical-details }
}
develop-error-chart-profile = { $kind ->
    [not-found] C-profile-not-found
    [too-bright] C-profile-too-bright
    [too-dark] C-profile-too-dark
    [unusable] C-profile-unusable
   *[other] C-profile-other:{ $technical-details }
}
develop-error-chart-profile-fallback = C-profile-fallback:{ $technical-details }

# Capture-time token (CT-). Independently validated as a formatting token.
library-capture-time-description = { $suffix-kind ->
    [none] CT0:{ $time }
    [offset-zone-provenance] CT3:{ $time }|{ $offset }|{ $zone }|{ $provenance-kind ->
        [none] N
        [exif] E
        [xmp] X
        [estimated] ES
        [edited] ED
       *[legacy] L
    }
   *[other] CT?{ $suffix-kind }:{ $provenance-kind }
}
"#;

    /// A localizer whose active catalog is the synthetic formatting fixture
    /// above, with the complete English source catalog as the fallback.
    pub(crate) fn synthetic_localizer() -> Localizer {
        let entry = |tag: &str,
                     autonym: &str,
                     origin: Origin,
                     review: Review,
                     source: std::borrow::Cow<'static, [u8]>| {
            CatalogEntry {
                metadata: CatalogMetadata {
                    tag: tag.to_string(),
                    autonym: autonym.to_string(),
                    script: "Latn".to_string(),
                    variant: None,
                    direction: Direction::Ltr,
                    origin,
                    review,
                    technical: Technical::Validated,
                },
                aliases: &[],
                source,
            }
        };
        let registry = CatalogRegistry::new(vec![
            entry(
                "en",
                "English",
                Origin::EnglishSource,
                Review::Reviewed,
                std::borrow::Cow::Borrowed(include_bytes!("../locales/en.ftl")),
            ),
            entry(
                "de",
                "Synthetic",
                Origin::AiAssisted,
                Review::Unreviewed,
                SYNTHETIC.as_bytes().into(),
            ),
        ])
        .unwrap();
        Localizer::load(&registry, app_message_registry(), &["de"])
    }
}

#[cfg(test)]
mod tests {
    use super::tests_support::synthetic_localizer;
    use super::*;

    fn result(operation: &PendingOperation, changed: usize, unfit: usize, failed: usize) -> String {
        let localization = Localizer::bootstrap();
        let (id, args) = change_result_message(operation, changed, unfit, failed);
        localization.format(id, &args.as_args())
    }

    #[test]
    fn exact_english_for_every_operation_result() {
        let paste = PendingOperation::Paste { settings: 2 };
        assert_eq!(result(&paste, 3, 0, 0), "Pasted 2 settings into 3 photos");
        assert_eq!(result(&paste, 1, 0, 0), "Pasted 2 settings into 1 photo");
        let one = PendingOperation::Paste { settings: 1 };
        assert_eq!(result(&one, 1, 0, 0), "Pasted 1 setting into 1 photo");
        assert_eq!(
            result(&paste, 3, 1, 0),
            "Pasted 2 settings into 3 photos. 1 photo cannot use the camera profile"
        );
        assert_eq!(
            result(&paste, 3, 2, 0),
            "Pasted 2 settings into 3 photos. 2 photos cannot use the camera profile"
        );
        assert_eq!(
            result(&paste, 3, 0, 1),
            "Pasted 2 settings into 3 photos. 1 photo failed"
        );
        assert_eq!(
            result(&paste, 3, 0, 2),
            "Pasted 2 settings into 3 photos. 2 photos failed"
        );
        assert_eq!(
            result(&paste, 3, 2, 1),
            "Pasted 2 settings into 3 photos. 2 photos cannot use the camera profile. 1 photo failed"
        );

        let profile = PendingOperation::Profile {
            name: "Standard".to_string(),
        };
        assert_eq!(
            result(&profile, 1, 0, 0),
            "Used the camera profile “Standard” for 1 photo"
        );
        assert_eq!(
            result(&profile, 2, 1, 2),
            "Used the camera profile “Standard” for 2 photos. 1 photo cannot use the camera profile. 2 photos failed"
        );

        let preset = PendingOperation::Preset {
            name: "Portrait".to_string(),
        };
        assert_eq!(result(&preset, 2, 0, 0), "Used “Portrait” for 2 photos");
        assert_eq!(result(&preset, 1, 0, 0), "Used “Portrait” for 1 photo");

        assert_eq!(result(&PendingOperation::Reset, 1, 0, 0), "Reset 1 photo");
        assert_eq!(result(&PendingOperation::Reset, 3, 0, 0), "Reset 3 photos");
        assert_eq!(
            result(&PendingOperation::Reset, 2, 0, 1),
            "Reset 2 photos. 1 photo failed"
        );
    }

    #[test]
    fn exact_english_for_every_nothing_changed_shape() {
        let paste = PendingOperation::Paste { settings: 2 };
        assert_eq!(
            result(&paste, 0, 0, 0),
            "Nothing changed. The photos already look like that"
        );
        assert_eq!(
            result(&paste, 0, 0, 1),
            "Nothing changed. The photos already look like that. 1 photo failed"
        );
        assert_eq!(
            result(&paste, 0, 0, 2),
            "Nothing changed. The photos already look like that. 2 photos failed"
        );
        assert_eq!(
            result(&paste, 0, 1, 0),
            "Nothing changed. 1 photo cannot use the camera profile"
        );
        assert_eq!(
            result(&paste, 0, 2, 0),
            "Nothing changed. 2 photos cannot use the camera profile"
        );
        assert_eq!(
            result(&paste, 0, 2, 1),
            "Nothing changed. 2 photos cannot use the camera profile. 1 photo failed"
        );
        // The operation does not appear in this shape.
        assert_eq!(
            result(&PendingOperation::Reset, 0, 0, 0),
            "Nothing changed. The photos already look like that"
        );
    }

    #[test]
    fn the_pending_descriptor_rerenders_reordered_after_a_language_change() {
        let pending = PendingEdits {
            ids: vec![ImageId::new()],
            change: EditChange::Reset,
            operation: PendingOperation::Paste { settings: 2 },
        };
        let ids_before = pending.ids.clone();
        let change_before = pending.change.clone();
        let (id, args) = change_result_message(&pending.operation, 3, 0, 0);

        let english = Localizer::bootstrap();
        assert_eq!(
            english.format(id, &args.as_args()),
            "Pasted 2 settings into 3 photos"
        );
        // The same descriptor and owned arguments render reordered in Synthetic.
        let synthetic = synthetic_localizer();
        assert_eq!(synthetic.active_tag(), "de");
        assert_eq!(synthetic.format(id, &args.as_args()), "C=3; S=2");
        // Neither the pending ids, the change, nor the descriptor changed.
        assert_eq!(pending.ids, ids_before);
        assert_eq!(pending.change, change_before);
        assert_eq!(pending.operation, PendingOperation::Paste { settings: 2 });
        let (id_again, args_again) = change_result_message(&pending.operation, 3, 0, 0);
        assert_eq!(id, id_again);
        assert_eq!(
            english.format(id_again, &args_again.as_args()),
            "Pasted 2 settings into 3 photos"
        );
    }

    #[test]
    fn raw_names_stay_verbatim_in_every_catalog() {
        let synthetic = synthetic_localizer();
        let profile = PendingOperation::Profile {
            name: "My Camera Profile".to_string(),
        };
        let (id, args) = change_result_message(&profile, 1, 0, 0);
        // The profile message falls back to English and keeps the raw name.
        assert_eq!(
            synthetic.format(id, &args.as_args()),
            "Used the camera profile “My Camera Profile” for 1 photo"
        );
        let preset = PendingOperation::Preset {
            name: "Meine Vorlage".to_string(),
        };
        let (id, args) = change_result_message(&preset, 2, 0, 0);
        assert_eq!(
            synthetic.format(id, &args.as_args()),
            "Used “Meine Vorlage” for 2 photos"
        );
    }

    #[test]
    fn the_checking_progress_status_takes_a_direct_count() {
        let localization = Localizer::bootstrap();
        let one = MessageArgs::new().with("count", 1_usize);
        assert_eq!(
            localization.format(MessageId::DevelopStatusCheckingProfile, &one),
            "Checking the camera profile for 1 photo…"
        );
        let many = MessageArgs::new().with("count", 3_usize);
        assert_eq!(
            localization.format(MessageId::DevelopStatusCheckingProfile, &many),
            "Checking the camera profile for 3 photos…"
        );
        let synthetic = synthetic_localizer();
        assert_eq!(
            synthetic.format(MessageId::DevelopStatusCheckingProfile, &many),
            "check:3…"
        );
    }

    #[test]
    fn exact_english_for_the_continued_literal_texts() {
        // These came from Rust line-continuation literals; the whitespace must
        // be byte-identical to the previous text.
        let localization = Localizer::bootstrap();
        assert_eq!(
            localization.text(MessageId::DevelopCopyEditsHint),
            "Copy the adjustments, the look, and the camera profile of this photo. Not its layers, crop, lens correction, and repairs"
        );
        assert_eq!(
            localization.text(MessageId::DevelopResetText),
            "Adjustments, layers, crop, and repairs are removed. The history of each photo in Develop keeps the earlier edits."
        );
        assert_eq!(
            localization.text(MessageId::DevelopResetAccept),
            "Reset edits"
        );
        let args = MessageArgs::new().with("count", 2_usize);
        assert_eq!(
            localization.format(MessageId::DevelopResetQuestion, &args),
            "Reset the edits of 2 photos?"
        );
        let one = MessageArgs::new().with("count", 1_usize);
        assert_eq!(
            localization.format(MessageId::DevelopResetQuestion, &one),
            "Reset the edits of 1 photo?"
        );
        assert_eq!(
            localization.text(MessageId::DevelopStatusNothingToPaste),
            "Nothing to paste. Copy the edits of a photo first"
        );
        assert_eq!(
            localization.text(MessageId::DevelopPasteEditsDisabledHint),
            "Copy the edits of another photo first"
        );
        assert_eq!(
            localization.text(MessageId::DevelopPasteEditsDisabledHintSelection),
            "Copy the edits of a photo first"
        );
    }

    #[test]
    fn the_saved_preset_status_keeps_its_source_for_a_language_change() {
        let english = Localizer::bootstrap();
        let synthetic = synthetic_localizer();
        let args = MessageArgs::new().with("name", "Portrait");
        let mut status = crate::localization::StatusMessage::localized(
            &english,
            MessageId::DevelopStatusPresetSaved,
            &args,
            false,
        );
        assert_eq!(status.text(), "Saved the preset “Portrait”");
        status.reload(&synthetic);
        assert_eq!(status.text(), "saved:Portrait");
        // The raw name stays verbatim in both.
        assert!(status.text().contains("Portrait"));
    }
}
