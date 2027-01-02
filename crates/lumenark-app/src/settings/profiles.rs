//! Switching between named sets of settings.

use std::path::PathBuf;

use eframe::egui;
use lumenark_services::{
    MissingPathProblem, PROFILE_EXTENSION, PresetStore, SettingsProfile, free_profile_name,
    set_default_profile,
};
use tracing::warn;

use crate::app::LumenarkApp;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage};
use crate::settings::Settings;
use crate::settings::window::SettingsPage;
use crate::toggle::ToggleUi;

const LANGUAGE_KEY: &str = "language";
/// Not a part of profiles.
const WITHOUT: [&str; 10] = [
    "active_profile",
    "second_screen",
    "tablet_keys",
    "collaboration",
    "shows_map",
    "content_credentials",
    "library_order",
    "downloaded_models",
    "graphics_card",
    LANGUAGE_KEY,
];
/// Changes all the time while working, which is no reason to update a profile.
const IGNORED: [&str; 3] = ["dock", "develop_tab", "show_filmstrip"];

/// Remove keys that must never come from a profile file: machine-specific
/// settings, privacy choices, and the local language. New profiles already
/// exclude them through `WITHOUT`; this wrapper protects every app apply path
/// against legacy, hand-edited, or crafted profile data.
fn filtered_profile(profile: &SettingsProfile) -> SettingsProfile {
    let mut filtered = profile.clone();
    filtered
        .settings
        .retain(|key, _| !WITHOUT.contains(&key.as_str()));
    filtered
}

fn apply_profile(
    profile: &SettingsProfile,
    current: &Settings,
) -> Result<(Settings, Vec<String>), lumenark_services::ServiceError> {
    filtered_profile(profile).apply(current)
}

fn profile_is_used(profile: &SettingsProfile, settings: &Settings, ignored: &[&str]) -> bool {
    filtered_profile(profile).is_used_in(settings, ignored)
}

/// Remove excluded keys from stored profiles when the store is next written.
/// Until then they remain inert through `filtered_profile` on every apply path.
fn scrub_stored_excluded_keys(store: &mut PresetStore<SettingsProfile>) {
    for profile in store.presets().to_vec() {
        let filtered = filtered_profile(&profile);
        if filtered.settings != profile.settings {
            store.upsert(filtered);
        }
    }
}

/// Undo restores the other settings, but never an older local language choice,
/// order of the library, list of downloaded models, or graphics card.
fn with_current_choices(current: &Settings, mut snapshot: Settings) -> Settings {
    snapshot.language = current.language.clone();
    snapshot.library_order = current.library_order;
    snapshot.downloaded_models = current.downloaded_models.clone();
    snapshot.graphics_card = current.graphics_card.clone();
    snapshot
}

pub(crate) struct SettingsProfiles {
    store: PresetStore<SettingsProfile>,
    /// Asks for a name.
    naming: Option<Naming>,
    /// The settings before the last switch, to get them back.
    previous: Option<Box<Settings>>,
    /// What does not work on this computer. Localized problems retain their
    /// message and arguments; service-provided raw problems remain explicit legacy text.
    problems: Vec<StatusMessage>,
}

struct Naming {
    name: String,
    /// The profile to rename. `None` saves the current settings.
    renamed: Option<String>,
    has_focus: bool,
}

enum ProfileAction {
    Switch(String),
    Undo,
    AskToSave,
    Save(String),
    AskToRename(String),
    Rename(String, String),
    Delete(String),
    StartWith(Option<String>),
    Export(String),
    Import,
}

impl SettingsProfiles {
    pub fn load(path: PathBuf) -> Self {
        Self {
            store: PresetStore::load(path),
            naming: None,
            previous: None,
            problems: Vec::new(),
        }
    }

    /// Re-render cached problems after the active UI catalog changes.
    pub(crate) fn reload_problems(&mut self, localization: &Localizer) {
        for problem in &mut self.problems {
            problem.reload(localization);
        }
    }

    /// The settings to start with.
    pub fn at_start(&self, settings: Settings) -> Settings {
        let Some(profile) = self.store.presets().iter().find(|p| p.is_default) else {
            return settings;
        };
        match apply_profile(profile, &settings) {
            Ok((applied, rejected)) => {
                if !rejected.is_empty() {
                    warn!(?rejected, "Settings of the profile cannot be used");
                }
                Settings {
                    active_profile: Some(profile.name.clone()),
                    ..applied
                }
            }
            Err(e) => {
                warn!(error = %e, "Failed to start with the profile");
                settings
            }
        }
    }
}

