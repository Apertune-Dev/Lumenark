//! Managing plugins, and the settings of layers that use them.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::{Layer, LayerId, PluginEffect};
use lumenark_services::{
    InstalledPlugin, Parameter, ParameterKind, Plugin, PluginError, PluginErrorKind, Plugins,
    ServiceError, effect_problem, new_effect, set_effect_value,
};

use crate::app::{LumenarkApp, owned_text_argument};
use crate::develop::adjustments_panel::slider_localized;
use crate::localization::{
    Localizer, MessageArgs, MessageId, OwnedMessageArgs, StatusMessage, TECHNICAL_DETAILS,
};
use crate::settings::window::SettingsPage;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

pub(crate) struct PluginWindow {
    pub plugins: Plugins,
    /// A file that is checked in the background.
    is_installing: bool,
    /// Why the last action failed, retained as a localizable source.
    problem: Option<StatusMessage>,
    /// The plugin that the user is asked about.
    removing: Option<String>,
}

enum PluginAction {
    Install,
    SetEnabled(String, bool),
    AskToRemove(Option<String>),
    Remove(String),
}

/// An unstructured diagnostic remains raw technical details. Structured
/// plugin errors use their stable kind below, never their English Display text.
fn raw_plugin_error(details: String) -> (MessageId, OwnedMessageArgs) {
    (
        MessageId::PluginErrorRaw,
        owned_text_argument(TECHNICAL_DETAILS, &details),
    )
}

/// Map a structured plugin error at the app boundary. The English messages
/// include the legacy ServiceError::Plugin wrapper; every string payload is
/// passed separately as raw technical details, including runtime diagnostics.
/// Some producers flatten mixed host/plugin details into these strings. They
/// are deliberately not parsed or matched as English; only the structured
/// outer variant is mapped until those producers expose neutral descriptors.
fn plugin_error_message(error: &PluginError) -> (MessageId, OwnedMessageArgs) {
    let kind = error.kind();
    let id = match kind {
        PluginErrorKind::NotAPlugin => MessageId::PluginErrorNotAPlugin,
        PluginErrorKind::Manifest => MessageId::PluginErrorManifest,
        PluginErrorKind::TooNew => MessageId::PluginErrorTooNew,
        PluginErrorKind::TooLarge => MessageId::PluginErrorTooLarge,
        PluginErrorKind::Access => MessageId::PluginErrorAccess,
        PluginErrorKind::Incomplete => MessageId::PluginErrorIncomplete,
        PluginErrorKind::Damaged => MessageId::PluginErrorDamaged,
        PluginErrorKind::TooSlow => MessageId::PluginErrorTooSlow,
        PluginErrorKind::Stopped => MessageId::PluginErrorStopped,
    };
    let args = match kind {
        PluginErrorKind::Manifest
        | PluginErrorKind::Access
        | PluginErrorKind::Incomplete
        | PluginErrorKind::Damaged
        | PluginErrorKind::Stopped => {
            owned_text_argument(TECHNICAL_DETAILS, error.details().unwrap_or(""))
        }
        PluginErrorKind::NotAPlugin
        | PluginErrorKind::TooNew
        | PluginErrorKind::TooLarge
        | PluginErrorKind::TooSlow => OwnedMessageArgs::default(),
    };
    (id, args)
}

fn plugin_service_error_message(error: &ServiceError) -> (MessageId, OwnedMessageArgs) {
    match error {
        ServiceError::Plugin(plugin) => plugin_error_message(plugin),
        _ => raw_plugin_error(error.to_string()),
    }
}

fn plugin_task_error_message(error: &TaskError) -> (MessageId, OwnedMessageArgs) {
    let error = error.as_ref();
    if let Some(service) = error.downcast_ref::<ServiceError>() {
        plugin_service_error_message(service)
    } else {
        raw_plugin_error(error.to_string())
    }
}

fn plugin_service_problem(localization: &Localizer, error: &ServiceError) -> StatusMessage {
    let (id, args) = plugin_service_error_message(error);
    StatusMessage::localized(localization, id, &args.as_args(), true)
}

