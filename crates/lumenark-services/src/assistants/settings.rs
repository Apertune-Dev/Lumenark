//! What the user chose in the settings of the app, and that also counts for assistants.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use lumenark_core::DescriptionTemplate;
use serde::Deserialize;

use crate::ai::AiSettings;
use crate::import::Destination;
use crate::library::ProjectPlace;

/// A part of the settings file of the app. Only the app writes it.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default)]
pub struct AssistantSettings {
    pub ai: AiSettings,
    pub import: AssistantImport,
    /// Creator and copyright for new photos that have none.
    pub description_template: DescriptionTemplate,
}

/// How the user imports photos.
#[derive(Debug, Clone, Deserialize)]
#[serde(default)]
pub struct AssistantImport {
    destination: String,
    by_date: bool,
    /// Make JPEG files a part of the RAW photo with the same name.
    pub combines_pairs: bool,
}

impl Default for AssistantImport {
    fn default() -> Self {
        Self {
            destination: String::new(),
            by_date: false,
            combines_pairs: true,
        }
    }
}

impl AssistantImport {
    /// Where the user copies photos to, if they chose a folder. Source files always stay, also if the user has them
    /// deleted.
    pub fn destination(&self) -> Option<Destination> {
        let path = self.destination.trim();
        (!path.is_empty()).then(|| Destination {
            path: PathBuf::from(path),
            by_date: self.by_date,
            remove_source: false,
            eject_source: false,
            project_folder: None,
        })
    }

    /// Where photos of a project with a folder are copied to.
    pub fn project_destination(&self, project: &ProjectPlace) -> Destination {
        project.destination(self.by_date)
    }
}

impl AssistantSettings {
    /// Without a file, nothing was chosen yet. A damaged file is an error, because it could contain a choice.
    pub fn load(path: &Path) -> std::io::Result<Self> {
        let content = match std::fs::read_to_string(path) {
            Ok(content) => content,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e),
        };
        let mut settings: Self = serde_json::from_str(&content)?;
        settings.ai.update_names();
        Ok(settings)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_files() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings.json");
        let missing = AssistantSettings::load(&path).unwrap();
        assert!(missing.import.combines_pairs && missing.import.destination().is_none());

        let import = r#"{"destination": " /photos ", "by_date": true, "removes_source": true}"#;
        std::fs::write(&path, format!(r#"{{"other": 1, "import": {import}}}"#)).unwrap();
        let settings = AssistantSettings::load(&path).unwrap();
        let destination = settings.import.destination().unwrap();
        assert_eq!(destination.path, PathBuf::from("/photos"));
        assert!(destination.by_date && !destination.remove_source);

        std::fs::write(&path, "{").unwrap();
        assert!(AssistantSettings::load(&path).is_err());
    }
}