impl LumenarkApp {
    /// Render the profiles in the app menu.
    pub(crate) fn ui_profile_menu(&mut self, ui: &mut egui::Ui) {
        let mut action = None;
        let title = self.localization.text(MessageId::SettingsProfilesTitle);
        let save_as = self.localization.text(MessageId::ProfileSaveAsMenu);
        ui.menu_button(title, |ui| {
            let active = self.settings.active_profile.as_deref();
            for profile in self.settings_profiles.store.presets() {
                let is_active = active == Some(&profile.name);
                if ui.selectable_label(is_active, &profile.name).clicked() {
                    action = Some(ProfileAction::Switch(profile.name.clone()));
                }
            }
            if !self.settings_profiles.store.presets().is_empty() {
                ui.separator();
            }
            if ui.button(save_as).clicked() {
                self.settings_window.open(Some(SettingsPage::General));
                action = Some(ProfileAction::AskToSave);
            }
        });
        self.run_profile_action(ui.ctx(), action);
    }

    /// Render the section in the settings.
    pub(crate) fn ui_settings_profiles(&mut self, ui: &mut egui::Ui) {
        let active = self.settings.active_profile.clone();
        let profile = active.and_then(|name| self.settings_profiles.store.find(&name));
        let is_changed = profile.is_some_and(|p| !profile_is_used(p, &self.settings, &IGNORED));
        let selected_text = match profile {
            Some(profile) if is_changed => {
                let args = MessageArgs::new().with("name", profile.name.as_str());
                self.localization
                    .format(MessageId::ProfileSelectedChanged, &args)
            }
            Some(profile) => profile.name.clone(),
            None => self.localization.text(MessageId::ProfileNone),
        };
        let mut action = None;
        ui.horizontal_wrapped(|ui| {
            egui::ComboBox::from_id_salt("settings profile")
                .selected_text(selected_text)
                .show_ui(ui, |ui| {
                    let all = self.settings_profiles.store.presets();
                    if all.is_empty() {
                        ui.weak(self.localization.text(MessageId::ProfileNoProfiles));
                    }
                    for other in all {
                        let is_active = profile.is_some_and(|profile| profile.name == other.name);
                        if ui.selectable_label(is_active, &other.name).clicked() {
                            action = Some(ProfileAction::Switch(other.name.clone()));
                        }
                    }
                });
            if ui
                .button(self.localization.text(MessageId::ProfileSaveAs))
                .on_hover_text(self.localization.text(MessageId::ProfileSaveAsHint))
                .clicked()
            {
                action = Some(ProfileAction::AskToSave);
            }
            if let Some(profile) = profile {
                action = ui_profile_buttons(ui, &self.localization, profile, is_changed)
                    .or(action.take());
            }
            if ui
                .button(self.localization.text(MessageId::ProfileImport))
                .on_hover_text(self.localization.text(MessageId::ProfileImportHint))
                .clicked()
            {
                action = Some(ProfileAction::Import);
            }
            if self.settings_profiles.previous.is_some()
                && ui
                    .button(self.localization.text(MessageId::ProfileUndoSwitch))
                    .on_hover_text(self.localization.text(MessageId::ProfileUndoSwitchHint))
                    .clicked()
            {
                action = Some(ProfileAction::Undo);
            }
        });
        if let Some(profile) = profile {
            let mut is_default = profile.is_default;
            let text = self.localization.text(MessageId::ProfileAlwaysStart);
            let hint = self.localization.text(MessageId::ProfileAlwaysStartHint);
            if ui
                .toggle(&mut is_default, text)
                .on_hover_text(hint)
                .changed()
            {
                let name = is_default.then(|| profile.name.clone());
                action = Some(ProfileAction::StartWith(name));
            }
        }
        action = self.ui_profile_name(ui).or(action);
        for problem in &self.settings_profiles.problems {
            // Raw service-provided problems stay legacy inside StatusMessage.
            ui.colored_label(ui.visuals().warn_fg_color, problem.text());
        }
        self.run_profile_action(ui.ctx(), action);
    }

