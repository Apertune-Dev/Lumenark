//! Finding damage in catalogs, and saving what is still readable into a new one.
//!
//! The rows of all tables are read one by one from a copy of the damaged file, so that a damaged
//! place only costs the rows in it. They go into an empty catalog with the same version of the
//! schema, which is upgraded like any other afterwards. Indexes and triggers are new, so damage in
//! them does not matter.
//!
//! **After changing the schema**, add new tables to [`TABLES`] and read "Changing the database" in
//! `docs/architecture.md`. A test fails for tables that are missing here.

use std::collections::{HashSet, VecDeque};
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use chrono::Utc;
use lumenark_core::{EditGraph, ImageId};
use rusqlite::config::DbConfig;
use rusqlite::types::{Value, ValueRef};
use rusqlite::{Connection, OptionalExtension, Row, Statement, params, params_from_iter};
use tracing::{info, warn};

use crate::backup::{
    LOGS, check_catalog, open_existing, remove_if_exists, replace_damaged, with_suffix,
};
use crate::error::CatalogError;
use crate::schema;
use crate::store::{Catalog, IMAGE_COLUMNS, image_from_row};

/// What the loss of a row means.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Content {
    /// Counted separately.
    Photos,
    /// Something that the user or somebody else made.
    Own,
    /// The app creates it again, or can do without it.
    Rebuilt,
}

/// All tables of the current schema, except for its version.
const TABLES: &[(&str, Content)] = &[
    ("images", Content::Photos),
    ("history_entries", Content::Own),
    ("folders", Content::Own),
    ("folder_images", Content::Own),
    ("project_settings", Content::Own),
    ("keywords", Content::Own),
    ("keyword_images", Content::Own),
    ("companions", Content::Own),
    ("custom_field_definitions", Content::Own),
    ("custom_field_values", Content::Own),
    ("custom_metadata_templates", Content::Own),
    ("custom_metadata_template_values", Content::Own),
    ("photo_comments", Content::Own),
    ("kept_decisions", Content::Own),
    ("kept_files", Content::Own),
    ("hub_galleries", Content::Own),
    ("hub_gallery_photos", Content::Own),
    ("hub_feedback", Content::Own),
    ("hub_projects", Content::Own),
    ("hub_items", Content::Own),
    ("hub_records", Content::Own),
    ("hub_outbox", Content::Own),
    ("hub_conflicts", Content::Own),
    ("hub_file_requests", Content::Own),
    ("sidecars", Content::Rebuilt),
    ("audit_log", Content::Rebuilt),
    ("perceptual_hashes", Content::Rebuilt),
];

/// How often to look for readable rows between damaged ones of a table. This is only reached if a
/// large part of a table is lost, and takes about a second.
const MAX_SEARCHES: usize = 50_000;

/// What a repaired catalog contains, and what it does not. Numbers of lost things are the smallest
/// possible ones, because what cannot be read cannot always be counted.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RepairReport {
    pub photos: usize,
    pub lost_photos: usize,
    /// Files of lost photos, as far as they are known. The user can import them again.
    pub lost_files: Vec<PathBuf>,
    /// Photos whose current edits were lost, and that have earlier ones or none now.
    pub lost_edits: usize,
    /// Rows for everything else, such as steps of the history, folders, and keywords.
    pub lost_others: usize,
    /// Whether shared projects were disconnected from their Hub. Otherwise, lost photos would
    /// look as if the user had removed them, also for everyone else.
    pub has_left_projects: bool,
}

impl RepairReport {
    /// Whether nothing was lost, as far as this can be known.
    pub fn is_complete(&self) -> bool {
        self.lost_photos == 0 && self.lost_edits == 0 && self.lost_others == 0
    }
}

