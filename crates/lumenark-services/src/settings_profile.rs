//! Named sets of all settings of the app, which can be exchanged as files.

use std::fmt;
use std::path::Path;

use serde::de::DeserializeOwned;
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::error::ServiceError;
use crate::preset_store::{Preset, PresetStore};

/// Extension of files with a profile.
pub const PROFILE_EXTENSION: &str = "lumprofile";
const FORMAT: &str = "lumenark-settings-profile";
const VERSION: u32 = 1;

/// Settings that only make sense on one computer or user. Files do not contain them.
const LOCAL: [&str; 5] = [
    "backup",
    "screens",
    "collaboration",
    "language",
    "downloaded_models",
];

/// Which setting refers to a file or folder that is missing on this computer.
/// The app maps the stable [`MissingPathKind::key`] to a catalog message at its
/// boundary; the raw path stays raw and is never matched as English display text.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MissingPathKind {
    /// The color profile of the screen.
    ScreenProfile,
    /// The profile for soft proofing.
    SoftProofProfile,
    /// The color profile for exports.
    ExportColorProfile,
    /// The folder for exports.
    ExportFolder,
    /// The folder for imports.
    ImportFolder,
    /// The watched folder.
    WatchedFolder,
    /// The folder for photos of the watched folder.
    WatchedDestination,
    /// The folder for tethering.
    TetherFolder,
}

impl MissingPathKind {
    /// Stable, language-neutral key for app-boundary display mapping.
    pub fn key(&self) -> &'static str {
        match self {
            Self::ScreenProfile => "screen-profile",
            Self::SoftProofProfile => "soft-proof-profile",
            Self::ExportColorProfile => "export-color-profile",
            Self::ExportFolder => "export-folder",
            Self::ImportFolder => "import-folder",
            Self::WatchedFolder => "watched-folder",
            Self::WatchedDestination => "watched-destination",
            Self::TetherFolder => "tether-folder",
        }
    }

    /// The English label, used only for the byte-identical `Display` of
    /// [`MissingPathProblem`]. The app renders its own catalog message.
    pub fn label(&self) -> &'static str {
        match self {
            Self::ScreenProfile => "Color profile of the screen",
            Self::SoftProofProfile => "Profile for soft proofing",
            Self::ExportColorProfile => "Color profile for exports",
            Self::ExportFolder => "Folder for exports",
            Self::ImportFolder => "Folder for imports",
            Self::WatchedFolder => "Watched folder",
            Self::WatchedDestination => "Folder for photos of the watched folder",
            Self::TetherFolder => "Folder for tethering",
        }
    }
}

/// A setting that refers to a file or folder missing on this computer, so the
/// current value was kept instead. Carries the stable kind and the raw path.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingPathProblem {
    /// Which setting refers to the missing path.
    pub kind: MissingPathKind,
    /// The raw path from the profile file, never translated.
    pub path: String,
}

impl MissingPathProblem {
    /// Stable, language-neutral key for app-boundary display mapping.
    pub fn key(&self) -> &'static str {
        self.kind.key()
    }
}

impl fmt::Display for MissingPathProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.kind.label(), self.path)
    }
}

/// Where settings contain files or folders: the path, what to replace if it does not exist, and what
/// it is for.
const PATHS: [(&str, &str, MissingPathKind); 8] = [
    ("/screen/Profile", "/screen", MissingPathKind::ScreenProfile),
    (
        "/soft_proof/profile",
        "/soft_proof",
        MissingPathKind::SoftProofProfile,
    ),
    (
        "/export_color_space/profile",
        "/export_color_space",
        MissingPathKind::ExportColorProfile,
    ),
    (
        "/export_folder",
        "/export_folder",
        MissingPathKind::ExportFolder,
    ),
    (
        "/import/destination",
        "/import/destination",
        MissingPathKind::ImportFolder,
    ),
    (
        "/watch/folder",
        "/watch/folder",
        MissingPathKind::WatchedFolder,
    ),
    (
        "/watch/destination",
        "/watch/destination",
        MissingPathKind::WatchedDestination,
    ),
    (
        "/tether/folder",
        "/tether/folder",
        MissingPathKind::TetherFolder,
    ),
];