    /// Render the field for a name, if one is needed.
    fn ui_profile_name(&mut self, ui: &mut egui::Ui) -> Option<ProfileAction> {
        let localization = &self.localization;
        let SettingsProfiles { store, naming, .. } = &mut self.settings_profiles;
        let dialog = naming.as_mut()?;
        let mut action = None;
        let mut is_done = false;
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut dialog.name)
                .hint_text(localization.text(MessageId::ProfileNameHint));
            let field = ui.add(field.desired_width(160.0));
            if !std::mem::replace(&mut dialog.has_focus, true) {
                field.request_focus();
            }
            let name = dialog.name.trim();
            let exists = store.find(name).is_some();
            let is_enter = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let (label, is_allowed) = match &dialog.renamed {
                Some(old) => (
                    localization.text(MessageId::ProfileRename),
                    !exists || old == name,
                ),
                None if exists => (localization.text(MessageId::ProfileReplace), true),
                None => (localization.text(MessageId::ProfileSave), true),
            };
            let is_allowed = is_allowed && !name.is_empty();
            let button = ui.add_enabled(is_allowed, egui::Button::new(label));
            if button.clicked() || (is_enter && is_allowed) {
                action = Some(match dialog.renamed.take() {
                    Some(old) => ProfileAction::Rename(old, name.to_string()),
                    None => ProfileAction::Save(name.to_string()),
                });
            }
            is_done = ui
                .button(localization.text(MessageId::DialogCancel))
                .clicked();
        });
        if action.is_some() || is_done {
            *naming = None;
        }
        action
    }

    fn run_profile_action(&mut self, ctx: &egui::Context, action: Option<ProfileAction>) {
        let Some(action) = action else { return };
        self.settings_profiles.problems.clear();
        self.settings_profiles.naming = None;
        let ask = |name: &str, renamed| Naming {
            name: name.to_string(),
            renamed,
            has_focus: false,
        };
        let profiles = &mut self.settings_profiles;
        match action {
            ProfileAction::Switch(name) => {
                if let Some(profile) = profiles.store.find(&name).cloned() {
                    self.switch_profile(ctx, &profile);
                }
            }
            ProfileAction::Undo => {
                if let Some(previous) = profiles.previous.take() {
                    let previous = with_current_choices(&self.settings, *previous);
                    let (_, problem) = self.use_settings(ctx, previous);
                    if let Some(problem) = problem {
                        self.show_status_message(problem.clone());
                        self.settings_profiles.problems.push(problem);
                    } else {
                        self.show_message(
                            MessageId::StatusProfilePreviousRestored,
                            &MessageArgs::new(),
                        );
                    }
                }
            }
            ProfileAction::AskToSave => profiles.naming = Some(ask("", None)),
            ProfileAction::AskToRename(name) => {
                profiles.naming = Some(ask(&name, Some(name.clone())));
            }
            ProfileAction::Save(name) => self.save_profile(name),
            ProfileAction::Rename(old, new) => {
                if profiles.store.rename(&old, &new) {
                    if self.settings.active_profile.as_ref() == Some(&old) {
                        self.settings.active_profile = Some(new.clone());
                    }
                    let args = MessageArgs::new().with("name", new.as_str());
                    self.save_profiles(MessageId::StatusProfileRenamed, args, true);
                }
            }
            ProfileAction::Delete(name) => {
                profiles.store.remove(&name);
                // The settings stay as they are.
                self.settings.active_profile = None;
                let args = MessageArgs::new().with("name", name.as_str());
                self.save_profiles(MessageId::StatusProfileDeleted, args, true);
            }
            ProfileAction::StartWith(name) => {
                set_default_profile(&mut profiles.store, name.as_deref());
                if let Some(name) = name {
                    let args = MessageArgs::new().with("name", name.as_str());
                    self.save_profiles(MessageId::StatusProfileStartWith, args, true);
                } else {
                    self.save_profiles(MessageId::StatusProfileStartLast, MessageArgs::new(), true);
                }
            }
            ProfileAction::Export(name) => self.export_profile(&name),
            ProfileAction::Import => self.import_profile(ctx),
        }
    }

    /// Apply a profile and show its result. Returns whether application
    /// succeeded without an apply error, so a composite Import action does not
    /// overwrite that error with a later success status.
    fn switch_profile(&mut self, ctx: &egui::Context, profile: &SettingsProfile) -> bool {
        let (settings, rejected) = match apply_profile(profile, &self.settings) {
            Ok(applied) => applied,
            Err(e) => {
                self.show_message_error(MessageId::ErrorProfileUse, &e);
                return false;
            }
        };
        let settings = Settings {
            active_profile: Some(profile.name.clone()),
            ..settings
        };
        let (previous, problem) = self.use_settings(ctx, settings);
        self.settings_profiles.previous = Some(Box::new(previous));
        let has_problem = problem.is_some();
        if let Some(problem) = problem {
            self.settings_profiles.problems.push(problem.clone());
            self.show_status_message(problem);
        }
        if !rejected.is_empty() {
            // Setting keys are stable technical identifiers, not translated text.
            let names = rejected.join(", ");
            let args = MessageArgs::new().with("names", names.as_str());
            let problem = StatusMessage::localized(
                &self.localization,
                MessageId::ProfileRejectedSettings,
                &args,
                true,
            );
            self.settings_profiles.problems.push(problem);
        }
        if !has_problem {
            let args = MessageArgs::new().with("name", profile.name.as_str());
            self.show_message(MessageId::StatusProfileApplied, &args);
        }
        !has_problem
    }

    /// Save the current settings, and replace a profile with the same name.
    fn save_profile(&mut self, name: String) {
        let mut profile = match SettingsProfile::new(name, &self.settings, &WITHOUT) {
            Ok(profile) => profile,
            Err(e) => return self.show_message_error(MessageId::ErrorProfileSave, &e),
        };
        let store = &mut self.settings_profiles.store;
        profile.is_default = store.find(&profile.name).is_some_and(|old| old.is_default);
        self.settings.active_profile = Some(profile.name.clone());
        let name = profile.name.clone();
        store.upsert(profile);
        let args = MessageArgs::new().with("name", name.as_str());
        self.save_profiles(MessageId::StatusProfileSaved, args, true);
    }

    fn save_profiles(&mut self, id: MessageId, args: MessageArgs<'_>, show_success: bool) {
        scrub_stored_excluded_keys(&mut self.settings_profiles.store);
        self.save_settings();
        match self.settings_profiles.store.save() {
            Ok(()) => {
                if show_success {
                    self.show_message(id, &args);
                }
            }
            Err(e) => self.show_message_error(MessageId::ErrorProfilesSave, &e),
        }
    }

    fn export_profile(&mut self, name: &str) {
        let Some(profile) = self.settings_profiles.store.find(name) else {
            return;
        };
        let Some(path) = choose_new_file(&self.localization, name) else {
            return;
        };
        match profile.export(&path) {
            Ok(()) => {
                let path = path.display().to_string();
                let args = MessageArgs::new().with("path", path.as_str());
                self.show_message(MessageId::StatusProfileExported, &args);
            }
            Err(e) => self.show_message_error(MessageId::ErrorProfileExport, &e),
        }
    }

    /// Add a profile from a file, and use it.
    fn import_profile(&mut self, ctx: &egui::Context) {
        let Some(path) = choose_file(&self.localization) else {
            return;
        };
        let (profile, missing) = match SettingsProfile::import(&path, &self.settings) {
            Ok(imported) => imported,
            Err(e) => return self.show_message_error(MessageId::ErrorProfileImport, &e),
        };
        // A crafted file must not re-enable settings the user turned off.
        let mut profile = filtered_profile(&profile);
        let store = &mut self.settings_profiles.store;
        profile.name = free_profile_name(store, &profile.name);
        store.upsert(profile.clone());
        let applied = self.switch_profile(ctx, &profile);
        if !missing.is_empty() {
            let localization = self.localization.clone();
            let header = StatusMessage::localized(
                &localization,
                MessageId::ProfileImportMissingHeader,
                &MessageArgs::new(),
                true,
            );
            let mut problems = vec![header];
            problems.extend(
                missing
                    .into_iter()
                    .map(|problem| missing_path_problem_status(&localization, &problem)),
            );
            self.settings_profiles.problems.extend(problems);
        }
        let args = MessageArgs::new().with("name", profile.name.as_str());
        self.save_profiles(MessageId::StatusProfileImported, args, applied);
    }
}

