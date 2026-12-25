//! Plugins in a folder of the user.

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use lumenark_core::PluginEffect;
use lumenark_image::{Effect, EffectPart, set_effects};
use lumenark_plugin::{Manifest, Part, Plugin, PluginError};
use tracing::{info, warn};

use crate::add_ons::{Files, RestoredAddOns, write_whole};
use crate::error::ServiceError;

const EXTENSION: &str = "wasm";
/// Contains the IDs of plugins that are switched off.
pub(crate) const DISABLED: &str = "disabled.json";
/// Plugins are usually much smaller. Prevents reading something huge by accident.
const MAX_SIZE: u64 = 64 << 20;

/// All plugins of the user.
///
/// Every change takes effect in the whole process at once, see [`set_effects`].
pub struct Plugins {
    folder: PathBuf,
    installed: Vec<InstalledPlugin>,
    unusable: Vec<UnusableFile>,
}

pub struct InstalledPlugin {
    plugin: Arc<Plugin>,
    hash: String,
    path: PathBuf,
    is_enabled: bool,
}

/// A file in the folder that is not a usable plugin, for example one for a newer version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnusableFile {
    pub path: PathBuf,
    pub problem: String,
}

impl InstalledPlugin {
    fn new(plugin: Plugin, path: PathBuf, is_enabled: bool) -> Self {
        Self {
            hash: blake3::hash(plugin.wasm()).to_hex().to_string(),
            plugin: Arc::new(plugin),
            path,
            is_enabled,
        }
    }

    pub fn manifest(&self) -> &Manifest {
        self.plugin.manifest()
    }

    pub fn is_enabled(&self) -> bool {
        self.is_enabled
    }
}

/// Connects a plugin with the renderer.
struct EffectOfPlugin {
    plugin: Arc<Plugin>,
    /// Authors can forget to change the version, but this is always different.
    hash: String,
}

impl Effect for EffectOfPlugin {
    fn version(&self) -> String {
        self.hash.clone()
    }

    fn reach(&self, values: &BTreeMap<String, f32>) -> f32 {
        self.plugin.manifest().reach(values)
    }

    fn run(
        &self,
        pixels: &mut [[f32; 4]],
        part: EffectPart,
        values: &BTreeMap<String, f32>,
    ) -> Result<(), String> {
        let part = Part {
            width: part.width,
            height: part.height,
            scale: part.scale,
            origin: part.origin,
            photo: part.photo,
        };
        self.plugin
            .run(pixels, part, values)
            .map_err(|e| e.to_string())
    }
}

impl Plugins {
    /// Find the plugins in a folder, which does not have to exist, and make them available.
    /// Does not run any.
    pub fn load(folder: PathBuf) -> Self {
        let disabled = read_disabled(&folder.join(DISABLED));
        let mut plugins = Self {
            folder,
            installed: Vec::new(),
            unusable: Vec::new(),
        };
        for path in files(&plugins.folder).unwrap_or_else(|e| {
            warn!(error = %e, "Failed to read the folder of plugins");
            Vec::new()
        }) {
            let problem = match read_plugin(&path) {
                Ok(plugin) if plugins.find(&plugin.manifest().id).is_none() => {
                    let is_enabled = !disabled.contains(&plugin.manifest().id);
                    let plugin = InstalledPlugin::new(plugin, path, is_enabled);
                    plugins.installed.push(plugin);
                    continue;
                }
                Ok(_) => "another file contains the same plugin".to_string(),
                Err(e) => e.to_string(),
            };
            warn!(path = %path.display(), problem, "Cannot use a plugin");
            plugins.unusable.push(UnusableFile { path, problem });
        }
        plugins.sort();
        plugins.publish();
        plugins
    }

    pub fn installed(&self) -> &[InstalledPlugin] {
        &self.installed
    }

    pub fn unusable(&self) -> &[UnusableFile] {
        &self.unusable
    }

    pub fn find(&self, id: &str) -> Option<&InstalledPlugin> {
        self.installed.iter().find(|p| p.manifest().id == id)
    }

    /// Effects for new layers.
    pub fn effects(&self) -> impl Iterator<Item = &Manifest> {
        let enabled = self.installed.iter().filter(|plugin| plugin.is_enabled);
        enabled.map(InstalledPlugin::manifest)
    }

    /// Read a file that the user chose and check whether it works, without installing it.
    pub fn check_file(path: &Path) -> Result<Plugin, ServiceError> {
        let plugin = read_plugin(path)?;
        plugin.check()?;
        Ok(plugin)
    }

    /// Copy a plugin to the folder and switch it on. Replaces another version of it.
    pub fn install(&mut self, plugin: Plugin) -> Result<(), ServiceError> {
        let id = plugin.manifest().id.clone();
        // Users can put files with any names in the folder.
        let path = match self.find(&id) {
            Some(installed) => installed.path.clone(),
            None => self.folder.join(format!("{id}.{EXTENSION}")),
        };
        write_whole(&path, plugin.wasm())?;
        info!(id, "Installed a plugin");
        self.unusable.retain(|file| file.path != path);
        self.installed.retain(|other| other.manifest().id != id);
        self.installed
            .push(InstalledPlugin::new(plugin, path, true));
        self.sort();
        self.publish();
        self.save_disabled()
    }