/// Everything the user can set up, under a name.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SettingsProfile {
    pub name: String,
    /// Whether the app starts with it.
    #[serde(default)]
    pub is_default: bool,
    /// The settings as JSON, so that those of other versions of the app are not lost.
    pub settings: Map<String, Value>,
}

impl Preset for SettingsProfile {
    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }
}

/// The content of a file.
#[derive(Serialize, Deserialize)]
struct ProfileFile {
    format: String,
    version: u32,
    name: String,
    settings: Map<String, Value>,
}

impl SettingsProfile {
    /// Save settings, except for those named in `without`.
    pub fn new(
        name: String,
        settings: &impl Serialize,
        without: &[&str],
    ) -> Result<Self, ServiceError> {
        let mut settings = to_map(settings)?;
        settings.retain(|key, _| !without.contains(&key.as_str()));
        Ok(Self {
            name,
            is_default: false,
            settings,
        })
    }

    /// Use the profile instead of `current`. What it does not contain stays. Also returns the names
    /// of settings that this version of the app cannot use.
    pub fn apply<T>(&self, current: &T) -> Result<(T, Vec<String>), ServiceError>
    where
        T: Serialize + DeserializeOwned,
    {
        let mut settings = to_map(current)?;
        let mut rejected = Vec::new();
        for (key, value) in &self.settings {
            let Some(before) = settings.get(key).cloned() else {
                rejected.push(key.clone());
                continue;
            };
            if before == *value {
                continue;
            }
            settings.insert(key.clone(), value.clone());
            // One value that cannot be read must not affect the others.
            if serde_json::from_value::<T>(Value::Object(settings.clone())).is_err() {
                settings.insert(key.clone(), before);
                rejected.push(key.clone());
            }
        }
        let settings = serde_json::from_value(Value::Object(settings));
        // The order must not depend on how serde_json stores its maps; a
        // dependency can turn on its `preserve_order` feature for everyone.
        rejected.sort();
        Ok((settings.map_err(invalid)?, rejected))
    }

    /// Whether these settings are the same as in the profile. `ignored` ones can differ.
    pub fn is_used_in<T>(&self, settings: &T, ignored: &[&str]) -> bool
    where
        T: Serialize + DeserializeOwned,
    {
        // Decimals in a file are not exactly the same before they are read as settings.
        let applied = self
            .apply(settings)
            .and_then(|(applied, _)| to_map(&applied));
        let (Ok(applied), Ok(settings)) = (applied, to_map(settings)) else {
            return false;
        };
        let is_same = |(key, value)| settings.get(key) == Some(value);
        applied
            .iter()
            .all(|entry| ignored.contains(&entry.0.as_str()) || is_same(entry))
    }

    /// Write it to a file for another computer.
    pub fn export(&self, path: &Path) -> Result<(), ServiceError> {
        let mut settings = self.settings.clone();
        remove_private(&mut settings);
        let file = ProfileFile {
            format: FORMAT.into(),
            version: VERSION,
            name: self.name.clone(),
            settings,
        };
        let content = serde_json::to_string_pretty(&file).map_err(invalid)?;
        Ok(std::fs::write(path, content)?)
    }