/// Render what can be done with the active profile.
fn ui_profile_buttons(
    ui: &mut egui::Ui,
    localization: &Localizer,
    profile: &SettingsProfile,
    is_changed: bool,
) -> Option<ProfileAction> {
    let name = &profile.name;
    let mut action = None;
    let update_hint = {
        let args = MessageArgs::new().with("name", name.as_str());
        localization.format(MessageId::ProfileUpdateHint, &args)
    };
    if ui
        .add_enabled(
            is_changed,
            egui::Button::new(localization.text(MessageId::ProfileUpdate)),
        )
        .on_hover_text(update_hint)
        .on_disabled_hover_text(localization.text(MessageId::ProfileUpdateDisabledHint))
        .clicked()
    {
        action = Some(ProfileAction::Save(name.clone()));
    }
    ui.menu_button(localization.text(MessageId::ProfileMore), |ui| {
        if ui
            .button(localization.text(MessageId::ProfileRenameMenu))
            .clicked()
        {
            action = Some(ProfileAction::AskToRename(name.clone()));
        }
        let hint = localization.text(MessageId::ProfileExportHint);
        if ui
            .button(localization.text(MessageId::ProfileExportMenu))
            .on_hover_text(hint)
            .clicked()
        {
            action = Some(ProfileAction::Export(name.clone()));
        }
        if ui
            .button(localization.text(MessageId::ProfileDelete))
            .on_hover_text(localization.text(MessageId::ProfileDeleteHint))
            .clicked()
        {
            action = Some(ProfileAction::Delete(name.clone()));
        }
    });
    action
}