fn plugin_task_problem(localization: &Localizer, error: &TaskError) -> StatusMessage {
    let (id, args) = plugin_task_error_message(error);
    StatusMessage::localized(localization, id, &args.as_args(), true)
}

/// Render the optional author/license/ID line as one complete message. The
/// presence key is computed from the raw values, and no translated (or raw)
/// list fragments are joined in Rust.
fn plugin_details_text(localization: &Localizer, author: &str, license: &str, id: &str) -> String {
    let kind = match (author.is_empty(), license.is_empty(), id.is_empty()) {
        (false, false, false) => "author-license-id",
        (false, false, true) => "author-license",
        (false, true, false) => "author-id",
        (false, true, true) => "author",
        (true, false, false) => "license-id",
        (true, false, true) => "license",
        (true, true, false) => "id",
        (true, true, true) => "none",
    };
    let args = MessageArgs::new()
        .with("kind", kind)
        .with("author", author)
        .with("license", license)
        .with("id", id);
    localization.format(MessageId::PluginDetails, &args)
}

impl PluginWindow {
    pub fn load(folder: PathBuf) -> Self {
        Self {
            plugins: Plugins::load(folder),
            is_installing: false,
            problem: None,
            removing: None,
        }
    }

    /// Forget messages and questions when the user leaves.
    pub fn forget(&mut self) {
        self.problem = None;
        self.removing = None;
    }

    /// Re-render a retained problem without clearing the confirmation or any
    /// other open work when the active catalog changes.
    pub(crate) fn reload_localization(&mut self, localization: &Localizer) {
        if let Some(problem) = &mut self.problem {
            problem.reload(localization);
        }
    }
}

