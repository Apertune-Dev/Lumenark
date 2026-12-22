//! Database schema definitions and migrations.

use rusqlite::Connection;

use crate::error::CatalogError;

/// Current schema version.
pub const SCHEMA_VERSION: i64 = 1;

/// SQL statements to create the initial schema.
const SCHEMA_V1: &str = "
CREATE TABLE IF NOT EXISTS schema_version (
    version INTEGER PRIMARY KEY
);

CREATE TABLE IF NOT EXISTS images (
    id TEXT PRIMARY KEY,
    path TEXT NOT NULL UNIQUE,
    filename TEXT NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    format TEXT NOT NULL,
    file_hash TEXT NOT NULL,
    imported_at TEXT NOT NULL,
    edit_graph TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_images_path ON images(path);
CREATE INDEX IF NOT EXISTS idx_images_filename ON images(filename);
";

/// Initialize a new catalog database with the current schema.
pub fn initialize(conn: &Connection) -> Result<(), CatalogError> {
    conn.execute_batch(SCHEMA_V1)?;
    conn.execute(
        "INSERT OR REPLACE INTO schema_version (version) VALUES (?1)",
        [SCHEMA_VERSION],
    )?;
    Ok(())
}

/// Check the schema version of an existing database.
pub fn check_version(conn: &Connection) -> Result<i64, CatalogError> {
    let version: i64 = conn.query_row("SELECT version FROM schema_version LIMIT 1", [], |row| {
        row.get(0)
    })?;
    Ok(version)
}

/// Run any pending migrations to bring the database to the current version.
pub fn migrate(conn: &Connection) -> Result<(), CatalogError> {
    let current = check_version(conn)?;
    if current > SCHEMA_VERSION {
        return Err(CatalogError::Database(
            rusqlite::Error::InvalidParameterName(format!(
                "Database version {} is newer than supported version {}",
                current, SCHEMA_VERSION
            )),
        ));
    }
    if current < SCHEMA_VERSION {
        // Future migrations go here.
        // For M1, schema v1 is the initial version.
        initialize(conn)?;
    }
    Ok(())
}
