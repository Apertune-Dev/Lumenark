//! Managing plugins, and the settings of layers that use them.

use std::path::PathBuf;

use eframe::egui;
use lumenark_core::{Layer, LayerId, PluginEffect};
use lumenark_services::{
    InstalledPlugin, Parameter, ParameterKind, Plugin, Plugins, effect_problem, new_effect,
    set_effect_value,
};

use crate::adjustments_panel::slider;
use crate::app::LumenarkApp;
use crate::tasks::{TaskError, TaskResult};

const HINT: &str = "Plugins add effects, which you use as layers. They cannot read your files or \
                    use the network.";

pub(crate) struct PluginWindow {
    pub plugins: Plugins,
    pub is_open: bool,
    /// A file that is checked in the background.
    is_installing: bool,
    /// Why the last action failed.
    problem: Option<String>,
    /// The plugin that the user is asked about.
    removing: Option<String>,
}

enum PluginAction {
    Install,
    SetEnabled(String, bool),
    AskToRemove(Option<String>),
    Remove(String),
}

impl PluginWindow {
    pub fn load(folder: PathBuf) -> Self {
        Self {
            plugins: Plugins::load(folder),
            is_open: false,
            is_installing: false,
            problem: None,
            removing: None,
        }
    }
}

impl LumenarkApp {
    /// Render the window with all plugins.
    pub(crate) fn ui_plugins(&mut self, ctx: &egui::Context) {
        let window = &self.plugin_window;
        if !window.is_open {
            return;
        }
        let mut is_open = true;
        let mut action = None;
        egui::Window::new("Plugins")
            .open(&mut is_open)
            .collapsible(false)
            .default_width(440.0)
            .show(ctx, |ui| {
                ui.weak(HINT);
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    let button = egui::Button::new("Install…");
                    let button = ui.add_enabled(!window.is_installing, button);
                    if button.on_hover_text("Choose a .wasm file").clicked() {
                        action = Some(PluginAction::Install);
                    }
                    if window.is_installing {
                        ui.spinner();
                    }
                });
                if let Some(problem) = &window.problem {
                    ui.colored_label(ui.visuals().error_fg_color, problem);
                }
                ui.separator();
                egui::ScrollArea::vertical()
                    .max_height(400.0)
                    .show(ui, |ui| {
                        if window.plugins.installed().is_empty() {
                            ui.weak("No plugins are installed.");
                        }
                        for plugin in window.plugins.installed() {
                            let is_removing =
                                window.removing.as_ref() == Some(&plugin.manifest().id);
                            action = ui_plugin(ui, plugin, is_removing).or(action.take());
                            ui.separator();
                        }
                        for file in window.plugins.unusable() {
                            let name = file.path.file_name().unwrap_or_default();
                            let text = format!("{}: {}", name.display(), file.problem);
                            let color = ui.visuals().warn_fg_color;
                            ui.colored_label(color, text)
                                .on_hover_text(file.path.display().to_string());
                        }
                    });
            });
        self.plugin_window.is_open = is_open;
        if !is_open {
            self.plugin_window.problem = None;
            self.plugin_window.removing = None;
        }
        if let Some(action) = action {
            self.run_plugin_action(ctx, action);
        }
    }

    fn run_plugin_action(&mut self, ctx: &egui::Context, action: PluginAction) {
        let window = &mut self.plugin_window;
        window.problem = None;
        window.removing = None;
        let result = match action {
            PluginAction::Install => {
                if let Some(path) = choose_file() {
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
            window.problem = Some(e.to_string());
        }
        self.show_changed_plugins();
    }

    /// Install a plugin that was checked in the background.
    pub(crate) fn finish_plugin_check(&mut self, result: Result<Box<Plugin>, TaskError>) {
        let window = &mut self.plugin_window;
        window.is_installing = false;
        let plugin = match result {
            Ok(plugin) => *plugin,
            Err(e) => {
                window.problem = Some(e.to_string());
                return;
            }
        };
        let name = plugin.manifest().name.clone();
        let is_update = window.plugins.find(&plugin.manifest().id).is_some();
        match window.plugins.install(plugin) {
            Ok(()) if is_update => self.show_status(format!("Updated the plugin “{name}”")),
            Ok(()) => self.show_status(format!("Installed the plugin “{name}”")),
            Err(e) => window.problem = Some(e.to_string()),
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
        ui.separator();
        ui.menu_button("Effect", |ui| {
            let mut chosen = None;
            for manifest in self.plugin_window.plugins.effects() {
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
                ui.weak("Effects come from plugins");
            }
            ui.separator();
            if ui.button("Plugins…").clicked() {
                self.plugin_window.is_open = true;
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
        if let Some(problem) = effect_problem(&effect.plugin) {
            let text = format!(
                "This effect does not work: {problem}. The photo is shown without it. To export the \
                 photo, hide this layer."
            );
            ui.colored_label(ui.visuals().warn_fg_color, text);
            if ui.button("Plugins…").clicked() {
                self.plugin_window.is_open = true;
            }
            ui.add_space(4.0);
        }
        let Some(plugin) = self.plugin_window.plugins.find(&effect.plugin) else {
            ui.weak(format!("{} ({})", effect.name, effect.plugin));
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
            let response = ui.scope(|ui| ui_parameter(ui, parameter, value));
            if let Some(value) = response.inner {
                change = Some((parameter.id.clone(), value));
            }
            if !parameter.description.is_empty() {
                response.response.on_hover_text(&parameter.description);
            }
        }
        if let Some((parameter, value)) = change {
            self.edit("Failed to change the effect", |session| {
                set_effect_value(session, layer, &parameter, Some(value))
            });
        }
    }
}

/// Render one plugin in the list.
fn ui_plugin(
    ui: &mut egui::Ui,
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
            .checkbox(&mut is_enabled, name)
            .on_hover_text("Whether the plugin can be used")
            .changed()
        {
            action = Some(PluginAction::SetEnabled(id.clone(), is_enabled));
        }
        ui.weak(&manifest.version);
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !is_removing && ui.button("Remove").clicked() {
                action = Some(PluginAction::AskToRemove(Some(id.clone())));
            }
        });
    });
    if !manifest.description.is_empty() {
        ui.label(&manifest.description);
    }
    let details = [&manifest.author, &manifest.license, id];
    let details: Vec<_> = details
        .into_iter()
        .filter(|text| !text.is_empty())
        .collect();
    let details: Vec<_> = details.iter().map(|text| text.as_str()).collect();
    ui.weak(details.join(" · "));
    if let Some(problem) = effect_problem(id).filter(|_| plugin.is_enabled()) {
        ui.horizontal_wrapped(|ui| {
            ui.colored_label(ui.visuals().warn_fg_color, problem);
            if ui.small_button("Try again").clicked() {
                action = Some(PluginAction::SetEnabled(id.clone(), true));
            }
        });
    }
    if is_removing {
        ui.label(
            "Photos with this effect are then shown without it. They can only be exported if the \
             layer is hidden.",
        );
        ui.horizontal(|ui| {
            if ui.button("Remove plugin").clicked() {
                action = Some(PluginAction::Remove(id.clone()));
            }
            if ui.button("Cancel").clicked() {
                action = Some(PluginAction::AskToRemove(None));
            }
        });
    }
    action
}

/// Render the control for a parameter. Returns the new value if the user changed it.
fn ui_parameter(ui: &mut egui::Ui, parameter: &Parameter, mut value: f32) -> Option<f32> {
    match &parameter.kind {
        ParameterKind::Number { min, max, default } => {
            let (step, decimals) = step_of(max - min);
            let limits = (*min..=*max, *default);
            let format = |value: f64| format!("{value:.decimals$}");
            slider(ui, &parameter.name, &mut value, limits, step, format).then_some(value)
        }
        ParameterKind::Switch { .. } => {
            let mut is_on = value != 0.0;
            ui.checkbox(&mut is_on, &parameter.name)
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

fn choose_file() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .add_filter("Plugins", &["wasm"])
        .pick_file()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
