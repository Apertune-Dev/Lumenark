//! Copies of catalogs, and replacing a catalog with a copy.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime};

use rusqlite::backup::{Backup, StepResult};
use rusqlite::{Connection, OpenFlags, params};
use tracing::{info, warn};

use crate::error::CatalogError;
use crate::schema;

/// Read a whole catalog file to find out whether it is intact, and not from a newer version of
/// the app. Returns the number of images.
pub fn check_catalog(path: &Path) -> Result<usize, CatalogError> {
    let conn = open_existing(path)?;
    let result: String = conn.query_row("PRAGMA quick_check(1)", [], |row| row.get(0))?;
    if result != "ok" {
        return Err(CatalogError::Damaged(result));
    }
    count_images(&conn)
}

/// Whether opening a catalog changes its format or that of edits saved from then on, so that older
/// versions of the app cannot open it or these edits any more. This does not change it.
pub fn needs_update(path: &Path) -> Result<bool, CatalogError> {
    let conn = open_existing(path)?;
    Ok(schema::is_outdated(&conn)? || schema::has_older_edit_format(&conn)?)
}

/// The number of images in a catalog file. This is fast, and finds hardly any damage.
pub fn image_count(path: &Path) -> Result<usize, CatalogError> {
    count_images(&open_existing(path)?)
}

/// Whether an existing catalog can be read, also by a newer version of the app. Fails if this
/// is not known, for example because something else uses it.
pub fn is_intact(path: &Path) -> Result<bool, CatalogError> {
    match check_catalog(path) {
        // This is found last.
        Ok(_) | Err(CatalogError::UnsupportedVersion { .. }) => Ok(true),
        Err(e) if e.is_no_access() => Err(e),
        Err(_) => Ok(false),
    }
}

fn count_images(conn: &Connection) -> Result<usize, CatalogError> {
    schema::check_supported(conn)?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM images", [], |row| row.get(0))?;
    Ok(count as usize)
}

/// A small file of the app that is stored in a backup, next to the content of the catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExtraFile {
    pub name: String,
    pub content: Vec<u8>,
}

/// The files that [`copy_catalog`] stored in a backup. Older backups have none.
pub fn extra_files(backup: &Path) -> Result<Vec<ExtraFile>, CatalogError> {
    let conn = open_existing(backup)?;
    if !conn.table_exists(None, "extra_files")? {
        return Ok(Vec::new());
    }
    let mut statement = conn.prepare("SELECT name, content FROM extra_files")?;
    let files = statement.query_map([], |row| {
        Ok(ExtraFile {
            name: row.get(0)?,
            content: row.get(1)?,
        })
    })?;
    Ok(files.collect::<Result<_, _>>()?)
}

/// Store files in a copy, in place of those that it has.
fn set_extra_files(copy: &Path, files: &[ExtraFile]) -> Result<(), CatalogError> {
    let mut conn = open_existing(copy)?;
    let transaction = conn.transaction()?;
    // This is not part of the schema, because only backups have it.
    transaction.execute_batch(
        "DROP TABLE IF EXISTS extra_files;
         CREATE TABLE extra_files (name TEXT PRIMARY KEY, content BLOB NOT NULL);",
    )?;
    for file in files {
        transaction.execute(
            "INSERT INTO extra_files (name, content) VALUES (?1, ?2)",
            params![file.name, file.content],
        )?;
    }
    transaction.commit()?;
    Ok(())
}

/// Remove the files from a catalog that was restored. They would only become outdated.
fn remove_extra_files(catalog: &Path) {
    let result = open_existing(catalog)
        .and_then(|conn| Ok(conn.execute_batch("DROP TABLE IF EXISTS extra_files")?));
    if let Err(e) = result {
        warn!(error = %e, "Failed to clean up the restored catalog");
    }
}

