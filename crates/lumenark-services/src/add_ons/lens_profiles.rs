//! Import, persistence, and backup of user-supplied Lensfun XML profiles.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use flate2::read::MultiGzDecoder;
use lumenark_image::{LensDatabase, LensImportReport};
use tempfile::NamedTempFile;
use tracing::warn;

use crate::add_ons::{AddOnFailure, Files, RestoredAddOns};
use crate::error::ServiceError;

/// Largest source file accepted from a file picker.
pub const MAX_INPUT_BYTES: u64 = 16 << 20;
/// Largest decoded XML document accepted from any source.
pub const MAX_XML_BYTES: u64 = 64 << 20;
/// Largest number of stored files in one lens-profile library.
pub const MAX_LIBRARY_FILES: usize = 1024;
/// Largest total decoded XML in one lens-profile library, including backup restores.
pub const MAX_LIBRARY_XML_BYTES: u64 = 256 << 20;

/// A completely validated import, ready to persist and publish.
pub struct CheckedLensProfiles {
    xml: Vec<u8>,
    database: LensDatabase,
    hash: String,
}

impl CheckedLensProfiles {
    /// Read and validate one plain or gzip-compressed XML file.
    pub fn read(path: PathBuf) -> Result<Self, ServiceError> {
        Self::read_with_limit(path, MAX_INPUT_BYTES)
    }

    fn read_with_limit(path: PathBuf, input_limit: u64) -> Result<Self, ServiceError> {
        let name = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .into_owned();
        let xml = read_xml(&path, input_limit).map_err(|problem| file_problem(&name, problem))?;
        Self::from_xml(xml).map_err(|problem| file_problem(&name, problem))
    }

    fn from_xml(xml: Vec<u8>) -> Result<Self, String> {
        if xml.len() as u64 > MAX_XML_BYTES {
            return Err(format!("decoded XML exceeds {MAX_XML_BYTES} bytes"));
        }
        let text = String::from_utf8(xml).map_err(|e| format!("XML is not UTF-8: {e}"))?;
        let database = LensDatabase::parse_import(&text).map_err(|e| e.to_string())?;
        let hash = blake3::hash(text.as_bytes()).to_hex().to_string();
        Ok(Self {
            xml: text.into_bytes(),
            database,
            hash,
        })
    }
}

fn file_problem(name: &str, problem: impl Into<String>) -> ServiceError {
    ServiceError::LensProfileFile {
        name: name.to_string(),
        problem: problem.into(),
    }
}

fn read_xml(path: &Path, input_limit: u64) -> Result<Vec<u8>, String> {
    let file = File::open(path).map_err(|e| e.to_string())?;
    let mut input = Vec::new();
    file.take(input_limit + 1)
        .read_to_end(&mut input)
        .map_err(|e| e.to_string())?;
    if input.len() as u64 > input_limit {
        return Err(format!("input exceeds {input_limit} bytes"));
    }
    let is_gzip = path
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("gz"))
        || input.starts_with(&[0x1f, 0x8b]);
    if !is_gzip {
        return Ok(input);
    }
    let mut decoded = Vec::new();
    MultiGzDecoder::new(input.as_slice())
        .take(MAX_XML_BYTES + 1)
        .read_to_end(&mut decoded)
        .map_err(|e| format!("invalid gzip XML: {e}"))?;
    if decoded.len() as u64 > MAX_XML_BYTES {
        return Err(format!("decoded XML exceeds {MAX_XML_BYTES} bytes"));
    }
    Ok(decoded)
}

/// What happened to one imported file.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct LensProfileImportReport {
    pub added: usize,
    pub renamed: Vec<(String, String)>,
    pub already_present: bool,
}

impl From<LensImportReport> for LensProfileImportReport {
    fn from(report: LensImportReport) -> Self {
        Self {
            added: report.added,
            renamed: report.renamed,
            already_present: false,
        }
    }
}

/// The validated XML files in one user-data folder.
#[derive(Default)]
pub struct LensProfileLibrary {
    folder: PathBuf,
    /// Content hash and every sequence path containing those exact XML bytes.
    files: BTreeMap<String, Vec<PathBuf>>,
    /// Decoded bytes in all stored documents, including identical content under another name.
    xml_bytes: u64,
    /// False when the folder could not be read completely, so a reload keeps the old library.
    readable: bool,
}