impl LumenarkApp {
    /// Render the page of the settings with all plugins.
    pub(crate) fn ui_plugins(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let window = &self.plugin_window;
        let mut action = None;
        ui.weak(localization.text(MessageId::PluginSettingsHint));
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let button = egui::Button::new(localization.text(MessageId::PluginInstall));
            let button = ui.add_enabled(!window.is_installing, button);
            if button
                .on_hover_text(localization.text(MessageId::PluginInstallHint))
                .clicked()
            {
                action = Some(PluginAction::Install);
            }
            if window.is_installing {
                ui.spinner();
            }
        });
        if let Some(problem) = &window.problem {
            ui.colored_label(ui.visuals().error_fg_color, problem.text());
        }
        ui.separator();
        if window.plugins.installed().is_empty() {
            ui.weak(localization.text(MessageId::PluginNoneInstalled));
        }
        for plugin in window.plugins.installed() {
            let is_removing = window.removing.as_ref() == Some(&plugin.manifest().id);
            action = ui_plugin(ui, &localization, plugin, is_removing).or(action.take());
            ui.separator();
        }
        for file in window.plugins.unusable() {
            // UnusableFile.problem is a flattened file diagnostic. Its raw
            // payload stays verbatim; only this app-owned row wrapper is
            // localized, without inferring structure from English text.
            let name = file
                .path
                .file_name()
                .unwrap_or_default()
                .display()
                .to_string();
            let args = MessageArgs::new()
                .with("name", name.as_str())
                .with(TECHNICAL_DETAILS, file.problem.as_str());
            let text = localization.format(MessageId::PluginFileProblem, &args);
            ui.colored_label(ui.visuals().warn_fg_color, text)
                .on_hover_text(file.path.display().to_string());
        }
        if let Some(action) = action {
            self.run_plugin_action(ui.ctx(), action);
        }
    }

    fn run_plugin_action(&mut self, ctx: &egui::Context, action: PluginAction) {
        let localization = self.localization.clone();
        let window = &mut self.plugin_window;
        window.problem = None;
        window.removing = None;
        let result = match action {
            PluginAction::Install => {
                if let Some(path) = choose_file(&localization) {
                    window.is_installing = true;
                    // Compiling takes a while.
                    let work = move || Plugins::check_file(&path);
                    self.tasks.run(ctx, work, |result| {
                        TaskResult::PluginChecked(result.map(Box::new))
                    });
                }
                return;
            }
            PluginAction::AskToRemove(id) => {
                window.removing = id;
                return;
            }
            PluginAction::SetEnabled(id, is_enabled) => window.plugins.set_enabled(&id, is_enabled),
            PluginAction::Remove(id) => window.plugins.remove(&id),
        };
        if let Err(e) = result {
            window.problem = Some(plugin_service_problem(&localization, &e));
        }
        self.show_changed_plugins();
    }

    /// Install a plugin that was checked in the background.
    pub(crate) fn finish_plugin_check(&mut self, result: Result<Box<Plugin>, TaskError>) {
        let localization = self.localization.clone();
        let window = &mut self.plugin_window;
        window.is_installing = false;
        let plugin = match result {
            Ok(plugin) => *plugin,
            Err(e) => {
                window.problem = Some(plugin_task_problem(&localization, &e));
                return;
            }
        };
        let name = plugin.manifest().name.clone();
        let is_update = window.plugins.find(&plugin.manifest().id).is_some();
        match window.plugins.install(plugin) {
            Ok(()) if is_update => {
                let args = MessageArgs::new().with("name", name.as_str());
                self.show_message(MessageId::PluginStatusUpdated, &args);
            }
            Ok(()) => {
                let args = MessageArgs::new().with("name", name.as_str());
                self.show_message(MessageId::PluginStatusInstalled, &args);
            }
            Err(e) => window.problem = Some(plugin_service_problem(&localization, &e)),
        }
        self.show_changed_plugins();
    }

    /// Render everything again that can contain effects.
    fn show_changed_plugins(&mut self) {
        self.show_other_effects();
        self.library.thumbnails.invalidate_all();
    }

    /// Render the effects in the menu for new layers.
    pub(crate) fn ui_effect_menu(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        ui.separator();
        ui.menu_button(localization.text(MessageId::PluginEffectMenu), |ui| {
            let mut chosen = None;
            for manifest in self.plugin_window.plugins.effects() {
                // The manifest name and description are plugin-provided and
                // deliberately remain raw, including their English text.
                let button = ui.button(&manifest.name);
                let button = if manifest.description.is_empty() {
                    button
                } else {
                    button.on_hover_text(&manifest.description)
                };
                if button.clicked() {
                    chosen = Some(new_effect(manifest));
                }
            }
            if self.plugin_window.plugins.effects().next().is_none() {
                ui.weak(localization.text(MessageId::PluginEffectMenuEmpty));
            }
            ui.separator();
            if ui
                .button(localization.text(MessageId::MenuPlugins))
                .clicked()
            {
                self.settings_window.open(Some(SettingsPage::Plugins));
            }
            if let Some(effect) = chosen {
                self.add_new_layer(Layer::effect(effect));
            }
        });
    }

    /// Render the settings of a layer with an effect.
    pub(crate) fn ui_effect_settings(
        &mut self,
        ui: &mut egui::Ui,
        layer: LayerId,
        effect: &PluginEffect,
    ) {
        let localization = self.localization.clone();
        if let Some(problem) = effect_problem(&effect.plugin) {
            // effect_problem is a flattened diagnostic string. Keep it raw
            // rather than guessing at host/plugin ownership from English.
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, problem.as_str());
            let text = localization.format(MessageId::PluginEffectWarning, &args);
            ui.colored_label(ui.visuals().warn_fg_color, text);
            if ui
                .button(localization.text(MessageId::MenuPlugins))
                .clicked()
            {
                self.settings_window.open(Some(SettingsPage::Plugins));
            }
            ui.add_space(4.0);
        }
        let Some(plugin) = self.plugin_window.plugins.find(&effect.plugin) else {
            // Both values are saved/plugin-provided data; only the complete
            // punctuation wrapper belongs to the app catalog.
            let args = MessageArgs::new()
                .with("name", effect.name.as_str())
                .with("id", effect.plugin.as_str());
            ui.weak(localization.format(MessageId::PluginEffectMissing, &args));
            return;
        };
        let manifest = plugin.manifest();
        if !manifest.description.is_empty() {
            ui.weak(&manifest.description);
            ui.add_space(4.0);
        }
        let mut change = None;
        for parameter in &manifest.parameters {
            let value = parameter.value(&effect.values);
            let response = ui.scope(|ui| ui_parameter(ui, &localization, parameter, value));
            if let Some(value) = response.inner {
                change = Some((parameter.id.clone(), value));
            }
            if !parameter.description.is_empty() {
                response.response.on_hover_text(&parameter.description);
            }
        }
        if let Some((parameter, value)) = change {
            self.edit_localized(MessageId::PluginErrorChangeEffect, |session| {
                set_effect_value(session, layer, &parameter, Some(value))
            });
        }
    }
}