/// Read a whole catalog to find out whether it is damaged. Returns the error that proves the
/// damage, or `None` if it can be used, also by a newer version of the app. Fails if this is not
/// known, for example because something else uses it.
pub fn find_damage(path: &Path) -> Result<Option<CatalogError>, CatalogError> {
    let check = || {
        check_catalog(path)?;
        let conn = open_existing(path)?;
        if schema::is_outdated(&conn)? {
            // The columns are different.
            return Ok(());
        }
        // One photo that cannot be read would hide all others.
        let mut photos = conn.prepare(&format!("SELECT {IMAGE_COLUMNS} FROM images"))?;
        for photo in photos.query_map([], image_from_row)? {
            photo?;
        }
        Ok(())
    };
    match check() {
        Ok(()) | Err(CatalogError::UnsupportedVersion { .. }) => Ok(None),
        Err(e) if e.is_no_access() => Err(e),
        Err(e) => Ok(Some(e)),
    }
}

/// Save everything that can be read from a damaged catalog in a new one at `to`, which replaces a
/// file with that name. The damaged one does not change. Fails if no photo can be saved.
pub fn repair_catalog(path: &Path, to: &Path) -> Result<RepairReport, CatalogError> {
    let copy = path.with_extension("salvage");
    remove_with_logs(&copy)?;
    remove_with_logs(to)?;
    let result = copy_damaged(path, &copy).and_then(|()| salvage(&copy, to));
    // It can be large. The reason of a failure matters more.
    if let Err(e) = remove_with_logs(&copy) {
        warn!(error = %e, "Failed to delete the copy of the damaged catalog");
    }
    match &result {
        Ok(report) => info!(?report, "Repaired catalog"),
        Err(_) => {
            let _ = remove_with_logs(to);
        }
    }
    result
}

/// Put an empty catalog in the place of a damaged one. Returns where the damaged one is then.
pub fn reset_catalog(path: &Path) -> Result<Option<PathBuf>, CatalogError> {
    let empty = path.with_extension("empty");
    remove_with_logs(&empty)?;
    drop(Catalog::create(&empty)?);
    let result = replace_damaged(path, &empty);
    let _ = remove_with_logs(&empty);
    result
}

fn remove_with_logs(path: &Path) -> std::io::Result<()> {
    remove_if_exists(path)?;
    for suffix in LOGS.into_iter().chain(["-shm"]) {
        remove_if_exists(&with_suffix(path, suffix))?;
    }
    Ok(())
}

/// Copy a catalog and its logs, because even reading can change them.
fn copy_damaged(from: &Path, to: &Path) -> Result<(), CatalogError> {
    copy_readable(from, to)?;
    for suffix in LOGS {
        let log = with_suffix(from, suffix);
        if log.exists() {
            copy_readable(&log, &with_suffix(to, suffix))?;
        }
    }
    Ok(())
}

/// Copy a file from a drive that may be failing. What it cannot read becomes zeros.
fn copy_readable(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut source = std::fs::File::open(from)?;
    let length = source.metadata()?.len();
    let mut target = std::io::BufWriter::new(std::fs::File::create(to)?);
    copy_with_gaps(&mut source, length, &mut target)?;
    target.flush()
}

fn copy_with_gaps(
    source: &mut (impl Read + Seek),
    length: u64,
    target: &mut impl Write,
) -> std::io::Result<()> {
    /// Pages of catalogs have this size, and often the sectors of drives.
    const BLOCK: u64 = 4096;
    let mut block = vec![0; BLOCK as usize];
    let mut unreadable = 0;
    let mut position = 0;
    while position < length {
        let part = &mut block[..BLOCK.min(length - position) as usize];
        source.seek(SeekFrom::Start(position))?;
        match source.read_exact(part) {
            Ok(()) => {}
            // It became shorter, so something else is using it.
            Err(e) if e.kind() == ErrorKind::UnexpectedEof => return Err(e),
            Err(e) => {
                unreadable += part.len() as u64;
                // The drive is gone, not only a few places on it.
                if unreadable > length / 2 {
                    return Err(e);
                }
                part.fill(0);
            }
        }
        target.write_all(part)?;
        position += part.len() as u64;
    }
    if unreadable > 0 {
        warn!(unreadable, "The drive cannot read a part of the catalog");
    }
    Ok(())
}