    /// Add plugins of a backup that are not there.
    pub(crate) fn restore(&mut self, mut files: Files, report: &mut RestoredAddOns) {
        let disabled = files.remove(DISABLED);
        let disabled: BTreeSet<String> = disabled
            .and_then(|list| serde_json::from_slice(&list).ok())
            .unwrap_or_default();
        for (file, content) in files {
            let hash = blake3::hash(&content);
            let plugin = match Plugin::new(content) {
                Ok(plugin) => plugin,
                Err(e) => {
                    warn!(file, error = %e, "The backup contains a plugin that cannot be used");
                    report.failed.push(file);
                    continue;
                }
            };
            let Manifest { id, name, .. } = plugin.manifest();
            let path = self.folder.join(format!("{id}.{EXTENSION}"));
            let installed = self.find(id);
            if installed.is_some_and(|installed| *hash.to_hex() == *installed.hash) {
                continue;
            }
            // Or a file that this version of the app cannot use.
            if installed.is_some() || path.exists() {
                report.other_versions.push(name.clone());
                continue;
            }
            if let Err(e) = write_whole(&path, plugin.wasm()) {
                warn!(id, error = %e, "Cannot restore a plugin");
                report.failed.push(name.clone());
                continue;
            }
            let is_enabled = !disabled.contains(id);
            self.installed
                .push(InstalledPlugin::new(plugin, path, is_enabled));
            report.added += 1;
        }
        self.sort();
        self.publish();
        let saved = std::fs::create_dir_all(&self.folder)
            .map_err(ServiceError::from)
            .and_then(|()| self.save_disabled());
        if let Err(e) = saved {
            warn!(error = %e, "Cannot save which plugins are switched off");
            report
                .failed
                .push("the list of plugins that are switched off".into());
        }
    }

    /// Delete a plugin. Photos keep its settings, in case it is installed again.
    pub fn remove(&mut self, id: &str) -> Result<(), ServiceError> {
        let Some(index) = self.installed.iter().position(|p| p.manifest().id == id) else {
            return Ok(());
        };
        match std::fs::remove_file(&self.installed[index].path) {
            Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
            _ => {}
        }
        self.installed.remove(index);
        self.publish();
        self.save_disabled()
    }

    /// Switch a plugin on or off. One that failed gets another chance.
    pub fn set_enabled(&mut self, id: &str, is_enabled: bool) -> Result<(), ServiceError> {
        for plugin in &mut self.installed {
            if plugin.manifest().id == id {
                plugin.is_enabled = is_enabled;
            }
        }
        self.publish();
        self.save_disabled()
    }

    fn sort(&mut self) {
        let name = |plugin: &InstalledPlugin| plugin.manifest().name.to_lowercase();
        self.installed.sort_by_key(name);
    }

    /// Let the renderer use the plugins that are switched on.
    fn publish(&self) {
        let enabled = self.installed.iter().filter(|plugin| plugin.is_enabled);
        set_effects(enabled.map(|installed| {
            let effect: Arc<dyn Effect> = Arc::new(EffectOfPlugin {
                hash: installed.hash.clone(),
                plugin: installed.plugin.clone(),
            });
            (installed.manifest().id.clone(), effect)
        }));
    }

    fn save_disabled(&self) -> Result<(), ServiceError> {
        let disabled = self.installed.iter().filter(|plugin| !plugin.is_enabled);
        let ids: BTreeSet<_> = disabled.map(|plugin| &plugin.manifest().id).collect();
        let content = serde_json::to_string_pretty(&ids).map_err(std::io::Error::from)?;
        Ok(std::fs::write(self.folder.join(DISABLED), content)?)
    }
}

/// Files that can be plugins, in a fixed order. None if there is no folder.
fn files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(folder) {
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        entries => entries?,
    };
    let paths = entries.filter_map(|entry| Some(entry.ok()?.path()));
    let mut paths: Vec<_> = paths
        .filter(|path| path.extension().is_some_and(|e| e == EXTENSION))
        .collect();
    paths.sort();
    Ok(paths)
}

/// Everything for a backup.
pub(crate) fn stored_files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut paths = files(folder)?;
    // Too large ones cannot be used anyway.
    paths.retain(|path| path.metadata().is_ok_and(|file| file.len() <= MAX_SIZE));
    paths.push(folder.join(DISABLED));
    Ok(paths)
}

/// The IDs of all plugins in a folder, also of those that are switched off.
pub(crate) fn ids(folder: &Path) -> BTreeSet<String> {
    let paths = files(folder).unwrap_or_default();
    let plugins = paths.iter().filter_map(|path| read_plugin(path).ok());
    plugins.map(|plugin| plugin.manifest().id.clone()).collect()
}

