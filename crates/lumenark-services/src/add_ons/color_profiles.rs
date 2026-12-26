//! ICC files of the user in backups.
//!
//! Settings and presets only contain the paths of ICC files. A backup also contains the files, and
//! restoring it puts those that are missing into a folder of the app.

use std::collections::BTreeMap;
use std::path::Path;

use lumenark_catalog::ExtraFile;
use serde_json::Value;
use tracing::warn;

use crate::add_ons::{pack, unpack, write_whole};
use crate::error::ServiceError;

/// Start of the names in a backup. Then follow the hash of the content and the name of the file.
const FOLDER: &str = "color-profiles/";
/// Which path belongs to which file.
const INDEX: &str = "color-profiles.json";
const PACKED: &str = ".gz";
/// Those of printers have about 1 MB.
const MAX_SIZE: u64 = 64 << 20;

/// What was done with the ICC files of a backup.
#[derive(Debug, Default)]
pub(crate) struct RestoredProfiles {
    /// New paths for those that the settings contain.
    paths: BTreeMap<String, String>,
    pub added: usize,
    /// Names of those that are damaged, or that could not be written.
    pub failed: Vec<String>,
}

/// The ICC files that settings and presets refer to, for a backup.
pub(crate) fn collect(settings: &[ExtraFile]) -> Result<Vec<ExtraFile>, ServiceError> {
    let mut index = BTreeMap::new();
    let mut files: BTreeMap<String, ExtraFile> = BTreeMap::new();
    for file in settings {
        // Damaged settings are in the backup as they are.
        let Ok(mut content) = serde_json::from_slice::<Value>(&file.content) else {
            continue;
        };
        for_each_profile(&mut content, &mut |path| {
            if index.contains_key(path) {
                return;
            }
            let Some((name, content)) = read(Path::new(path)) else {
                return;
            };
            let name = format!("{FOLDER}{}/{name}{PACKED}", blake3::hash(&content).to_hex());
            match pack(&content) {
                Ok(content) => {
                    index.insert(path.clone(), name.clone());
                    files.insert(name.clone(), ExtraFile { name, content });
                }
                Err(e) => warn!(path, error = %e, "Failed to back up a color profile"),
            }
        });
    }
    let mut files: Vec<_> = files.into_values().collect();
    if !index.is_empty() {
        files.push(ExtraFile {
            name: INDEX.into(),
            content: serde_json::to_vec(&index).map_err(std::io::Error::from)?,
        });
    }
    Ok(files)
}

/// The name and content of an ICC file. `None` if there is none, so a backup never contains
/// anything else, whatever the settings say.
fn read(path: &Path) -> Option<(String, Vec<u8>)> {
    let name = path.file_name()?.to_str()?.to_string();
    let metadata = path.metadata().ok()?;
    if !path.is_absolute() || !metadata.is_file() || metadata.len() > MAX_SIZE {
        return None;
    }
    let content = std::fs::read(path)
        .inspect_err(
            |e| warn!(path = %path.display(), error = %e, "Failed to read a color profile"),
        )
        .ok()?;
    is_profile(&content).then_some((name, content))
}

/// Whether it has the signature of ICC files.
fn is_profile(content: &[u8]) -> bool {
    content.get(36..40) == Some(b"acsp")
}

/// Write the ICC files that are not on this computer to `folder`.
pub(crate) fn restore(files: &[ExtraFile], folder: &Path) -> RestoredProfiles {
    let mut restored = RestoredProfiles::default();
    let index = files.iter().find(|file| file.name == INDEX);
    let index = index.and_then(|file| {
        serde_json::from_slice::<BTreeMap<String, String>>(&file.content)
            .inspect_err(|e| warn!(error = %e, "The list of color profiles is damaged"))
            .ok()
    });
    for (path, name) in index.unwrap_or_default() {
        if Path::new(&path).exists() {
            continue;
        }
        let file = files.iter().find(|file| file.name == name);
        // Names on Windows and other systems have different separators.
        let short_name = path.rsplit(['/', '\\']).next().unwrap_or(&path);
        match file
            .ok_or(None)
            .and_then(|file| write(file, folder).map_err(Some))
        {
            Ok((new_path, is_new)) => {
                restored.added += usize::from(is_new);
                restored.paths.insert(path, new_path);
            }
            Err(e) => {
                warn!(path, error = ?e, "Failed to restore a color profile");
                restored.failed.push(short_name.to_string());
            }
        }
    }
    restored
}