/// Create a catalog at `to` with what can be read from the one at `from`.
fn salvage(from: &Path, to: &Path) -> Result<RepairReport, CatalogError> {
    let source = open_existing(from)?;
    // Accept a table of contents with damaged entries, and notice damaged rows.
    source.pragma_update(None, "writable_schema", true)?;
    source.pragma_update(None, "cell_size_check", true)?;
    let version = version_of(&source)?;

    let target = Connection::open(to)?;
    schema::initialize_version(&target, version)?;
    // Everything the triggers would do is in the catalog already.
    target.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)?;
    target.pragma_update(None, "foreign_keys", false)?;
    let mut report = RepairReport::default();
    let tx = target.unchecked_transaction()?;
    for table in table_names(&tx)? {
        let lost = copy_table(&source, &tx, &table)?;
        if lost > 0 {
            warn!(%table, lost, "Rows of the catalog are lost");
        }
        let content = TABLES.iter().find(|(name, _)| *name == table);
        match content.map_or(Content::Own, |(_, content)| *content) {
            Content::Photos => report.lost_photos += lost,
            Content::Own => report.lost_others += lost,
            Content::Rebuilt => {}
        }
    }
    remove_broken_references(&tx)?;
    tx.commit()?;
    schema::migrate(&target)?;

    target.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, true)?;
    schema::enforce_references(&target)?;
    let tx = target.unchecked_transaction()?;
    report.lost_photos += remove_unreadable_photos(&tx)?;
    report.lost_others += remove_unreadable_history(&tx)?;
    report.lost_edits = reset_unreadable_edits(&tx)?;
    add_current_states(&tx)?;
    if !report.is_complete() {
        report.has_left_projects = leave_projects(&tx)?;
        clean_up_after_loss(&tx)?;
    }
    report.photos = count(&tx, "images")?;
    report.lost_files = lost_files(&source, &tx).unwrap_or_default();
    tx.commit()?;
    if report.photos == 0 && report.lost_photos > 0 {
        return Err(CatalogError::Damaged("no photo can be read".into()));
    }
    drop(target);
    match find_damage(to)? {
        // Keep the previous error value and Display byte-identical: the Damaged
        // wrapper around the underlying error's Display text, not the bare error.
        Some(damage) => Err(CatalogError::Damaged(damage.to_string())),
        None => Ok(report),
    }
}

/// The version of the schema. If it cannot be read, the newest one with the same tables.
fn version_of(source: &Connection) -> Result<i64, CatalogError> {
    match schema::check_supported(source) {
        Ok(()) => {
            let version = schema::check_version(source)?;
            if version > 0 {
                return Ok(version);
            }
        }
        Err(e @ CatalogError::UnsupportedVersion { .. }) => return Err(e),
        Err(e) => warn!(error = %e, "The version of the damaged catalog is unknown"),
    }
    let tables: HashSet<_> = table_names(source)?.into_iter().collect();
    for version in (1..=schema::CURRENT).rev() {
        let empty = Connection::open_in_memory()?;
        schema::initialize_version(&empty, version)?;
        let expected: HashSet<_> = table_names(&empty)?.into_iter().collect();
        if expected == tables {
            return Ok(version);
        }
    }
    if tables.contains("images") {
        // Some tables are lost. Columns that the damaged catalog does not have get their defaults.
        return Ok(schema::CURRENT);
    }
    Err(CatalogError::Damaged(
        "the list of its tables cannot be read".into(),
    ))
}