    /// Read a file. Where it refers to files and folders that do not exist here, the values of
    /// `current` are used, and the second result says which ones.
    pub fn import(
        path: &Path,
        current: &impl Serialize,
    ) -> Result<(Self, Vec<MissingPathProblem>), ServiceError> {
        let content = std::fs::read_to_string(path)?;
        let file: ProfileFile = serde_json::from_str(&content).map_err(invalid)?;
        if file.format != FORMAT {
            return Err(ServiceError::Profile("it is another kind of file".into()));
        }
        if file.version > VERSION {
            let problem = "it was created with a newer version of Lumenark";
            return Err(ServiceError::Profile(problem.into()));
        }
        let mut settings = file.settings;
        // Nobody can agree to something for the user of this computer.
        remove_private(&mut settings);
        let (settings, missing) = replace_missing_paths(settings, to_map(current)?);
        let name = match file.name.trim() {
            "" => "Imported",
            name => name,
        };
        let profile = Self {
            name: name.into(),
            is_default: false,
            settings,
        };
        Ok((profile, missing))
    }
}

/// Start with this profile, or with the last settings if it is `None`.
pub fn set_default_profile(profiles: &mut PresetStore<SettingsProfile>, name: Option<&str>) {
    for mut profile in profiles.presets().to_vec() {
        profile.is_default = Some(profile.name.as_str()) == name;
        profiles.upsert(profile);
    }
}

/// `name`, or with a number if another profile has it.
pub fn free_profile_name(profiles: &PresetStore<SettingsProfile>, name: &str) -> String {
    let numbered = (2..).map(|number| format!("{name} {number}"));
    std::iter::once(name.to_string())
        .chain(numbered)
        .find(|name| profiles.find(name).is_none())
        .unwrap_or_default()
}

fn invalid(e: serde_json::Error) -> ServiceError {
    ServiceError::Profile(e.to_string())
}

fn to_map(settings: &impl Serialize) -> Result<Map<String, Value>, ServiceError> {
    match serde_json::to_value(settings).map_err(invalid)? {
        Value::Object(settings) => Ok(settings),
        _ => Err(ServiceError::Profile("it contains no settings".into())),
    }
}

/// Remove what belongs to one user and computer: backups, the collaboration name and UI language, downloaded models,
/// references to API keys, and the permission to send photos to others.
fn remove_private(settings: &mut Map<String, Value>) {
    settings.retain(|key, _| !LOCAL.contains(&key.as_str()));
    let Some(Value::Object(ai)) = settings.get_mut("ai") else {
        return;
    };
    ai.remove("allowed_servers");
    ai.remove("servers_for_assistants");
    if let Some(Value::Object(providers)) = ai.get_mut("providers") {
        for provider in providers.values_mut().filter_map(Value::as_object_mut) {
            provider.remove("api_key_ref");
        }
    }
}