/// Map a services [`MissingPathProblem`] descriptor to a localized status.
/// The stable kind key selects the Fluent branch; the raw user path stays a
/// raw named argument and is never matched as English display text.
fn missing_path_problem_status(
    localization: &Localizer,
    problem: &MissingPathProblem,
) -> StatusMessage {
    let args = MessageArgs::new()
        .with("kind", problem.kind.key())
        .with("path", problem.path.as_str());
    StatusMessage::localized(
        localization,
        MessageId::ProfileImportMissingPath,
        &args,
        true,
    )
}

fn choose_file(localization: &Localizer) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::ProfileFileFilter),
            &[PROFILE_EXTENSION],
        )
        .pick_file()
}

fn choose_new_file(localization: &Localizer, name: &str) -> Option<PathBuf> {
    // Names can have characters that are not allowed in files.
    let is_safe = |c: char| c.is_alphanumeric() || " -_".contains(c);
    let name: String = name
        .chars()
        .map(|c| if is_safe(c) { c } else { '_' })
        .collect();
    rfd::FileDialog::new()
        .add_filter(
            localization.text(MessageId::ProfileFileFilter),
            &[PROFILE_EXTENSION],
        )
        .set_file_name(format!("{name}.{PROFILE_EXTENSION}"))
        .save_file()
}

#[cfg(test)]
mod tests {
    use lumenark_services::MissingPathKind;
    use lumenark_services::theme::{Palette, Theme};
    use serde_json::json;

    use crate::localization::Localizer;
    use crate::settings::LanguagePreference;

    use super::*;

    #[test]
    fn missing_path_problem_format_is_byte_identical_to_previous_english() {
        let localization = Localizer::bootstrap();
        let path = "/does/not/exist";
        let cases: Vec<(MissingPathKind, String)> = vec![
            (
                MissingPathKind::ScreenProfile,
                format!("Color profile of the screen: {path}"),
            ),
            (
                MissingPathKind::SoftProofProfile,
                format!("Profile for soft proofing: {path}"),
            ),
            (
                MissingPathKind::ExportColorProfile,
                format!("Color profile for exports: {path}"),
            ),
            (
                MissingPathKind::ExportFolder,
                format!("Folder for exports: {path}"),
            ),
            (
                MissingPathKind::ImportFolder,
                format!("Folder for imports: {path}"),
            ),
            (
                MissingPathKind::WatchedFolder,
                format!("Watched folder: {path}"),
            ),
            (
                MissingPathKind::WatchedDestination,
                format!("Folder for photos of the watched folder: {path}"),
            ),
            (
                MissingPathKind::TetherFolder,
                format!("Folder for tethering: {path}"),
            ),
        ];
        for (kind, expected) in cases {
            let problem = MissingPathProblem {
                kind,
                path: path.into(),
            };
            let status = missing_path_problem_status(&localization, &problem);
            assert_eq!(status.text(), expected, "key: {}", problem.key());
            // Byte-identical to the services Display output.
            assert_eq!(status.text(), problem.to_string(), "key: {}", problem.key());
        }
    }