/// The tables with content, without those that only backups have.
fn table_names(conn: &Connection) -> Result<Vec<String>, CatalogError> {
    let mut statement = conn.prepare(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%'
             AND name NOT IN ('schema_version', 'extra_files')",
    )?;
    let names = statement.query_map([], |row| row.get(0))?;
    Ok(names.collect::<Result<_, _>>()?)
}

/// A name from the schema of a catalog as a quoted SQL identifier. The catalog can be crafted, and
/// a name can contain a double quote, which would close the quoting and put the rest of the name
/// into the statement as SQL, so the double quotes inside it are doubled.
fn quoted(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

fn count(conn: &Connection, table: &str) -> Result<usize, CatalogError> {
    let count = format!("SELECT COUNT(*) FROM {}", quoted(table));
    let count: i64 = conn.query_row(&count, [], |row| row.get(0))?;
    Ok(count as usize)
}

/// An index of a table that contains all of its rows.
struct Index {
    name: String,
    first_column: String,
}

fn indexes(conn: &Connection, table: &str) -> rusqlite::Result<Vec<Index>> {
    // Indexes of an expression have no name for it.
    let mut statement = conn.prepare(
        "SELECT list.name, info.name FROM pragma_index_list(?1) AS list
             JOIN pragma_index_info(list.name) AS info ON info.seqno = 0
         WHERE NOT list.partial AND info.name IS NOT NULL",
    )?;
    let indexes = statement.query_map([table], |row| {
        Ok(Index {
            name: row.get(0)?,
            first_column: row.get(1)?,
        })
    })?;
    indexes.collect()
}

fn columns(conn: &Connection, table: &str) -> rusqlite::Result<Vec<String>> {
    let mut statement = conn.prepare("SELECT name FROM pragma_table_info(?1)")?;
    let names = statement.query_map([table], |row| row.get(0))?;
    names.collect()
}

/// Copy all readable rows of a table. Returns how many are missing at least.
fn copy_table(
    source: &Connection,
    target: &Connection,
    table: &str,
) -> Result<usize, CatalogError> {
    let own = columns(target, table)?;
    // The definition of the table can be damaged.
    let readable = columns(source, table).unwrap_or_default();
    let names: Vec<_> = own
        .iter()
        .filter(|name| readable.contains(name))
        .map(|name| quoted(name))
        .collect();
    if names.is_empty() {
        return Ok(1);
    }
    let (names, count_of_names) = (names.join(", "), names.len());
    let values = vec!["?"; count_of_names].join(", ");
    let insert = format!(
        "INSERT OR IGNORE INTO {} ({names}) VALUES ({values})",
        quoted(table)
    );
    let mut writer = Writer {
        insert: target.prepare(&insert)?,
        refused: 0,
    };
    let has_rowid = target
        .prepare(&format!("SELECT rowid FROM {}", quoted(table)))
        .is_ok();
    let indexes = indexes(source, table).unwrap_or_default();
    let is_complete = if has_rowid {
        let mut reader = RowReader::new(source, table, &names, &indexes);
        match &mut reader {
            Ok(reader) => reader.read_all(&mut writer)? && writer.refused == 0,
            Err(e) => {
                warn!(table, error = %e, "A table of the catalog cannot be read");
                false
            }
        }
    } else {
        copy_ordered_rows(source, table, &names, &indexes, &mut writer)?
    };

    // Damage can also hide rows without an error. An index has one entry for each row.
    let copied = count(target, table)?;
    let expected = indexes.iter().filter_map(|index| {
        let count = format!(
            "SELECT COUNT(*) FROM {} INDEXED BY {}",
            quoted(table),
            quoted(&index.name)
        );
        let count: rusqlite::Result<i64> = source.query_row(&count, [], |row| row.get(0));
        Some(count.ok()? as usize)
    });
    Ok(match expected.max() {
        Some(expected) => expected.saturating_sub(copied),
        None if is_complete => 0,
        None => 1,
    })
}

/// Stores rows of a table.
struct Writer<'a> {
    insert: Statement<'a>,
    /// Rows that do not fit to the others, because their values are damaged.
    refused: usize,
}