fn replace_missing_paths(
    settings: Map<String, Value>,
    current: Map<String, Value>,
) -> (Map<String, Value>, Vec<MissingPathProblem>) {
    let mut settings = Value::Object(settings);
    let current = Value::Object(current);
    let mut missing = Vec::new();
    for (path, replaced, kind) in PATHS {
        let Some(Value::String(path)) = settings.pointer(path) else {
            continue;
        };
        if path.trim().is_empty() || Path::new(path.trim()).exists() {
            continue;
        }
        missing.push(MissingPathProblem {
            kind,
            path: path.clone(),
        });
        if let Some(place) = settings.pointer_mut(replaced) {
            *place = current.pointer(replaced).cloned().unwrap_or_default();
        }
    }
    let Value::Object(settings) = settings else {
        return (Map::new(), missing);
    };
    (settings, missing)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
    #[serde(default)]
    struct Settings {
        theme: String,
        quality: u8,
        export_folder: Option<String>,
        import: Import,
        backup: String,
        ai: Value,
    }

    #[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
    #[serde(default)]
    struct Import {
        destination: String,
        by_date: bool,
    }

    impl Default for Settings {
        fn default() -> Self {
            Self {
                theme: "dark".into(),
                quality: 90,
                export_folder: None,
                import: Import::default(),
                backup: "here".into(),
                ai: json!({}),
            }
        }
    }

    fn profile(settings: Value) -> SettingsProfile {
        SettingsProfile::new("Test".into(), &settings, &[]).unwrap()
    }

    #[test]
    fn test_apply_keeps_what_the_profile_does_not_contain() {
        let current = Settings::default();
        let settings = json!({"theme": "light", "quality": "best", "newer": 1});
        let (applied, rejected) = profile(settings).apply(&current).unwrap();
        assert_eq!(rejected, ["newer", "quality"]);
        let expected = Settings {
            theme: "light".into(),
            ..current
        };
        assert_eq!(applied, expected);
    }

    #[test]
    fn test_whether_settings_changed() {
        let mut settings = Settings::default();
        let saved = SettingsProfile::new("A".into(), &settings, &["backup"]).unwrap();
        assert!(!saved.settings.contains_key("backup"));
        settings.backup = "there".into();
        assert!(saved.is_used_in(&settings, &[]));
        settings.quality = 50;
        assert!(!saved.is_used_in(&settings, &[]));
        assert!(saved.is_used_in(&settings, &["quality"]));
    }

    #[test]
    fn test_files_for_other_computers() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.lumprofile");
        let here = dir.path().to_string_lossy().into_owned();
        let providers = json!({"ollama": {"endpoint": "http://nas", "api_key_ref": "keychain:a"}});
        let settings = Settings {
            quality: 70,
            export_folder: Some("/does/not/exist".into()),
            import: Import {
                destination: here.clone(),
                by_date: true,
            },
            ai: json!({
                "allowed_servers": {"ollama": "http://nas"},
                "servers_for_assistants": {"ollama": "http://nas"},
                "providers": providers,
            }),
            ..Settings::default()
        };
        let saved = SettingsProfile::new("Studio".into(), &settings, &[]).unwrap();
        saved.export(&file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("keychain") && !text.contains("_servers"));
        assert!(!text.contains("servers_for_assistants"));

        let current = Settings {
            export_folder: Some("/mine".into()),
            backup: "there".into(),
            ..Settings::default()
        };
        // Also if somebody added it to the file.
        let allowing = text.replace(
            "\"providers\"",
            "\"allowed_servers\": {\"ollama\": \"http://nas\"}, \"providers\"",
        );
        std::fs::write(&file, allowing).unwrap();
        let (imported, missing) = SettingsProfile::import(&file, &current).unwrap();
        assert_eq!(
            missing,
            [MissingPathProblem {
                kind: MissingPathKind::ExportFolder,
                path: "/does/not/exist".into(),
            }]
        );
        assert_eq!(
            missing[0].to_string(),
            "Folder for exports: /does/not/exist"
        );
        assert_eq!(
            (imported.name.as_str(), imported.is_default),
            ("Studio", false)
        );
        let (applied, rejected) = imported.apply(&current).unwrap();
        assert!(rejected.is_empty());
        assert_eq!(applied.quality, 70);
        assert_eq!(applied.export_folder.as_deref(), Some("/mine"));
        assert_eq!(applied.import.destination, here);
        assert_eq!(applied.backup, "there");
        assert_eq!(
            applied.ai["providers"]["ollama"],
            json!({"endpoint": "http://nas"})
        );
        assert!(applied.ai.get("allowed_servers").is_none());
    }

    #[test]
    fn test_collaboration_identity_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.lumprofile");
        // Exporting removes the collaboration identity.
        let settings = json!({"theme": "dark", "collaboration": {"user_name": "Alice"}});
        let saved = profile(settings);
        assert!(saved.settings.contains_key("collaboration"));
        saved.export(&file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("collaboration"));
        assert!(!text.contains("Alice"));

        // Importing removes it too, even if somebody added it to the file.
        let content = format!(
            r#"{{"format": "{FORMAT}", "version": {VERSION}, "name": "A", "settings": {{"theme": "light", "collaboration": {{"user_name": "Mallory"}}}}}}"#
        );
        std::fs::write(&file, content).unwrap();
        let (imported, _) = SettingsProfile::import(&file, &Settings::default()).unwrap();
        assert!(!imported.settings.contains_key("collaboration"));
        assert_eq!(imported.settings.get("theme"), Some(&json!("light")));
    }

    #[test]
    fn test_language_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.lumprofile");
        // Exporting removes the local UI language.
        let saved = profile(json!({"theme": "dark", "language": {"explicit": "de"}}));
        assert!(saved.settings.contains_key("language"));
        saved.export(&file).unwrap();
        let text = std::fs::read_to_string(&file).unwrap();
        assert!(!text.contains("language"));

        // Importing removes it too, even if somebody added it to the file.
        let content = format!(
            r#"{{"format": "{FORMAT}", "version": {VERSION}, "name": "A", "settings": {{"theme": "light", "language": {{"explicit": "fr"}}}}}}"#
        );
        std::fs::write(&file, content).unwrap();
        let (imported, _) = SettingsProfile::import(&file, &Settings::default()).unwrap();
        assert!(!imported.settings.contains_key("language"));
        assert_eq!(imported.settings.get("theme"), Some(&json!("light")));
    }

    #[test]
    fn test_other_files_are_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("a.lumprofile");
        for content in [
            "",
            "[]",
            r#"{"format": "other", "version": 1, "name": "", "settings": {}}"#,
            r#"{"format": "lumenark-settings-profile", "version": 2, "name": "", "settings": {}}"#,
        ] {
            std::fs::write(&file, content).unwrap();
            let result = SettingsProfile::import(&file, &Settings::default());
            assert!(matches!(result, Err(ServiceError::Profile(_))), "{content}");
        }
    }

    #[test]
    fn missing_path_problem_display_is_byte_identical_to_previous_english() {
        let path = "/does/not/exist";
        let cases: Vec<(MissingPathKind, &str, String)> = vec![
            (
                MissingPathKind::ScreenProfile,
                "screen-profile",
                format!("Color profile of the screen: {path}"),
            ),
            (
                MissingPathKind::SoftProofProfile,
                "soft-proof-profile",
                format!("Profile for soft proofing: {path}"),
            ),
            (
                MissingPathKind::ExportColorProfile,
                "export-color-profile",
                format!("Color profile for exports: {path}"),
            ),
            (
                MissingPathKind::ExportFolder,
                "export-folder",
                format!("Folder for exports: {path}"),
            ),
            (
                MissingPathKind::ImportFolder,
                "import-folder",
                format!("Folder for imports: {path}"),
            ),
            (
                MissingPathKind::WatchedFolder,
                "watched-folder",
                format!("Watched folder: {path}"),
            ),
            (
                MissingPathKind::WatchedDestination,
                "watched-destination",
                format!("Folder for photos of the watched folder: {path}"),
            ),
            (
                MissingPathKind::TetherFolder,
                "tether-folder",
                format!("Folder for tethering: {path}"),
            ),
        ];
        for (kind, key, expected) in cases {
            let problem = MissingPathProblem {
                kind,
                path: path.into(),
            };
            assert_eq!(problem.key(), key);
            assert_eq!(problem.to_string(), expected, "key: {}", problem.key());
        }
    }

    #[test]
    fn test_only_one_default() {
        let dir = tempfile::tempdir().unwrap();
        let mut profiles = PresetStore::load(dir.path().join("profiles.json"));
        for name in ["A", "B"] {
            let name = free_profile_name(&profiles, name);
            profiles.upsert(SettingsProfile {
                name,
                ..profile(json!({}))
            });
        }
        assert_eq!(free_profile_name(&profiles, "A"), "A 2");
        let defaults = |profiles: &PresetStore<SettingsProfile>| {
            let defaults = profiles.presets().iter().filter(|p| p.is_default);
            defaults.map(|p| p.name.clone()).collect::<Vec<_>>()
        };
        set_default_profile(&mut profiles, Some("A"));
        set_default_profile(&mut profiles, Some("B"));
        assert_eq!(defaults(&profiles), ["B"]);
        set_default_profile(&mut profiles, None);
        assert!(defaults(&profiles).is_empty());
    }
}