impl LensProfileLibrary {
    /// Load a complete stored library, or leave the process-wide collection unchanged.
    pub fn load(folder: PathBuf) -> Self {
        let mut library = Self {
            folder,
            files: BTreeMap::new(),
            xml_bytes: 0,
            readable: false,
        };
        let paths = match library_paths(&library.folder) {
            Ok(paths) => paths,
            Err(e) => {
                warn!(folder = %library.folder.display(), error = %e, "Cannot list lens profiles");
                return library;
            }
        };
        let mut imports = Vec::new();
        for path in paths {
            let (hash, xml, database) = match read_stored(path.clone()) {
                Ok(profile) => profile,
                Err(e) => {
                    warn!(path = %path.display(), error = %e, "Cannot load lens profile");
                    return library;
                }
            };
            let total = library.xml_bytes.saturating_add(xml.len() as u64);
            if total > MAX_LIBRARY_XML_BYTES {
                warn!(folder = %library.folder.display(), "Lens profile library is too large");
                return library;
            }
            library.xml_bytes = total;
            let is_new_content = !library.files.contains_key(&hash);
            library.files.entry(hash).or_default().push(path);
            if is_new_content {
                imports.push(database);
            }
        }
        library.readable = true;
        LensDatabase::shared_mut().replace_imports(imports);
        library
    }

    /// Read transient state again. Returns false and keeps the old state after any damage.
    pub fn reload(&mut self, folder: PathBuf) -> bool {
        let loaded = Self::load(folder);
        if loaded.readable {
            *self = loaded;
            true
        } else {
            false
        }
    }

    /// Persist and publish one checked file. Identical decoded XML is idempotent.
    pub fn add(
        &mut self,
        checked: CheckedLensProfiles,
    ) -> Result<LensProfileImportReport, ServiceError> {
        let CheckedLensProfiles {
            xml,
            database,
            hash,
        } = checked;
        if !self.readable {
            return Err(ServiceError::InvalidParameter(
                "The lens profile library is damaged and must be repaired before importing".into(),
            ));
        }
        if let Some(paths) = self.files.get(&hash).cloned() {
            // Recreate every missing sequence without publishing identical content twice.
            repair_stored(&paths, &xml)?;
            return Ok(LensProfileImportReport {
                already_present: true,
                ..LensProfileImportReport::default()
            });
        }
        let xml_bytes = xml.len() as u64;
        let path_count = library_paths(&self.folder)?.len();
        if path_count >= MAX_LIBRARY_FILES
            || self.xml_bytes.saturating_add(xml_bytes) > MAX_LIBRARY_XML_BYTES
        {
            return Err(ServiceError::LensProfileLibraryFull);
        }
        std::fs::create_dir_all(&self.folder)?;
        let sequence = path_count as u64 + 1;
        let target = self.folder.join(format!("{sequence:08}-{hash}.xml"));
        if !write_new(&target, &xml)? {
            return Err(ServiceError::DestinationExists(target));
        }
        let report = LensDatabase::shared_mut().add_import(database);
        self.files.insert(hash, vec![target]);
        self.xml_bytes = self.xml_bytes.saturating_add(xml_bytes);
        Ok(report.into())
    }

    /// A complete, valid stored library for an add-on backup. The returned bytes are the exact
    /// validated snapshot, so a later external change cannot alter what the backup packs.
    pub(crate) fn stored_files(folder: &Path) -> std::io::Result<Vec<(String, Vec<u8>)>> {
        let mut stored = Vec::new();
        let mut total = 0u64;
        for path in library_paths(folder)? {
            let (_, xml, _) = read_stored(path.clone()).map_err(|e| invalid_data(e.to_string()))?;
            total = total.saturating_add(xml.len() as u64);
            if total > MAX_LIBRARY_XML_BYTES {
                return Err(ErrorKind::FileTooLarge.into());
            }
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .ok_or_else(|| invalid_data("invalid lens profile filename"))?;
            stored.push((name.to_string(), xml));
        }
        Ok(stored)
    }

    /// Restore validated files without replacing existing ones, then publish the folder again.
    pub(crate) fn restore(&mut self, files: Files, report: &mut RestoredAddOns) {
        let mut state = RestoreState::new(self);
        for (name, content) in files {
            state.restore_one(&self.folder, name, content, report);
        }
        state.finish(self, report);
    }
}