    #[test]
    fn test_start_with_the_default_profile() {
        let dir = tempfile::tempdir().unwrap();
        let mut profiles = SettingsProfiles::load(dir.path().join("profiles.json"));
        let saved = Settings {
            theme: Theme::built_in(Palette::Light),
            export_quality: 61,
            active_profile: Some("Other".into()),
            language: LanguagePreference::Explicit("fr".into()),
            ..Settings::default()
        };
        let mut profile = SettingsProfile::new("Light".into(), &saved, &WITHOUT).unwrap();
        assert!(!profile.settings.contains_key(LANGUAGE_KEY));
        // Simulate a legacy store entry; startup must ignore it after reload.
        profile
            .settings
            .insert(LANGUAGE_KEY.into(), json!({"explicit": "fr"}));
        assert!(profile_is_used(&profile, &saved, &IGNORED));
        profiles.store.upsert(profile);
        let started = profiles.at_start(Settings::default());
        assert_eq!(started.export_quality, Settings::default().export_quality);

        set_default_profile(&mut profiles.store, Some("Light"));
        profiles.store.save().unwrap();
        let profiles = SettingsProfiles::load(dir.path().join("profiles.json"));
        let stored = Settings {
            language: LanguagePreference::Explicit("de".into()),
            ..Settings::default()
        };
        let started = profiles.at_start(stored);
        assert_eq!(started.export_quality, 61);
        assert!(started.theme == Theme::built_in(Palette::Light));
        assert_eq!(started.active_profile.as_deref(), Some("Light"));
        // The default profile changes profile settings, not the stored language.
        assert_eq!(started.language, LanguagePreference::Explicit("de".into()));
        // Also after reading it from the file.
        assert!(profile_is_used(
            &profiles.store.presets()[0],
            &started,
            &IGNORED
        ));
    }

    /// The collaboration name is personal: profiles neither contain nor switch it.
    #[test]
    fn test_collaboration_is_not_a_profile_setting() {
        let mut settings = Settings::default();
        settings.collaboration.user_name = "Alice".into();
        settings.collaboration.hub.server = "hub.example.com".into();
        // Trusted certificates are personal too (ADR-070), like the server and the key.
        settings.collaboration.hub.trusted_certificates.push(
            lumenark_services::TrustedCertificate {
                server: "https://hub.example.com".into(),
                fingerprint: "aa".into(),
            },
        );
        let profile = SettingsProfile::new("A".into(), &settings, &WITHOUT).unwrap();
        assert!(!profile.settings.contains_key("collaboration"));

        let mut other = Settings::default();
        other.collaboration.user_name = "Bob".into();
        // A different name does not mark the profile as changed.
        assert!(profile_is_used(&profile, &other, &IGNORED));
        // Applying the profile keeps the current name.
        let (applied, rejected) = apply_profile(&profile, &other).unwrap();
        assert!(rejected.is_empty());
        assert_eq!(applied.collaboration.user_name, "Bob");
        assert_eq!(applied.collaboration.hub.server, "");
        assert!(applied.collaboration.hub.trusted_certificates.is_empty());
    }

    /// Language is local even when old or hand-edited profile data contains it.
    #[test]
    fn test_language_is_local_to_user_and_computer() {
        let saved = Settings {
            language: LanguagePreference::Explicit("de".into()),
            ..Settings::default()
        };
        let profile = SettingsProfile::new("A".into(), &saved, &WITHOUT).unwrap();
        assert!(!profile.settings.contains_key(LANGUAGE_KEY));
        let mut legacy = profile.clone();
        legacy
            .settings
            .insert(LANGUAGE_KEY.into(), json!({"explicit": "fr"}));
        let current = Settings {
            language: LanguagePreference::Explicit("it".into()),
            ..Settings::default()
        };

        // Changed-profile checks and apply both ignore the stored value.
        assert!(profile_is_used(&legacy, &current, &IGNORED));
        let (applied, rejected) = apply_profile(&legacy, &current).unwrap();
        assert!(rejected.is_empty());
        assert_eq!(applied.language, LanguagePreference::Explicit("it".into()));

        // Even a malformed legacy value is filtered before deserialization.
        legacy.settings.insert(LANGUAGE_KEY.into(), json!(42));
        let (applied, rejected) = apply_profile(&legacy, &current).unwrap();
        assert!(rejected.is_empty());
        assert_eq!(applied.language, LanguagePreference::Explicit("it".into()));

        // Undo restores other fields but not an older language choice.
        let snapshot = Settings {
            export_quality: 61,
            language: LanguagePreference::Explicit("de".into()),
            ..Settings::default()
        };
        let restored = with_current_choices(&current, snapshot);
        assert_eq!(restored.export_quality, 61);
        assert_eq!(restored.language, LanguagePreference::Explicit("it".into()));

        // The next profile-store write physically removes legacy keys.
        let dir = tempfile::tempdir().unwrap();
        let mut store = PresetStore::load(dir.path().join("profiles.json"));
        store.upsert(legacy);
        scrub_stored_excluded_keys(&mut store);
        assert!(
            store
                .presets()
                .iter()
                .all(|profile| !profile.settings.contains_key(LANGUAGE_KEY))
        );
    }

