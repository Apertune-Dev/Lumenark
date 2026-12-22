//! Database schema definitions and migrations.

use rusqlite::Connection;

use crate::error::CatalogError;

/// Ordered migration steps: the step at index N upgrades version N to N + 1.
///
/// To change the schema, append a step. Never edit an existing one, because
/// catalogs in the wild have already run it.
const MIGRATIONS: &[&str] = &[SCHEMA_V1];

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
    apply(conn, MIGRATIONS, 0)
}

/// Run any pending migrations to bring the database to the current version.
pub fn migrate(conn: &Connection) -> Result<(), CatalogError> {
    apply(conn, MIGRATIONS, check_version(conn)?)
}

/// Read the schema version of an existing database.
fn check_version(conn: &Connection) -> Result<i64, CatalogError> {
    let version = conn.query_row("SELECT version FROM schema_version", [], |row| row.get(0))?;
    Ok(version)
}

/// Run the steps after version `current` and record the new version atomically.
fn apply(conn: &Connection, migrations: &[&str], current: i64) -> Result<(), CatalogError> {
    let supported = migrations.len() as i64;
    if current > supported {
        return Err(CatalogError::UnsupportedVersion {
            found: current,
            supported,
        });
    }
    if current == supported {
        return Ok(());
    }

    let tx = conn.unchecked_transaction()?;
    for step in migrations.iter().skip(current as usize) {
        tx.execute_batch(step)?;
    }
    // Keep exactly one row, so reading the version is unambiguous.
    tx.execute("DELETE FROM schema_version", [])?;
    tx.execute(
        "INSERT INTO schema_version (version) VALUES (?1)",
        [supported],
    )?;
    tx.commit()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const ADD_RATING: &str = "ALTER TABLE images ADD COLUMN rating INTEGER NOT NULL DEFAULT 0;";

    fn v1_catalog() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        apply(&conn, &[SCHEMA_V1], 0).unwrap();
        conn
    }

    #[test]
    fn test_upgrade_runs_once_and_records_version() {
        let conn = v1_catalog();
        let migrations = [SCHEMA_V1, ADD_RATING];

        apply(&conn, &migrations, check_version(&conn).unwrap()).unwrap();
        assert_eq!(check_version(&conn).unwrap(), 2);
        conn.prepare("SELECT rating FROM images").unwrap();

        // Reopening must not run the ALTER TABLE again (it would fail).
        apply(&conn, &migrations, check_version(&conn).unwrap()).unwrap();
    }

    #[test]
    fn test_failed_upgrade_rolls_back() {
        let conn = v1_catalog();
        let result = apply(&conn, &[SCHEMA_V1, ADD_RATING, "NOT SQL;"], 1);

        assert!(result.is_err());
        assert_eq!(check_version(&conn).unwrap(), 1);
        assert!(conn.prepare("SELECT rating FROM images").is_err());
    }

    #[test]
    fn test_newer_version_is_rejected() {
        let conn = v1_catalog();
        conn.execute("UPDATE schema_version SET version = 99", [])
            .unwrap();
        assert!(matches!(
            migrate(&conn),
            Err(CatalogError::UnsupportedVersion { found: 99, .. })
        ));
    }
}