/// The settings of a new layer with this effect.
pub fn new_effect(manifest: &Manifest) -> PluginEffect {
    PluginEffect {
        plugin: manifest.id.clone(),
        name: manifest.name.clone(),
        // Saved, so that photos do not change if another version has other defaults.
        values: manifest
            .parameters
            .iter()
            .map(|parameter| (parameter.id.clone(), parameter.default_value()))
            .collect(),
    }
}

fn read_plugin(path: &Path) -> Result<Plugin, ServiceError> {
    if std::fs::metadata(path)?.len() > MAX_SIZE {
        return Err(PluginError::NotAPlugin.into());
    }
    Ok(Plugin::new(std::fs::read(path)?)?)
}

fn read_disabled(path: &Path) -> BTreeSet<String> {
    let content = match std::fs::read_to_string(path) {
        Ok(content) => content,
        Err(e) => {
            if e.kind() != ErrorKind::NotFound {
                warn!(error = %e, "Failed to read which plugins are switched off");
            }
            return BTreeSet::new();
        }
    };
    serde_json::from_str(&content).unwrap_or_else(|e| {
        warn!(error = %e, "The list of plugins that are switched off is damaged");
        BTreeSet::new()
    })
}

#[cfg(test)]
mod tests {
    use lumenark_image::effect_problem;

    use super::*;

    /// A plugin that does nothing. The ID must be unique among all tests.
    fn wasm(id: &str, version: &str) -> Vec<u8> {
        let manifest = format!(
            r#"{{"api": 1, "id": "{id}", "name": "{id}", "version": "{version}",
               "kind": "effect", "parameters": [{{"id": "a", "name": "A", "type": "number",
               "min": 0, "max": 9, "default": 4}}]}}"#
        );
        let manifest = manifest.replace('"', "\\\"").replace('\n', " ");
        let text = format!(
            r#"(module (memory (export "memory") 1)
                (func (export "lumenark_allocate") (param i32) (result i32) (i32.const 0))
                (func (export "lumenark_run") (param i32 i32 i32 i32 i32 i32) (result i32)
                    (i32.const 0))
                (@custom "lumenark-plugin" "{manifest}"))"#
        );
        wat::parse_str(text).unwrap()
    }

    /// Everything in one test, because it changes the effects of the whole process.
    #[test]
    fn test_plugins() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("plugins");
        let mut plugins = Plugins::load(folder.clone());
        assert!(plugins.installed().is_empty());

        let file = dir.path().join("download.wasm");
        let install = |plugins: &mut Plugins, id, version| {
            std::fs::write(&file, wasm(id, version)).unwrap();
            plugins
                .install(Plugins::check_file(&file).unwrap())
                .unwrap();
        };
        install(&mut plugins, "z.first", "1");
        install(&mut plugins, "a.second", "1");
        install(&mut plugins, "z.first", "2");
        let list = |plugins: &Plugins| {
            let all = plugins.installed().iter().map(|plugin| {
                let manifest = plugin.manifest();
                format!(
                    "{} {} {}",
                    manifest.id,
                    manifest.version,
                    plugin.is_enabled()
                )
            });
            all.collect::<Vec<_>>()
        };
        assert_eq!(list(&plugins), ["a.second 1 true", "z.first 2 true"]);
        assert_eq!(effect_problem("z.first"), None);
        let effect = new_effect(plugins.find("z.first").unwrap().manifest());
        assert_eq!(effect.values["a"], 4.0);

        // Everything is still the same after a restart.
        plugins.set_enabled("z.first", false).unwrap();
        assert!(effect_problem("z.first").is_some());
        assert_eq!(plugins.effects().count(), 1);
        std::fs::write(folder.join("copy.wasm"), wasm("a.second", "0")).unwrap();
        std::fs::write(folder.join("other.wasm"), "text").unwrap();
        std::fs::write(folder.join("notes.txt"), "text").unwrap();
        let mut plugins = Plugins::load(folder.clone());
        assert_eq!(list(&plugins), ["a.second 1 true", "z.first 2 false"]);
        let unusable = plugins.unusable().iter();
        let names: Vec<_> = unusable
            .map(|file| file.path.file_name().unwrap())
            .collect();
        assert_eq!(names, ["copy.wasm", "other.wasm"]);

        plugins.remove("a.second").unwrap();
        plugins.remove("z.first").unwrap();
        plugins.remove("z.first").unwrap();
        assert!(!folder.join("z.first.wasm").exists());
        assert!(effect_problem("a.second").is_some());
        // A new installation is switched on again.
        install(&mut plugins, "z.first", "3");
        assert_eq!(list(&plugins), ["z.first 3 true"]);

        std::fs::write(&file, "text").unwrap();
        let result = Plugins::check_file(&file);
        assert!(matches!(
            result,
            Err(ServiceError::Plugin(PluginError::NotAPlugin))
        ));
    }
}