/// Copy a catalog that can be in use, and store `files` in the copy. The target appears only
/// when it is complete, and replaces a file with that name.
pub fn copy_catalog(from: &Path, to: &Path, files: &[ExtraFile]) -> Result<(), CatalogError> {
    if let Some(parent) = to.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let partial = to.with_extension("partial");
    remove_if_exists(&partial)?;

    let copy = || {
        let source = open_existing(from)?;
        // Otherwise, this happens when the app ends, and looks like a change after the copy.
        // The copy is complete without it.
        if let Err(e) = source.query_row("PRAGMA wal_checkpoint(PASSIVE)", [], |_| Ok(())) {
            warn!(error = %e, "Failed to move changes from the log to the catalog");
        }
        source.execute("VACUUM INTO ?1", params![partial.to_string_lossy()])?;
        if !files.is_empty() {
            set_extra_files(&partial, files)?;
        }
        store_safely(&partial, to)
    };
    copy().inspect_err(|_| {
        // Nobody could use it, and it can be large.
        let _ = std::fs::remove_file(&partial);
    })
}

/// Replace the content of a catalog with that of `backup`, completely or not at all. Other
/// connections to the catalog see the new content.
///
/// A damaged catalog is moved aside instead. Returns where it is then.
pub fn replace_catalog(path: &Path, backup: &Path) -> Result<Option<PathBuf>, CatalogError> {
    check_catalog(backup)?;
    if path.exists() && is_intact(path)? {
        overwrite(path, backup)?;
        remove_extra_files(path);
        info!(path = %path.display(), from = %backup.display(), "Restored catalog");
        return Ok(None);
    }
    replace_damaged(path, backup)
}

/// Move a damaged catalog aside, if there is one, and put a copy of another one in its place.
/// Returns where the damaged one is then.
pub fn replace_damaged(path: &Path, with: &Path) -> Result<Option<PathBuf>, CatalogError> {
    check_catalog(with)?;
    let moved = move_aside(path)?;
    let partial = path.with_extension("partial");
    let result = std::fs::copy(with, &partial)
        .map_err(CatalogError::from)
        .and_then(|_| store_safely(&partial, path));
    if let Err(e) = result {
        let _ = std::fs::remove_file(&partial);
        // Without a file, the next start would create an empty catalog.
        if let Some(moved) = &moved {
            rename_with_logs(moved, path)?;
        }
        return Err(e);
    }
    remove_extra_files(path);
    info!(path = %path.display(), from = %with.display(), "Replaced damaged catalog");
    Ok(moved)
}

/// How long to wait while something else uses a catalog.
const TIMEOUT: Duration = Duration::from_secs(10);

/// Even reading can need to write first, to undo a change that a crash interrupted. SQLite opens
/// files that cannot be changed for reading only.
pub(crate) fn open_existing(path: &Path) -> Result<Connection, CatalogError> {
    if !path.exists() {
        return Err(CatalogError::NotFound(path.display().to_string()));
    }
    let conn = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_WRITE)?;
    conn.busy_timeout(TIMEOUT)?;
    Ok(conn)
}