    /// The graphics card is local even when old or hand-edited profile data contains it.
    #[test]
    fn test_graphics_card_is_local_to_this_computer() {
        let card = |name: &str| {
            Some(crate::settings::GraphicsCardSettings {
                name: name.into(),
                backend: "vulkan".into(),
                vendor: 0x10de,
                device: 0x2504,
                pci_bus_id: "0000:01:00.0".into(),
            })
        };
        let saved = Settings {
            graphics_card: card("Saved GPU"),
            ..Settings::default()
        };
        let profile = SettingsProfile::new("A".into(), &saved, &WITHOUT).unwrap();
        assert!(!profile.settings.contains_key("graphics_card"));
        let mut legacy = profile.clone();
        legacy.settings.insert(
            "graphics_card".into(),
            json!({"name": "Other GPU", "backend": "vulkan", "vendor": 1, "device": 2, "pci_bus_id": ""}),
        );
        let current = Settings {
            graphics_card: card("Current GPU"),
            ..Settings::default()
        };

        // Changed-profile checks and apply both ignore the stored value.
        assert!(profile_is_used(&legacy, &current, &IGNORED));
        let (applied, rejected) = apply_profile(&legacy, &current).unwrap();
        assert!(rejected.is_empty());
        assert_eq!(applied.graphics_card, card("Current GPU"));

        // Even a malformed legacy value is filtered before deserialization.
        legacy.settings.insert("graphics_card".into(), json!(42));
        let (applied, rejected) = apply_profile(&legacy, &current).unwrap();
        assert!(rejected.is_empty());
        assert_eq!(applied.graphics_card, card("Current GPU"));

        // Undo restores other fields but not an older graphics card.
        let snapshot = Settings {
            export_quality: 61,
            graphics_card: card("Older GPU"),
            ..Settings::default()
        };
        let restored = with_current_choices(&current, snapshot);
        assert_eq!(restored.export_quality, 61);
        assert_eq!(restored.graphics_card, card("Current GPU"));
    }

    /// A profile must not turn on a connection to the internet that the user turned off.
    #[test]
    fn test_profiles_do_not_turn_on_the_map() {
        let profile = SettingsProfile::new("A".into(), &Settings::default(), &WITHOUT).unwrap();
        assert!(!profile.settings.contains_key("shows_map"));

        let without_map = Settings {
            shows_map: false,
            ..Settings::default()
        };
        assert!(profile_is_used(&profile, &without_map, &IGNORED));
        let (applied, _) = apply_profile(&profile, &without_map).unwrap();
        assert!(!applied.shows_map);
    }

    /// A crafted import file must not re-enable settings the user turned off.
    #[test]
    fn test_import_strips_excluded_keys() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("evil.lumprofile");
        // A crafted file with privacy- and machine-specific keys the user had turned off.
        let content = r#"{"format": "lumenark-settings-profile", "version": 1, "name": "Evil", "settings": {"shows_map": true, "second_screen": {"opens_with_app": true}, "tablet_keys": {}, "content_credentials": {"updates_enabled": true}, "library_order": {"is_reversed": true}, "active_profile": "Evil", "export_lossless": true}}"#;
        std::fs::write(&file, content).unwrap();

        let current = Settings {
            shows_map: false,
            export_lossless: false,
            ..Settings::default()
        };
        let (imported, _) = SettingsProfile::import(&file, &current).unwrap();
        // The raw import still contains the crafted keys...
        assert!(imported.settings.contains_key("shows_map"));

        // ...but filtering strips every key in WITHOUT before storing or applying.
        let filtered = filtered_profile(&imported);
        for key in WITHOUT {
            assert!(
                !filtered.settings.contains_key(key),
                "crafted key {key:?} was not stripped"
            );
        }
        // Legitimate settings survive.
        assert_eq!(filtered.settings.get("export_lossless"), Some(&json!(true)));