/// Write a file of a backup unless it is there. Returns its path, and whether it is new.
fn write(file: &ExtraFile, folder: &Path) -> std::io::Result<(String, bool)> {
    let damaged = || std::io::Error::from(std::io::ErrorKind::InvalidData);
    let content = unpack(&file.content)?;
    let hash = blake3::hash(&content).to_hex();
    // The name is only used if it cannot lead to another folder.
    let name = file.name.strip_prefix(FOLDER).ok_or_else(damaged)?;
    let name = name.strip_prefix(hash.as_str()).ok_or_else(damaged)?;
    let name = name
        .strip_prefix('/')
        .and_then(|name| name.strip_suffix(PACKED));
    let name = name.ok_or_else(damaged)?;
    let is_safe = !name.starts_with('.') && !name.contains(['/', '\\', ':']);
    if !is_profile(&content) {
        return Err(damaged());
    }
    let name = if is_safe { name } else { "profile.icc" };
    let path = folder.join(hash.as_str()).join(name);
    let text = path.to_str().ok_or_else(damaged)?.to_string();
    let is_new = std::fs::read(&path).ok().as_ref() != Some(&content);
    if is_new {
        write_whole(&path, &content)?;
    }
    Ok((text, is_new))
}

impl RestoredProfiles {
    /// Settings that refer to the restored files.
    pub fn update(&self, settings: Value) -> Value {
        let mut settings = settings;
        for_each_profile(&mut settings, &mut |path| {
            if let Some(new) = self.paths.get(path) {
                path.clone_from(new);
            }
        });
        settings
    }

    /// Whether settings refer to any of them.
    pub fn are_used(&self) -> bool {
        !self.paths.is_empty()
    }
}

/// Call `f` for everything that looks like the path of an ICC file.
fn for_each_profile(value: &mut Value, f: &mut impl FnMut(&mut String)) {
    match value {
        Value::String(text) => {
            let extension = text.rsplit_once('.').map(|(_, extension)| extension);
            if extension.is_some_and(|e| ["icc", "icm"].iter().any(|i| e.eq_ignore_ascii_case(i))) {
                f(text);
            }
        }
        Value::Array(values) => values
            .iter_mut()
            .for_each(|value| for_each_profile(value, f)),
        Value::Object(values) => values
            .values_mut()
            .for_each(|value| for_each_profile(value, f)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn profile(text: &str) -> Vec<u8> {
        let mut content = vec![0; 128];
        content[36..40].copy_from_slice(b"acsp");
        content.extend(text.as_bytes());
        content
    }

    fn settings(value: &Value) -> ExtraFile {
        ExtraFile {
            name: "settings.json".into(),
            content: value.to_string().into_bytes(),
        }
    }

    #[test]
    fn test_only_missing_files_are_restored() {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| dir.path().join(name).to_str().unwrap().to_string();
        let (lab, stays, text) = (path("Lab.icc"), path("Stays.ICM"), path("secret.icc"));
        std::fs::write(&lab, profile("lab")).unwrap();
        std::fs::write(&stays, profile("stays")).unwrap();
        std::fs::write(&text, "not a profile").unwrap();
        let value = json!({
            "export": {"profile": lab}, "screen": {"Profile": stays}, "presets": [{"color": lab}],
            "other": [text, path("missing.icc"), "relative.icc", "text", 1],
        });
        let files = collect(&[settings(&value)]).unwrap();
        // The two files and the list.
        assert_eq!(files.len(), 3);

        std::fs::remove_file(&lab).unwrap();
        let folder = dir.path().join("restored");
        let restored = restore(&files, &folder);
        assert_eq!((restored.added, restored.failed.len()), (1, 0));
        let updated = restored.update(value.clone());
        let new = updated["export"]["profile"].as_str().unwrap();
        assert!(new.ends_with("Lab.icc") && Path::new(new).starts_with(&folder));
        assert_eq!(std::fs::read(new).unwrap(), profile("lab"));
        assert_eq!(updated["presets"][0]["color"], new);
        assert_eq!(updated["screen"], value["screen"]);
        assert_eq!(updated["other"], value["other"]);
        // A second time, everything is there.
        assert_eq!(restore(&files, &folder).added, 0);
    }

    #[test]
    fn test_damaged_backups_cannot_write_anywhere_else() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("a/b");
        let content = profile("x");
        let hash = blake3::hash(&content).to_hex();
        let names = [
            format!("{FOLDER}{hash}/../../../evil.icc{PACKED}"),
            format!("{FOLDER}{}/x.icc{PACKED}", blake3::hash(b"other").to_hex()),
        ];
        let mut files = names.clone().map(|name| ExtraFile {
            name,
            content: pack(&content).unwrap(),
        });
        files[1].content.truncate(30);
        let mut files = files.to_vec();
        let index = json!({"/1/A.icc": names[0], "C:\\2\\B.icc": names[1], "/3/C.icc": "none"});
        files.push(ExtraFile {
            name: INDEX.into(),
            content: index.to_string().into_bytes(),
        });
        let restored = restore(&files, &folder);
        assert_eq!(restored.failed, ["C.icc", "B.icc"]);
        assert_eq!(restored.added, 1);
        assert!(folder.join(hash.as_str()).join("profile.icc").exists());
        assert!(!dir.path().join("evil.icc").exists());
    }
}