impl Writer<'_> {
    /// Store all rows up to the first one that cannot be read. `first` is the number of the first
    /// column with a value. Returns the value before it of the last row, and whether that was all.
    fn copy(
        &mut self,
        select: &mut Statement<'_>,
        range: Option<[i64; 2]>,
        first: usize,
    ) -> Result<(Option<i64>, bool), CatalogError> {
        let count = select.column_count();
        let mut last = None;
        let rows = match range {
            Some(range) => select.query(range),
            None => select.query([]),
        };
        let Ok(mut rows) = rows else {
            return Ok((None, false));
        };
        loop {
            let row = match rows.next() {
                Ok(Some(row)) => row,
                Ok(None) => return Ok((last, true)),
                Err(_) => return Ok((last, false)),
            };
            let values: rusqlite::Result<Vec<Value>> = (first..count)
                .map(|column| readable_value(row, column))
                .collect();
            let is_stored = self.insert.execute(params_from_iter(values?))? > 0;
            self.refused += usize::from(!is_stored);
            if first > 0 {
                last = Some(row.get(0)?);
            }
        }
    }
}

/// A photo with a damaged letter in its title is better than none.
fn readable_value(row: &Row<'_>, column: usize) -> rusqlite::Result<Value> {
    Ok(match row.get_ref(column)? {
        ValueRef::Text(text) => Value::Text(String::from_utf8_lossy(text).into_owned()),
        value => value.try_into()?,
    })
}

/// Reads the rows of a table that have a number.
struct RowReader<'a> {
    up: Statement<'a>,
    down: Statement<'a>,
    /// No row should have a higher number, but this is not always known.
    limit: i64,
}

impl<'a> RowReader<'a> {
    fn new(
        source: &'a Connection,
        table: &str,
        names: &str,
        indexes: &[Index],
    ) -> Result<Self, CatalogError> {
        let select = |order: &str| {
            source.prepare(&format!(
                "SELECT rowid, {names} FROM {} WHERE rowid BETWEEN ?1 AND ?2
                 ORDER BY rowid {order}",
                quoted(table)
            ))
        };
        let in_indexes = indexes.iter().filter_map(|index| {
            let last = format!(
                "SELECT MAX(rowid) FROM {} INDEXED BY {}",
                quoted(table),
                quoted(&index.name)
            );
            source
                .query_row(&last, [], |row| row.get::<_, Option<i64>>(0))
                .ok()?
        });
        let limit = match in_indexes.max() {
            Some(last) => last,
            // Far more than fit into the file.
            None => {
                source.pragma_query_value(None, "page_count", |row| row.get::<_, i64>(0))? * 500
            }
        };
        Ok(Self {
            up: select("ASC")?,
            down: select("DESC")?,
            limit,
        })
    }

    /// Copy all rows that can be read. Around a damaged place, read from both sides, and look for
    /// others in the middle. Returns whether there was no such place.
    fn read_all(&mut self, writer: &mut Writer<'_>) -> Result<bool, CatalogError> {
        let mut is_complete = true;
        // Numbers of rows start at 1.
        let mut gaps = VecDeque::from([[1, i64::MAX]]);
        for _ in 0..MAX_SEARCHES {
            let Some([first, last]) = gaps.pop_front() else {
                return Ok(is_complete);
            };
            let (read, is_done) = writer.copy(&mut self.up, Some([first, last]), 1)?;
            if is_done {
                continue;
            }
            is_complete = false;
            let first = read.map_or(first, |read| read.saturating_add(1));
            let (read, is_done) = writer.copy(&mut self.down, Some([first, last]), 1)?;
            if is_done {
                continue;
            }
            let last = match read {
                Some(read) => read - 1,
                None => last.min(self.limit.max(first)),
            };
            if first < last {
                let middle = first + (last - first) / 2;
                gaps.push_back([first, middle]);
                gaps.push_back([middle + 1, last]);
            }
        }
        Ok(false)
    }
}