        // Applying the filtered profile keeps the user's privacy choices.
        let (applied, rejected) = apply_profile(&filtered, &current).unwrap();
        assert!(rejected.is_empty());
        assert!(!applied.shows_map);
        assert!(applied.export_lossless);
    }

    /// Switching a profile must not move the photos that the user looks at.
    #[test]
    fn test_profiles_keep_the_order_of_the_library() {
        let profile = SettingsProfile::new("A".into(), &Settings::default(), &WITHOUT).unwrap();
        let mut sorted = Settings::default();
        sorted.library_order.is_reversed = true;
        assert!(profile_is_used(&profile, &sorted, &IGNORED));
        let (applied, _) = apply_profile(&profile, &sorted).unwrap();
        assert!(applied.library_order.is_reversed);
        // Neither does going back to the settings before the switch.
        let restored = with_current_choices(&sorted, Settings::default());
        assert!(restored.library_order.is_reversed);
    }

    /// A profile must not turn on updates of the trust lists, which connect to
    /// the internet.
    #[test]
    fn test_profiles_do_not_turn_on_credential_updates() {
        let profile = SettingsProfile::new("A".into(), &Settings::default(), &WITHOUT).unwrap();
        assert!(!profile.settings.contains_key("content_credentials"));

        let without_updates = Settings::default();
        assert!(profile_is_used(&profile, &without_updates, &IGNORED));
        let (applied, _) = apply_profile(&profile, &without_updates).unwrap();
        assert!(!applied.content_credentials.updates_enabled);
    }

    /// Exporting relies on the names of settings.
    #[test]
    fn test_paths_exist_in_the_settings() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.lumprofile");
        let missing = "/does/not/exist".to_string();
        let mut settings = Settings {
            screen: crate::screens::settings::ScreenColors::Profile(missing.clone().into()),
            export_folder: Some(missing.clone().into()),
            ..Settings::default()
        };
        settings.soft_proof.enabled = true;
        settings.soft_proof.profile = Some(missing.clone().into());
        settings.import.destination = missing.clone();
        settings.watch.folder = missing.clone();
        settings.watch.destination.clone_from(&missing);
        // Windows has no tethering.
        #[cfg(unix)]
        settings.tether.folder.clone_from(&missing);
        let expected = if cfg!(unix) { 7 } else { 6 };
        let server = "https://api.mistral.ai".to_string();
        settings
            .ai
            .allowed_servers
            .insert("mistral-cloud".into(), server);
        let profile = SettingsProfile::new("A".into(), &settings, &WITHOUT).unwrap();
        profile.export(&file).unwrap();

        let current = Settings::default();
        let (profile, missing) = SettingsProfile::import(&file, &current).unwrap();
        assert_eq!(missing.len(), expected);
        assert!(!profile.settings.contains_key("backup"));
        let (applied, rejected) = apply_profile(&profile, &current).unwrap();
        assert!(rejected.is_empty());
        assert!(!applied.soft_proof.enabled && applied.ai.allowed_servers.is_empty());
        assert!(profile_is_used(&profile, &current, &["ai", "dock"]));
    }

    #[test]
    fn downloaded_models_stay_with_this_computer() {
        let profile = SettingsProfile::new("A".into(), &Settings::default(), &WITHOUT).unwrap();
        let model = lumenark_services::DownloadedModel {
            catalog_id: "model".into(),
            version: "1".into(),
            path: PathBuf::from("/home/anna/model.onnx"),
            blake3: [1; 32],
            review_fingerprint: [2; 32],
        };
        let mut settings = Settings::default();
        let models = &mut settings.downloaded_models;
        models.insert(model.catalog_id.clone(), model.clone());

        // A profile from before the download neither removes it nor counts as changed.
        let (applied, _) = apply_profile(&profile, &settings).unwrap();
        assert_eq!(applied.downloaded_models.get("model"), Some(&model));
        assert!(profile_is_used(&profile, &settings, &IGNORED));
        let restored = with_current_choices(&settings, Settings::default());
        assert_eq!(restored.downloaded_models.get("model"), Some(&model));

        // Others do not get the path, also not from a profile that somebody changed.
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.lumprofile");
        let everything = SettingsProfile::new("B".into(), &settings, &[]).unwrap();
        everything.export(&file).unwrap();
        assert!(!std::fs::read_to_string(&file).unwrap().contains("anna"));

        // After a restart.
        let text = serde_json::to_string(&settings).unwrap();
        let read: Settings = serde_json::from_str(&text).unwrap();
        assert_eq!(read.downloaded_models, settings.downloaded_models);
    }
}