/// Mutable bookkeeping for one restore. The library itself changes only after a successful reload.
struct RestoreState {
    xml_bytes: u64,
    file_count: usize,
    written: Vec<PathBuf>,
}

impl RestoreState {
    fn new(library: &LensProfileLibrary) -> Self {
        Self {
            xml_bytes: library.xml_bytes,
            file_count: library_paths(&library.folder)
                .map(|paths| paths.len())
                .unwrap_or(0),
            written: Vec::new(),
        }
    }

    fn restore_one(
        &mut self,
        folder: &Path,
        name: String,
        content: Vec<u8>,
        report: &mut RestoredAddOns,
    ) {
        let checked = match validate_restore(&name, content) {
            Ok(checked) => checked,
            Err(problem) => {
                warn!(name, %problem, "Cannot restore lens profile");
                report.failed.push(AddOnFailure::Raw(name));
                return;
            }
        };
        match self.write_restored(folder, &name, &checked) {
            Ok(true) => report.added += 1,
            Ok(false) => {}
            Err(e) => {
                warn!(name, error = %e, "Cannot restore lens profile");
                report.failed.push(AddOnFailure::Raw(name));
            }
        }
    }

    /// Write one exact sequence name, returning false when identical content was already there.
    fn write_restored(
        &mut self,
        folder: &Path,
        name: &str,
        checked: &CheckedLensProfiles,
    ) -> Result<bool, ServiceError> {
        // Different sequence files may contain identical XML. Keeping every name preserves
        // contiguous sequences and the order used for conflict names.
        let target = folder.join(name);
        if stored_file_matches(&target, &checked.xml)? {
            return Ok(false);
        }
        let size = checked.xml.len() as u64;
        if self.file_count >= MAX_LIBRARY_FILES
            || self.xml_bytes.saturating_add(size) > MAX_LIBRARY_XML_BYTES
        {
            return Err(ServiceError::LensProfileLibraryFull);
        }
        if !write_new(&target, &checked.xml)? {
            return Err(ServiceError::DestinationExists(target));
        }
        self.xml_bytes = self.xml_bytes.saturating_add(size);
        self.file_count += 1;
        self.written.push(target);
        Ok(true)
    }

    fn finish(self, library: &mut LensProfileLibrary, report: &mut RestoredAddOns) {
        if library.reload(library.folder.clone()) {
            return;
        }
        // A partial or gapped restore must not renumber the previously working library.
        for path in self.written {
            match std::fs::remove_file(&path) {
                Ok(()) => report.added = report.added.saturating_sub(1),
                Err(e) if e.kind() == ErrorKind::NotFound => {
                    report.added = report.added.saturating_sub(1);
                }
                Err(e) => warn!(path = %path.display(), error = %e, "Cannot clean up lens profile"),
            }
        }
        report
            .failed
            .push(AddOnFailure::Raw("lens-profiles".into()));
    }
}

/// Validate one backup entry before any filesystem change.
fn validate_restore(name: &str, content: Vec<u8>) -> Result<CheckedLensProfiles, String> {
    let Some((_, expected_hash)) = stored_name(name) else {
        return Err("invalid stored filename".into());
    };
    let checked = CheckedLensProfiles::from_xml(content)?;
    if checked.hash.as_str() != expected_hash {
        return Err("content does not match the backup filename".into());
    }
    Ok(checked)
}

/// Read one stored file and verify its filename hash as well as its XML.
fn read_stored(path: PathBuf) -> Result<(String, Vec<u8>, LensDatabase), ServiceError> {
    let expected_hash = path_stored_name(&path)
        .map(|(_, hash)| hash)
        .ok_or_else(|| file_problem(&path.display().to_string(), "invalid filename"))?;
    let checked = CheckedLensProfiles::read_with_limit(path.clone(), MAX_XML_BYTES)?;
    let CheckedLensProfiles {
        xml,
        hash,
        database,
    } = checked;
    if hash.as_str() != expected_hash {
        return Err(file_problem(
            &path.display().to_string(),
            "content does not match the filename hash",
        ));
    }
    Ok((hash, xml, database))
}