/// Render one plugin in the list.
fn ui_plugin(
    ui: &mut egui::Ui,
    localization: &Localizer,
    plugin: &InstalledPlugin,
    is_removing: bool,
) -> Option<PluginAction> {
    let manifest = plugin.manifest();
    let id = &manifest.id;
    let mut action = None;
    ui.horizontal(|ui| {
        let mut is_enabled = plugin.is_enabled();
        let name = egui::RichText::new(&manifest.name).strong();
        if ui
            .toggle(&mut is_enabled, name)
            .on_hover_text(localization.text(MessageId::PluginEnabledHint))
            .changed()
        {
            action = Some(PluginAction::SetEnabled(id.clone(), is_enabled));
        }
        ui.weak(&manifest.version);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !is_removing
                && ui
                    .button(localization.text(MessageId::ActionRemove))
                    .clicked()
            {
                action = Some(PluginAction::AskToRemove(Some(id.clone())));
            }
        });
    });
    if !manifest.description.is_empty() {
        ui.label(&manifest.description);
    }
    ui.weak(plugin_details_text(
        localization,
        &manifest.author,
        &manifest.license,
        id,
    ));
    if let Some(problem) = effect_problem(id).filter(|_| plugin.is_enabled()) {
        ui.horizontal_wrapped(|ui| {
            // The flattened effect diagnostic stays raw at this boundary.
            ui.colored_label(ui.visuals().warn_fg_color, problem);
            if ui
                .small_button(localization.text(MessageId::ActionTryAgain))
                .clicked()
            {
                action = Some(PluginAction::SetEnabled(id.clone(), true));
            }
        });
    }
    if is_removing {
        ui.label(localization.text(MessageId::PluginRemoveConfirmation));
        ui.horizontal(|ui| {
            if ui
                .button(localization.text(MessageId::PluginRemoveConfirm))
                .clicked()
            {
                action = Some(PluginAction::Remove(id.clone()));
            }
            if ui
                .button(localization.text(MessageId::DialogCancel))
                .clicked()
            {
                action = Some(PluginAction::AskToRemove(None));
            }
        });
    }
    action
}

/// Render the control for a parameter. Returns the new value if the user changed it.
fn ui_parameter(
    ui: &mut egui::Ui,
    localization: &Localizer,
    parameter: &Parameter,
    mut value: f32,
) -> Option<f32> {
    match &parameter.kind {
        ParameterKind::Number { min, max, default } => {
            let (step, decimals) = step_of(max - min);
            let limits = (*min..=*max, *default);
            let format = |value: f64| format!("{value:.decimals$}");
            // The parameter name is plugin-provided. The pass-through message
            // keeps it verbatim while the existing localized slider supplies
            // the app-owned reset hint.
            let args = MessageArgs::new().with("name", parameter.name.as_str());
            slider_localized(
                ui,
                localization,
                MessageId::PluginParameterName,
                &args,
                &mut value,
                limits,
                step,
                format,
            )
            .then_some(value)
        }
        ParameterKind::Switch { .. } => {
            let mut is_on = value != 0.0;
            ui.toggle(&mut is_on, &parameter.name)
                .changed()
                .then_some(f32::from(u8::from(is_on)))
        }
        ParameterKind::Choice { options, .. } => {
            let current = value as usize;
            let mut chosen = current;
            ui.horizontal(|ui| {
                ui.label(&parameter.name);
                egui::ComboBox::from_id_salt(&parameter.id)
                    .selected_text(options.get(current).map_or("", String::as_str))
                    .show_ui(ui, |ui| {
                        for (index, option) in options.iter().enumerate() {
                            ui.selectable_value(&mut chosen, index, option);
                        }
                    });
            });
            (chosen != current).then_some(chosen as f32)
        }
    }
}