/// Copy all pages in a single transaction.
fn overwrite(path: &Path, backup: &Path) -> Result<(), CatalogError> {
    let source = open_existing(backup)?;
    let mut target = open_existing(path)?;
    let start = Instant::now();
    // Dropping it early undoes everything.
    let copy = Backup::new(&source, &mut target)?;
    loop {
        match copy.step(-1)? {
            StepResult::Done => return Ok(()),
            StepResult::Busy | StepResult::Locked if start.elapsed() > TIMEOUT => {
                return Err(CatalogError::InUse);
            }
            _ => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

/// What SQLite adds to the name of a catalog for the files with changes that are not in it yet
/// (ADR-059).
pub(crate) const LOGS: [&str; 2] = ["-journal", "-wal"];

pub(crate) fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    PathBuf::from(name)
}

/// When the content of a catalog was changed last.
pub fn last_change(path: &Path) -> std::io::Result<SystemTime> {
    let changed = path.metadata()?.modified()?;
    // Changes are there first. It is empty after opening a catalog.
    let log = with_suffix(path, "-wal").metadata();
    let log = log.ok().filter(|log| log.len() > 0);
    let log = log.and_then(|log| log.modified().ok());
    Ok(log.map_or(changed, |log| log.max(changed)))
}

/// Rename a damaged catalog, if there is one, and what belongs to it. Returns its new name.
fn move_aside(path: &Path) -> Result<Option<PathBuf>, CatalogError> {
    let numbered = |number: u32| path.with_extension(format!("damaged-{number}"));
    let mut number = 1;
    while numbered(number).exists() {
        number += 1;
    }
    let target = numbered(number);
    let exists = path.exists();
    rename_with_logs(path, &target)?;
    Ok(exists.then_some(target))
}

/// Rename a catalog that nothing uses. Its logs must follow, or SQLite would apply them to the
/// file that takes its place.
fn rename_with_logs(from: &Path, to: &Path) -> std::io::Result<()> {
    for suffix in LOGS {
        let log = with_suffix(from, suffix);
        if log.exists() {
            std::fs::rename(log, with_suffix(to, suffix))?;
        }
    }
    // Only an index of the log, which SQLite creates again.
    remove_if_exists(&with_suffix(from, "-shm"))?;
    if from.exists() {
        std::fs::rename(from, to)?;
    }
    Ok(())
}

/// Give a complete file its name, after it has reached the disk.
fn store_safely(partial: &Path, to: &Path) -> Result<(), CatalogError> {
    // Windows allows this only for files opened for writing.
    std::fs::File::options()
        .write(true)
        .open(partial)?
        .sync_all()?;
    std::fs::rename(partial, to)?;
    Ok(())
}

pub(crate) fn remove_if_exists(path: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{EditGraph, ImageFormat, ImageRef};

    use super::*;
    use crate::Catalog;

    fn add_photo(catalog: &Catalog, name: &str) {
        let path = PathBuf::from(format!("/photos/{name}"));
        let image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, name.into());
        catalog.insert_image(&image).unwrap();
    }

    fn names(catalog: &Catalog) -> Vec<String> {
        let mut names: Vec<_> = catalog.list_images().unwrap();
        names.sort_by(|a, b| a.filename.cmp(&b.filename));
        names.into_iter().map(|image| image.filename).collect()
    }

    #[test]
    fn test_copy_and_replace_while_open() {
        let dir = tempfile::tempdir().unwrap();
        let [path, backup] = ["a.lumcat", "backups/b.lumcat"].map(|name| dir.path().join(name));
        let catalog = Catalog::create(&path).unwrap();
        add_photo(&catalog, "first");
        let files = [("a.json", "1"), ("b.json", "2")].map(|(name, content)| ExtraFile {
            name: name.into(),
            content: content.into(),
        });
        copy_catalog(&path, &backup, &files).unwrap();
        assert_eq!(check_catalog(&backup).unwrap(), 1);
        assert_eq!(extra_files(&backup).unwrap(), files);
        assert_eq!(extra_files(&path).unwrap(), []);

        add_photo(&catalog, "second");
        assert_eq!(replace_catalog(&path, &backup).unwrap(), None);
        assert_eq!(extra_files(&path).unwrap(), []);
        // The same connection sees the old content again, and can change it.
        assert_eq!(names(&catalog), ["first"]);
        add_photo(&catalog, "third");
        assert_eq!(names(&Catalog::open(&path).unwrap()), ["first", "third"]);
        assert_eq!(check_catalog(&backup).unwrap(), 1);
    }

    /// Make it look as if a version of the app with this format of edits had used it last.
    fn set_edit_format(path: &Path, version: u32) {
        let conn = Connection::open(path).unwrap();
        conn.pragma_update(None, "user_version", version).unwrap();
    }

    #[test]
    fn test_newer_format_of_edits_is_an_update_once() {
        let dir = tempfile::tempdir().unwrap();
        let [path, backup] = ["a.lumcat", "b.lumcat"].map(|name| dir.path().join(name));
        add_photo(&Catalog::create(&path).unwrap(), "first");
        assert!(!needs_update(&path).unwrap(), "a new catalog");

        // Catalogs from before this was stored have 0.
        for older in [0, EditGraph::CURRENT_VERSION - 1] {
            set_edit_format(&path, older);
            assert!(needs_update(&path).unwrap());
            // Copying does not change either of them.
            copy_catalog(&path, &backup, &[]).unwrap();
            assert!(needs_update(&backup).unwrap());
            assert!(needs_update(&path).unwrap());
            assert_eq!(names(&Catalog::open(&path).unwrap()), ["first"]);
            assert!(!needs_update(&path).unwrap(), "the second start");

            // A restored backup is as old as it was, until it is opened.
            replace_catalog(&path, &backup).unwrap();
            assert!(needs_update(&path).unwrap());
            drop(Catalog::open(&path).unwrap());
            assert!(!needs_update(&path).unwrap());
        }
    }

    #[test]
    fn test_update_after_going_back_to_an_older_app() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lumcat");
        drop(Catalog::create(&path).unwrap());
        let newer = EditGraph::CURRENT_VERSION + 1;
        set_edit_format(&path, newer);
        assert!(!needs_update(&path).unwrap());
        let catalog = Catalog::open(&path).unwrap();
        let stored = catalog
            .conn
            .pragma_query_value(None, "user_version", |row| row.get::<_, u32>(0));
        // So the newer one creates a backup again.
        assert_eq!(stored.unwrap(), EditGraph::CURRENT_VERSION);
    }

    #[test]
    fn test_read_only_catalog_is_not_updated() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lumcat");
        drop(Catalog::create(&path).unwrap());
        set_edit_format(&path, 0);
        // As SQLite opens a file without permission to change it.
        let conn = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY).unwrap();
        assert!(!schema::has_older_edit_format(&conn).unwrap());
        assert!(needs_update(&path).unwrap());
    }

    #[test]
    fn test_catalog_opens_if_the_format_of_edits_cannot_be_stored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lumcat");
        let catalog = Catalog::create(&path).unwrap();
        add_photo(&catalog, "first");
        set_edit_format(&path, 0);
        // Something else writes for longer than opening waits.
        let writing = catalog.write_transaction().unwrap();
        assert_eq!(names(&Catalog::open(&path).unwrap()), ["first"]);
        drop(writing);
        assert!(needs_update(&path).unwrap());
    }

    #[test]
    fn test_damaged_catalog_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let [path, backup] = ["a.lumcat", "b.lumcat"].map(|name| dir.path().join(name));
        add_photo(&Catalog::create(&backup).unwrap(), "first");
        // Two times, so that the first damaged file must not be replaced.
        let mut kept = Vec::new();
        for text in ["one", "two"] {
            std::fs::write(&path, text).unwrap();
            for log in ["a.lumcat-journal", "a.lumcat-wal", "a.lumcat-shm"] {
                std::fs::write(dir.path().join(log), text).unwrap();
            }
            let moved = replace_catalog(&path, &backup).unwrap().unwrap();
            assert_eq!(names(&Catalog::open(&path).unwrap()), ["first"]);
            kept.push((moved, text));
        }
        for (moved, text) in kept {
            assert_eq!(std::fs::read_to_string(moved).unwrap(), text);
        }
        // The catalog can also be missing, but not what belonged to it.
        std::fs::remove_file(&path).unwrap();
        std::fs::write(with_suffix(&path, "-wal"), "old").unwrap();
        assert_eq!(replace_catalog(&path, &backup).unwrap(), None);
        assert_eq!(names(&Catalog::open(&path).unwrap()), ["first"]);
    }

    #[test]
    fn test_logs_follow_a_renamed_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lumcat");
        for suffix in ["", "-journal", "-wal", "-shm"] {
            std::fs::write(with_suffix(&path, suffix), suffix).unwrap();
        }
        let moved = move_aside(&path).unwrap().unwrap();
        for suffix in ["", "-journal", "-wal"] {
            assert!(!with_suffix(&path, suffix).exists());
            let content = std::fs::read_to_string(with_suffix(&moved, suffix));
            assert_eq!(content.unwrap(), suffix);
        }
        assert!(!with_suffix(&path, "-shm").exists());
    }

    #[test]
    fn test_damage_inside_a_catalog_is_found() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lumcat");
        let catalog = Catalog::create(&path).unwrap();
        for number in 0..200 {
            add_photo(&catalog, &number.to_string());
        }
        drop(catalog);
        let mut content = std::fs::read(&path).unwrap();
        let middle = content.len() / 2;
        content[middle..middle + 8192].fill(0xAB);
        std::fs::write(&path, content).unwrap();
        assert!(check_catalog(&path).is_err());
    }

    #[test]
    fn test_nothing_changes_if_the_backup_is_unusable() {
        let dir = tempfile::tempdir().unwrap();
        let [path, backup] = ["a.lumcat", "b.lumcat"].map(|name| dir.path().join(name));
        let catalog = Catalog::create(&path).unwrap();
        add_photo(&catalog, "first");

        assert!(replace_catalog(&path, &backup).is_err(), "missing");
        std::fs::write(&backup, "not a database").unwrap();
        assert!(replace_catalog(&path, &backup).is_err(), "damaged");
        std::fs::write(&backup, "").unwrap();
        assert!(replace_catalog(&path, &backup).is_err(), "empty");
        std::fs::remove_file(&backup).unwrap();
        let other = Connection::open(&backup).unwrap();
        other.execute_batch("CREATE TABLE other (id)").unwrap();
        assert!(replace_catalog(&path, &backup).is_err(), "other database");
        other
            .execute_batch(
                "CREATE TABLE schema_version (version INTEGER);
                 INSERT INTO schema_version VALUES (1000);",
            )
            .unwrap();
        let result = replace_catalog(&path, &backup);
        assert!(matches!(
            result,
            Err(CatalogError::UnsupportedVersion { .. })
        ));
        assert_eq!(names(&catalog), ["first"]);
    }

    #[test]
    fn test_interrupted_change_is_undone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lumcat");
        let catalog = Catalog::create(&path).unwrap();
        for number in 0..200 {
            add_photo(&catalog, &number.to_string());
        }
        // As in older versions of the app, and on drives without support for a write-ahead log.
        let conn = &catalog.conn;
        conn.pragma_update(None, "journal_mode", "delete").unwrap();
        // Few pages in memory, so that the change reaches the file before it is complete.
        catalog.conn.pragma_update(None, "cache_size", 5).unwrap();
        let tx = catalog.write_transaction().unwrap();
        tx.execute("UPDATE images SET filename = hex(randomblob(500))", [])
            .unwrap();
        // What a crash leaves.
        let crashed = dir.path().join("b.lumcat");
        std::fs::copy(&path, &crashed).unwrap();
        let journal = dir.path().join("a.lumcat-journal");
        std::fs::copy(journal, dir.path().join("b.lumcat-journal")).unwrap();

        assert_eq!(image_count(&crashed).unwrap(), 200);
        assert!(names(&Catalog::open(&crashed).unwrap()).contains(&"150".to_string()));
    }

    #[test]
    fn test_crash_loses_no_finished_change() {
        let dir = tempfile::tempdir().unwrap();
        let [path, crashed, copy] =
            ["a.lumcat", "b.lumcat", "c.lumcat"].map(|name| dir.path().join(name));
        let catalog = Catalog::create(&path).unwrap();
        let created = last_change(&path).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        add_photo(&catalog, "first");
        assert!(last_change(&path).unwrap() > created);
        // What a crash leaves.
        std::fs::copy(&path, &crashed).unwrap();
        std::fs::copy(with_suffix(&path, "-wal"), with_suffix(&crashed, "-wal")).unwrap();
        assert_eq!(names(&Catalog::open(&crashed).unwrap()), ["first"]);

        // A backup has everything in one file.
        copy_catalog(&path, &copy, &[]).unwrap();
        assert!(LOGS.iter().all(|log| !with_suffix(&copy, log).exists()));
        assert_eq!(check_catalog(&copy).unwrap(), 1);
        let copied = last_change(&path).unwrap();
        std::thread::sleep(Duration::from_millis(20));
        drop(catalog);
        assert_eq!(last_change(&path).unwrap(), copied);
    }

    #[test]
    fn test_failed_copy_leaves_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let [path, backup] = ["a.lumcat", "b.lumcat"].map(|name| dir.path().join(name));
        std::fs::write(&path, "not a database").unwrap();
        assert!(copy_catalog(&path, &backup, &[]).is_err());
        assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    }
}