/// Whether an existing file is identical to the validated bytes. Missing files return false.
/// At most one byte more than expected is read, so external growth cannot bypass memory limits.
fn stored_file_matches(path: &Path, xml: &[u8]) -> Result<bool, ServiceError> {
    let file = match File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e.into()),
    };
    let mut existing = Vec::new();
    file.take(xml.len() as u64 + 1)
        .read_to_end(&mut existing)
        .map_err(|e| file_problem(&path.display().to_string(), e.to_string()))?;
    if existing == xml {
        Ok(true)
    } else {
        Err(file_problem(
            &path.display().to_string(),
            "the stored file changed externally",
        ))
    }
}

/// Recreate every missing path for identical content. Preflight all existing files first, and
/// remove files created by this call if a later write fails.
fn repair_stored(paths: &[PathBuf], xml: &[u8]) -> Result<(), ServiceError> {
    let matches = paths
        .iter()
        .map(|path| stored_file_matches(path, xml))
        .collect::<Result<Vec<_>, _>>()?;
    let mut written = Vec::new();
    let result: Result<(), ServiceError> = (|| {
        for (path, matches) in paths.iter().zip(matches) {
            if matches {
                continue;
            }
            if !write_new(path, xml)? {
                return Err(ServiceError::DestinationExists(path.clone()));
            }
            written.push(path.clone());
        }
        Ok(())
    })();
    if result.is_err() {
        for path in written {
            let _ = std::fs::remove_file(path);
        }
    }
    result
}

fn invalid_data(message: impl Into<String>) -> std::io::Error {
    std::io::Error::new(ErrorKind::InvalidData, message.into())
}

fn xml_paths(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    xml_paths_limited(folder, MAX_LIBRARY_FILES)
}

fn xml_paths_limited(folder: &Path, limit: usize) -> std::io::Result<Vec<PathBuf>> {
    let entries = match std::fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e),
    };
    let mut paths = Vec::new();
    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        let is_xml = path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("xml"));
        if entry.file_type()?.is_file() && is_xml {
            // Reject during traversal, before an excessive directory can be buffered and sorted.
            if paths.len() >= limit {
                return Err(ErrorKind::FileTooLarge.into());
            }
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

/// Stored sequences start at one and have no gaps, so deleting a file cannot renumber the rest.
fn library_paths(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let paths = xml_paths(folder)?;
    if paths.len() > MAX_LIBRARY_FILES {
        return Err(ErrorKind::FileTooLarge.into());
    }
    for (index, path) in paths.iter().enumerate() {
        let expected = index as u64 + 1;
        if !path_stored_name(path).is_some_and(|(sequence, _)| sequence == expected) {
            return Err(invalid_data("lens profile sequences are not contiguous"));
        }
    }
    Ok(paths)
}

/// Parse the generated `<sequence>-<hash>.xml` name and reject paths or other files.
fn stored_name(name: &str) -> Option<(u64, &str)> {
    let (sequence, rest) = name.split_once('-')?;
    let hash = rest.strip_suffix(".xml")?;
    let valid_sequence = sequence.len() == 8 && sequence.bytes().all(|b| b.is_ascii_digit());
    let valid_hash = hash.len() == 64
        && hash
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b));
    if !valid_sequence || !valid_hash || name.contains(['/', '\\', ':']) {
        return None;
    }
    Some((sequence.parse().ok()?, hash))
}

fn path_stored_name(path: &Path) -> Option<(u64, &str)> {
    stored_name(path.file_name()?.to_str()?)
}

/// Write through a temporary file without replacing an existing destination.
/// Crash durability beyond that depends on the host filesystem.
fn write_new(path: &Path, content: &[u8]) -> std::io::Result<bool> {
    if let Some(folder) = path.parent() {
        std::fs::create_dir_all(folder)?;
    }
    let mut temporary = NamedTempFile::new_in(path.parent().unwrap_or_else(|| Path::new(".")))?;
    temporary.write_all(content)?;
    temporary.as_file().sync_all()?;
    match temporary.persist_noclobber(path) {
        Ok(_) => Ok(true),
        Err(e) if e.error.kind() == ErrorKind::AlreadyExists => Ok(false),
        Err(e) => Err(e.error),
    }
}

#[cfg(test)]
mod tests;