/// Copy the rows of a table that is ordered by its key, from both ends. An index has the same
/// rows in another order, and helps with those between damaged places.
fn copy_ordered_rows(
    source: &Connection,
    table: &str,
    names: &str,
    indexes: &[Index],
    writer: &mut Writer<'_>,
) -> Result<bool, CatalogError> {
    for index in indexes {
        for order in ["ASC", "DESC"] {
            let select = source.prepare(&format!(
                "SELECT {names} FROM {} INDEXED BY {} ORDER BY {} {order}",
                quoted(table),
                quoted(&index.name),
                quoted(&index.first_column)
            ));
            let Ok(mut select) = select else { continue };
            if writer.copy(&mut select, None, 0)?.1 {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Remove rows for something that is lost. Folders and keywords inside of a lost one move to the
/// top level.
fn remove_broken_references(conn: &Connection) -> Result<(), CatalogError> {
    let tables = table_names(conn)?;
    loop {
        let mut changed = 0;
        for table in &tables {
            let mut statement = conn
                .prepare("SELECT \"from\", \"table\", \"to\" FROM pragma_foreign_key_list(?1)")?;
            let references =
                statement.query_map([table], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))?;
            let references: Vec<(String, String, String)> = references.collect::<Result<_, _>>()?;
            for (column, parent, key) in references {
                let column = quoted(&column);
                let is_broken = format!(
                    "{column} IS NOT NULL AND {column} NOT IN (SELECT {} FROM {})",
                    quoted(&key),
                    quoted(&parent)
                );
                if parent == *table {
                    changed += conn.execute(
                        &format!(
                            "UPDATE OR IGNORE {} SET {column} = NULL WHERE {is_broken}",
                            quoted(table)
                        ),
                        [],
                    )?;
                }
                changed += conn.execute(
                    &format!("DELETE FROM {} WHERE {is_broken}", quoted(table)),
                    [],
                )?;
            }
        }
        if changed == 0 {
            return Ok(());
        }
    }
}

/// Remove photos with values that the app cannot read, because they would hide all others.
fn remove_unreadable_photos(conn: &Connection) -> Result<usize, CatalogError> {
    let mut statement = conn.prepare(&format!("SELECT {IMAGE_COLUMNS}, rowid FROM images"))?;
    let mut rows = statement.query([])?;
    let mut unreadable = Vec::new();
    while let Some(row) = rows.next()? {
        if image_from_row(row).is_err() {
            unreadable.push(row.get::<_, i64>("rowid")?);
        }
    }
    for rowid in &unreadable {
        conn.execute("DELETE FROM images WHERE rowid = ?1", [rowid])?;
    }
    Ok(unreadable.len())
}

/// Remove steps that would make the history of their photo unreadable.
fn remove_unreadable_history(conn: &Connection) -> Result<usize, CatalogError> {
    let mut statement = conn.prepare("SELECT id, edit_graph, created_at FROM history_entries")?;
    let mut rows = statement.query([])?;
    let mut unreadable = Vec::new();
    while let Some(row) = rows.next()? {
        let is_readable = is_graph(row.get(1))
            && row
                .get::<_, String>(2)
                .is_ok_and(|time| chrono::DateTime::parse_from_rfc3339(&time).is_ok());
        if !is_readable {
            unreadable.push(row.get::<_, i64>(0)?);
        }
    }
    for id in &unreadable {
        conn.execute("DELETE FROM history_entries WHERE id = ?1", [id])?;
    }
    Ok(unreadable.len())
}

fn is_graph(json: rusqlite::Result<String>) -> bool {
    json.is_ok_and(|json| EditGraph::from_json(&json).is_ok())
}

/// Replace edits that cannot be read with the latest ones of the history, up to the current step.
fn reset_unreadable_edits(conn: &Connection) -> Result<usize, CatalogError> {
    let mut statement = conn.prepare("SELECT id, edit_graph, history_position FROM images")?;
    let mut rows = statement.query([])?;
    let mut unreadable = Vec::new();
    while let Some(row) = rows.next()? {
        if !is_graph(row.get(1)) {
            unreadable.push((row.get::<_, String>(0)?, row.get::<_, i64>(2)?));
        }
    }
    let mut lost = 0;
    for (id, position) in unreadable {
        let step: Option<(i64, String)> = conn
            .query_row(
                "SELECT position, edit_graph FROM history_entries
                 WHERE image_id = ?1 AND position <= ?2 ORDER BY position DESC LIMIT 1",
                params![id, position],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .optional()?;
        // The current step has the same edits, so nothing is lost with it.
        lost += usize::from(!step.as_ref().is_some_and(|(found, _)| *found == position));
        let (position, graph) = match step {
            Some(step) => step,
            None => {
                let id = uuid::Uuid::parse_str(&id).map_err(crate::store::invalid_text)?;
                (0, EditGraph::new(ImageId(id)).to_json()?)
            }
        };
        conn.execute(
            "UPDATE images SET edit_graph = ?1, history_position = ?2 WHERE id = ?3",
            params![graph, position, id],
        )?;
    }
    Ok(lost)
}

/// The current step must be in the history of a photo that has one.
fn add_current_states(conn: &Connection) -> Result<(), CatalogError> {
    conn.execute(
        "INSERT INTO history_entries (image_id, position, name, edit_graph, created_at)
         SELECT id, history_position, NULL, edit_graph, ?1 FROM images
         WHERE NOT EXISTS (
             SELECT 1 FROM history_entries
             WHERE image_id = images.id AND position = images.history_position
         ) AND EXISTS (SELECT 1 FROM history_entries WHERE image_id = images.id)",
        [Utc::now().to_rfc3339()],
    )?;
    Ok(())
}

/// Stop to exchange changes with a Hub. The user can join the projects again.
fn leave_projects(conn: &Connection) -> Result<bool, CatalogError> {
    let end = "UPDATE hub_projects SET has_ended = 1 WHERE NOT has_ended";
    Ok(conn.execute(end, [])? > 0)
}

/// Remove what belongs to lost photos without referring to them. Sidecars can contain what is lost
/// here, so they must not be replaced without asking.
fn clean_up_after_loss(conn: &Connection) -> Result<(), CatalogError> {
    conn.execute_batch(
        "DELETE FROM companions WHERE photo_path NOT IN (SELECT path FROM images);
         DELETE FROM sidecars WHERE image_id NOT IN (SELECT id FROM images);
         INSERT OR IGNORE INTO sidecars (image_id) SELECT id FROM images;
         UPDATE sidecars SET is_known = 0;",
    )?;
    Ok(())
}

/// The files of photos that are in an index, but were not saved.
fn lost_files(source: &Connection, target: &Connection) -> Result<Vec<PathBuf>, CatalogError> {
    let paths = |conn: &Connection| -> Result<HashSet<String>, CatalogError> {
        let indexes = indexes(conn, "images")?;
        let index = indexes.iter().find(|index| index.first_column == "path");
        let Some(index) = index else {
            return Ok(HashSet::new());
        };
        let select = format!("SELECT path FROM images INDEXED BY {}", quoted(&index.name));
        let mut statement = conn.prepare(&select)?;
        let paths = statement.query_map([], |row| row.get(0))?;
        // The rest of a damaged index is lost.
        Ok(paths.map_while(Result::ok).collect())
    };
    let saved = paths(target)?;
    let mut lost: Vec<_> = paths(source)?
        .into_iter()
        .filter(|path| !saved.contains(path))
        .map(PathBuf::from)
        .collect();
    lost.sort();
    Ok(lost)
}

#[cfg(test)]
mod tests;
