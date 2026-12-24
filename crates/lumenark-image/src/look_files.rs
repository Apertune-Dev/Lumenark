//! Imported camera profiles and color tables, found by the hash of their content.
//!
//! They are the same for the whole process, like the effects of plugins, because photos are
//! rendered in many places. Each file is read when it is needed for the first time.

use std::collections::BTreeMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, PoisonError, RwLock};

use flashraw::CameraProfile as ProfileData;

use crate::color_table::ColorTable;

/// Files are smaller. More is a mistake, and would only take a long time to read.
const HIGHEST_LENGTH: u64 = 64 << 20;

/// The content of a file.
#[derive(Debug, Clone)]
pub enum LookFile {
    /// A camera profile (`.dcp`).
    Profile(Arc<ProfileData>),
    /// A table of colors (`.cube`), and its title.
    Table(Arc<ColorTable>, Option<String>),
}

impl LookFile {
    /// Read a file, and check whether it can be used.
    pub fn read(path: &Path) -> Result<Self, String> {
        let metadata = std::fs::metadata(path).map_err(|e| match e.kind() {
            ErrorKind::NotFound => "its file is missing. Import it again".to_string(),
            _ => e.to_string(),
        })?;
        if metadata.len() > HIGHEST_LENGTH {
            return Err("it is too large".into());
        }
        let content = std::fs::read(path).map_err(|e| e.to_string())?;
        if content.starts_with(b"IIRC") {
            let profile = ProfileData::from_dcp(&content).map_err(|e| e.to_string())?;
            return Ok(Self::Profile(Arc::new(profile)));
        }
        let (table, title) = ColorTable::parse(&String::from_utf8_lossy(&content))?;
        Ok(Self::Table(Arc::new(table), title))
    }

    /// The name that the author gave it.
    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Profile(profile) => profile.name.as_deref(),
            Self::Table(_, title) => title.as_deref(),
        }
    }

    /// The camera that a profile is for.
    pub fn camera(&self) -> Option<&str> {
        match self {
            Self::Profile(profile) => profile.unique_camera_model.as_deref(),
            Self::Table(..) => None,
        }
    }
}

struct Known {
    path: PathBuf,
    content: OnceLock<Result<LookFile, String>>,
}

static FILES: RwLock<BTreeMap<String, Arc<Known>>> = RwLock::new(BTreeMap::new());

/// Use exactly these files from now on, given with their hashes.
pub fn set_look_files(files: impl IntoIterator<Item = (String, PathBuf)>) {
    let mut known = FILES.write().unwrap_or_else(PoisonError::into_inner);
    *known = files
        .into_iter()
        .map(|(hash, path)| {
            let readable = known
                .get(&hash)
                .filter(|file| file.path == path && file.content.get().is_none_or(Result::is_ok));
            let file = readable.cloned().unwrap_or_else(|| {
                let content = OnceLock::new();
                Arc::new(Known { path, content })
            });
            (hash, file)
        })
        .collect();
}

/// Why photos are shown without a file. `None` if it works.
pub fn look_file_problem(hash: &str) -> Option<String> {
    find(hash).err()
}

fn find(hash: &str) -> Result<LookFile, String> {
    let file = {
        let files = FILES.read().unwrap_or_else(PoisonError::into_inner);
        files.get(hash).cloned()
    };
    let file = file.ok_or("its file was not imported on this computer")?;
    file.content
        .get_or_init(|| LookFile::read(&file.path))
        .clone()
}

pub(crate) fn profile(hash: &str) -> Result<Arc<ProfileData>, String> {
    match find(hash)? {
        LookFile::Profile(profile) => Ok(profile),
        LookFile::Table(..) => Err("its file is not a camera profile".into()),
    }
}

pub(crate) fn table(hash: &str) -> Result<Arc<ColorTable>, String> {
    match find(hash)? {
        LookFile::Table(table, _) => Ok(table),
        LookFile::Profile(_) => Err("its file is not a color table".into()),
    }
}