/// A round step for a slider with about 100 or more of them, and how many decimals it needs.
fn step_of(range: f32) -> (f64, usize) {
    let exponent = (f64::from(range) / 100.0).log10().floor().clamp(-6.0, 0.0);
    (10_f64.powf(exponent), -exponent as usize)
}

fn choose_file(localization: &Localizer) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter(localization.text(MessageId::PluginFileFilter), &["wasm"])
        .pick_file()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn render(localization: &Localizer, id: MessageId, args: &OwnedMessageArgs) -> String {
        localization.format(id, &args.as_args())
    }

    #[test]
    fn test_steps_of_sliders() {
        for (range, step, decimals) in [
            (297.0, 1.0, 0),
            (100.0, 1.0, 0),
            (50.0, 0.1, 1),
            (1.0, 0.01, 2),
            (100_000.0, 1.0, 0),
        ] {
            let (found, places) = step_of(range);
            assert!((found - step).abs() < 1e-9, "{range}: {found}");
            assert_eq!(places, decimals);
        }
    }

    #[test]
    fn exact_english_for_plugin_chrome_and_raw_arguments() {
        let localization = Localizer::bootstrap();
        for (id, expected) in [
            (
                MessageId::PluginSettingsHint,
                "Plugins add effects, which you use as layers. They cannot read your files or use the network.",
            ),
            (MessageId::PluginInstall, "Install…"),
            (MessageId::PluginInstallHint, "Choose a .wasm file"),
            (MessageId::PluginNoneInstalled, "No plugins are installed."),
            (MessageId::PluginEffectMenu, "Effect"),
            (
                MessageId::PluginEffectMenuEmpty,
                "Effects come from plugins",
            ),
            (
                MessageId::PluginEnabledHint,
                "Whether the plugin can be used",
            ),
            (
                MessageId::PluginRemoveConfirmation,
                "Photos with this effect are then shown without it. They can only be exported if the layer is hidden.",
            ),
            (MessageId::PluginRemoveConfirm, "Remove plugin"),
            (MessageId::PluginFileFilter, "Plugins"),
        ] {
            assert_eq!(localization.text(id), expected, "{}", id.as_str());
        }

        let args = MessageArgs::new()
            .with("name", "bad.wasm")
            .with(TECHNICAL_DETAILS, "raw file diagnostic")
            .to_owned();
        assert_eq!(
            render(&localization, MessageId::PluginFileProblem, &args),
            "bad.wasm: raw file diagnostic"
        );
        for (id, expected) in [
            (
                MessageId::PluginStatusInstalled,
                "Installed the plugin “Raw”",
            ),
            (MessageId::PluginStatusUpdated, "Updated the plugin “Raw”"),
        ] {
            let args = MessageArgs::new().with("name", "Raw").to_owned();
            assert_eq!(render(&localization, id, &args), expected);
        }
        let args = MessageArgs::new()
            .with(TECHNICAL_DETAILS, "raw effect diagnostic")
            .to_owned();
        assert_eq!(
            render(&localization, MessageId::PluginEffectWarning, &args),
            "This effect does not work: raw effect diagnostic. The photo is shown without it. To export the photo, hide this layer."
        );
        let args = MessageArgs::new()
            .with("name", "Raw effect")
            .with("id", "org.example.raw")
            .to_owned();
        assert_eq!(
            render(&localization, MessageId::PluginEffectMissing, &args),
            "Raw effect (org.example.raw)"
        );
        let args = MessageArgs::new()
            .with(TECHNICAL_DETAILS, "Layer not found: 42")
            .to_owned();
        assert_eq!(
            render(&localization, MessageId::PluginErrorChangeEffect, &args),
            "Failed to change the effect: Layer not found: 42"
        );
        // A plugin parameter name is data, even when it resembles app chrome.
        let args = MessageArgs::new().with("name", "Install…").to_owned();
        assert_eq!(
            render(&localization, MessageId::PluginParameterName, &args),
            "Install…"
        );
    }

    #[test]
    fn plugin_details_preserve_every_legacy_presence_combination() {
        let localization = Localizer::bootstrap();
        for (author, license, id, expected) in [
            ("Author", "MIT", "org.example", "Author · MIT · org.example"),
            ("Author", "MIT", "", "Author · MIT"),
            ("Author", "", "org.example", "Author · org.example"),
            ("Author", "", "", "Author"),
            ("", "MIT", "org.example", "MIT · org.example"),
            ("", "MIT", "", "MIT"),
            ("", "", "org.example", "org.example"),
            ("", "", "", ""),
        ] {
            assert_eq!(
                plugin_details_text(&localization, author, license, id),
                expected,
                "author={author:?} license={license:?} id={id:?}"
            );
        }
    }

    #[test]
    fn structured_plugin_errors_map_by_kind_with_exact_legacy_english() {
        let localization = Localizer::bootstrap();
        for (error, expected_id) in [
            (PluginError::NotAPlugin, MessageId::PluginErrorNotAPlugin),
            (
                PluginError::Manifest("raw manifest".into()),
                MessageId::PluginErrorManifest,
            ),
            (PluginError::TooNew, MessageId::PluginErrorTooNew),
            (PluginError::TooLarge, MessageId::PluginErrorTooLarge),
            (
                PluginError::Access("raw access".into()),
                MessageId::PluginErrorAccess,
            ),
            (
                PluginError::Incomplete("raw incomplete".into()),
                MessageId::PluginErrorIncomplete,
            ),
            (
                PluginError::Damaged("raw wasm diagnostic".into()),
                MessageId::PluginErrorDamaged,
            ),
            (PluginError::TooSlow, MessageId::PluginErrorTooSlow),
            (
                PluginError::Stopped("raw trap diagnostic".into()),
                MessageId::PluginErrorStopped,
            ),
        ] {
            let service = ServiceError::Plugin(error.clone());
            let (id, args) = plugin_service_error_message(&service);
            assert_eq!(id, expected_id, "{:?}", error.kind());
            assert_eq!(
                render(&localization, id, &args),
                service.to_string(),
                "{:?}",
                error.kind()
            );
            // The background-check channel preserves the same structured
            // ServiceError through its boxed TaskError boundary.
            let task: TaskError = Box::new(ServiceError::Plugin(error.clone()));
            let (task_id, task_args) = plugin_task_error_message(&task);
            assert_eq!(task_id, expected_id, "task {:?}", error.kind());
            assert_eq!(
                render(&localization, task_id, &task_args),
                service.to_string(),
                "task {:?}",
                error.kind()
            );
        }
    }

    #[test]
    fn unstructured_plugin_problems_stay_raw_and_owned() {
        let localization = Localizer::bootstrap();
        let service = ServiceError::Io(std::io::Error::other("raw OS diagnostic"));
        let (id, args) = plugin_service_error_message(&service);
        assert_eq!(id, MessageId::PluginErrorRaw);
        assert_eq!(render(&localization, id, &args), service.to_string());

        let task: TaskError = Box::new(std::io::Error::other("raw task diagnostic"));
        let (id, args) = plugin_task_error_message(&task);
        assert_eq!(id, MessageId::PluginErrorRaw);
        assert_eq!(render(&localization, id, &args), task.to_string());

        let service = ServiceError::Plugin(PluginError::Manifest("raw payload".into()));
        let mut problem = plugin_service_problem(&localization, &service);
        assert_eq!(problem.text(), service.to_string());
        // The retained StatusMessage source can be rebuilt without flattening
        // the problem into a new raw string. Generic catalog-switch reload
        // behavior is covered by localization::status::tests.
        problem.reload(&localization);
        assert_eq!(problem.text(), service.to_string());
    }
}
