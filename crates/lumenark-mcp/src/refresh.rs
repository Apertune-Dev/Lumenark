//! Keeping up with the app, which can use the same catalog and presets at the same time (ADR-055).

use std::path::{Path, PathBuf};
use std::time::SystemTime;

use lumenark_services::{DevelopPreset, ExportPreset, PresetStore, validate_develop_preset};

use crate::error::McpError;
use crate::server::McpState;
use crate::settings::McpOptions;

/// What tells whether a file was replaced.
type FileState = Option<(SystemTime, u64)>;

fn file_state(path: Option<&Path>) -> FileState {
    let metadata = std::fs::metadata(path?).ok()?;
    Some((metadata.modified().ok()?, metadata.len()))
}

/// The presets that clients can use. A file that is damaged at the start is an error.
pub(crate) struct Presets {
    pub develop: PresetStore<DevelopPreset>,
    pub export: PresetStore<ExportPreset>,
    paths: [Option<PathBuf>; 2],
    states: [FileState; 2],
}

impl Presets {
    pub fn load(options: &McpOptions) -> Result<Self, McpError> {
        let paths = [&options.develop_presets_path, &options.export_presets_path];
        Self::read(paths.map(Clone::clone))
    }

    fn read(paths: [Option<PathBuf>; 2]) -> Result<Self, McpError> {
        // First, so that a change while they are read is found the next time.
        let states = [0, 1].map(|index: usize| file_state(paths[index].as_deref()));
        let develop = match &paths[0] {
            Some(path) => PresetStore::load_strict(path.clone())?,
            None => PresetStore::empty(),
        };
        for preset in develop.presets() {
            validate_develop_preset(preset)?;
        }
        let export = match &paths[1] {
            Some(path) => PresetStore::load_strict(path.clone())?,
            None => PresetStore::empty(),
        };
        Ok(Self {
            develop,
            export,
            paths,
            states,
        })
    }

    /// Read them again if the app saved them. If that fails, the previous ones stay.
    fn refresh(&mut self) {
        let states = [0, 1].map(|index: usize| file_state(self.paths[index].as_deref()));
        if states == self.states {
            return;
        }
        match Self::read(self.paths.clone()) {
            Ok(presets) => *self = presets,
            Err(error) => {
                tracing::warn!(%error, "cannot read the changed presets, keeping the previous ones");
                self.states = states;
            }
        }
    }
}

impl McpState {
    /// Read what the app changed since the last request.
    pub fn refresh(&mut self) -> Result<(), McpError> {
        self.presets.refresh();
        let version = self.catalog.version_of_others()?;
        if version == self.catalog_version {
            return Ok(());
        }
        // The app can be newer after an update, and this program still be running.
        self.catalog.check_supported()?;
        self.library.reload(&self.catalog)?;
        self.catalog_version = version;
        Ok(())
    }
}
