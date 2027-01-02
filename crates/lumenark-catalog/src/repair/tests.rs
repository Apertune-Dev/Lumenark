use std::io::{Cursor, Error};

use lumenark_core::{FolderId, ImageFormat, ImageRef};

use super::*;

const PHOTOS: usize = 400;

struct Damaged {
    dir: tempfile::TempDir,
    path: PathBuf,
    to: PathBuf,
}

impl Damaged {
    /// A catalog with photos, and what belongs to them.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("default.lumcat");
        let catalog = Catalog::create(&path).unwrap();
        let tx = catalog.conn.unchecked_transaction().unwrap();
        for number in 0..PHOTOS {
            let name = format!("{number:04}.jpg");
            let photo = PathBuf::from(format!("/photos/{name}"));
            let image = ImageRef::new(photo, 60, 40, ImageFormat::Jpeg, name);
            let graph = EditGraph::new(image.id);
            let json = graph.to_json().unwrap();
            let insert = "INSERT INTO images (id, path, filename, width, height, format, file_hash,
                 imported_at, edit_graph) VALUES (?1, ?2, ?3, 60, 40, 'jpg', ?3, ?4, ?5)";
            let id = image.id.to_string();
            let time = Utc::now().to_rfc3339();
            let path = image.path.to_str();
            tx.execute(insert, params![id, path, image.filename, time, json])
                .unwrap();
            let insert = "INSERT INTO history_entries (image_id, position, edit_graph, created_at)
                 VALUES (?1, 0, ?2, ?3)";
            tx.execute(insert, params![id, json, time]).unwrap();
        }
        tx.execute_batch(
            "INSERT INTO folders (id, name) VALUES (1, 'Trips');
             INSERT INTO folders (id, parent_id, name) VALUES (2, 1, 'Italy');
             INSERT INTO folder_images SELECT 2, id FROM images;
             INSERT INTO keywords (id, name) VALUES (1, 'sea');
             INSERT INTO keyword_images SELECT 1, id FROM images;
             INSERT INTO hub_projects (id, server, folder_id, rights, has_originals)
                 VALUES ('p', 's', 1, 'edit', 1);
             UPDATE sidecars SET written = change, is_known = 1;",
        )
        .unwrap();
        tx.commit().unwrap();
        drop(catalog);
        let to = dir.path().join("default.repaired");
        Self { dir, path, to }
    }

    fn sql(&self, sql: &str) {
        let conn = Connection::open(&self.path).unwrap();
        conn.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)
            .unwrap();
        conn.execute_batch(sql).unwrap();
    }

    /// The numbers of the pages with rows of a table or index.
    fn leaves(&self, name: &str) -> Vec<u64> {
        let conn = Connection::open(&self.path).unwrap();
        let select = "SELECT pageno FROM dbstat WHERE name = ?1 AND pagetype = 'leaf'";
        let mut statement = conn.prepare(select).unwrap();
        let pages = statement.query_map([name], |row| row.get::<_, i64>(0));
        pages.unwrap().map(|page| page.unwrap() as u64).collect()
    }

    fn destroy(&self, pages: &[u64], with: u8) {
        let mut file = std::fs::File::options()
            .write(true)
            .open(&self.path)
            .unwrap();
        for page in pages {
            file.seek(SeekFrom::Start((page - 1) * 4096)).unwrap();
            file.write_all(&[with; 4096]).unwrap();
        }
    }

    fn repair(&self) -> Result<RepairReport, CatalogError> {
        let before = std::fs::read(&self.path).unwrap();
        let result = repair_catalog(&self.path, &self.to);
        assert!(std::fs::read(&self.path).unwrap() == before, "changed");
        assert!(!self.path.with_extension("salvage").exists());
        match &result {
            Ok(_) => assert!(find_damage(&self.to).unwrap().is_none()),
            Err(_) => assert!(!self.to.exists()),
        }
        result
    }

    fn repaired(&self) -> Catalog {
        Catalog::open(&self.to).unwrap()
    }
}

/// If this fails, a new version of the schema has a table that repairing does not know.
#[test]
fn test_every_table_is_known() {
    let conn = Connection::open_in_memory().unwrap();
    schema::initialize(&conn).unwrap();
    let mut tables = table_names(&conn).unwrap();
    tables.sort();
    let mut known: Vec<_> = TABLES.iter().map(|(name, _)| name.to_string()).collect();
    known.sort();
    assert_eq!(
        tables, known,
        "add new tables to TABLES in repair.rs, and read “Changing the database” in docs/architecture.md"
    );
}

/// This fills all tables with something, so that it also covers those of the future.
#[test]
fn test_every_column_is_copied() {
    let [source, target] = [0, 1].map(|_| {
        let conn = Connection::open_in_memory().unwrap();
        schema::initialize(&conn).unwrap();
        conn.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_TRIGGER, false)
            .unwrap();
        conn.pragma_update(None, "foreign_keys", false).unwrap();
        conn.pragma_update(None, "ignore_check_constraints", true)
            .unwrap();
        conn
    });
    for (table, _) in TABLES {
        let names = columns(&source, table).unwrap();
        for row in 1..=50 {
            let values = (0..names.len()).map(|column| (row * 100 + column).to_string());
            let values: Vec<_> = values.collect();
            let sql = format!("INSERT INTO \"{table}\" VALUES ({})", values.join(", "));
            source.execute(&sql, []).unwrap();
        }
        assert_eq!(copy_table(&source, &target, table).unwrap(), 0, "{table}");
        let content = |conn: &Connection| -> Vec<Vec<Value>> {
            let select = format!("SELECT * FROM \"{table}\" ORDER BY 1");
            let mut statement = conn.prepare(&select).unwrap();
            let rows =
                statement.query_map([], |row| (0..names.len()).map(|i| row.get(i)).collect());
            rows.unwrap().map(Result::unwrap).collect()
        };
        assert_eq!(content(&source).len(), 50);
        assert_eq!(content(&source), content(&target), "{table}");
    }
}

#[test]
fn test_intact_catalog_stays_complete() {
    let damaged = Damaged::new();
    assert!(find_damage(&damaged.path).unwrap().is_none());
    let report = damaged.repair().unwrap();
    assert!(report.is_complete());
    assert_eq!(report.photos, PHOTOS);
    assert!(!report.has_left_projects);
    let known = "SELECT COUNT(*) FROM sidecars WHERE is_known";
    let known: i64 = damaged
        .repaired()
        .conn
        .query_row(known, [], |row| row.get(0))
        .unwrap();
    assert_eq!(known, PHOTOS as i64);
}

#[test]
fn test_only_photos_in_damaged_places_are_lost() {
    let damaged = Damaged::new();
    let pages = damaged.leaves("images");
    let count = pages.len();
    // The first and the last one, and two in the middle.
    let lost = [
        pages[0],
        pages[count / 3],
        pages[count / 2],
        pages[count - 1],
    ];
    damaged.destroy(&lost, 0xA5);
    assert!(find_damage(&damaged.path).unwrap().is_some());

    let report = damaged.repair().unwrap();
    assert!((1..PHOTOS / 5).contains(&report.lost_photos), "{report:?}");
    assert_eq!(report.photos + report.lost_photos, PHOTOS);
    assert_eq!(report.lost_files.len(), report.lost_photos);
    assert!(report.has_left_projects);

    let catalog = damaged.repaired();
    let photos = catalog.list_images().unwrap();
    assert_eq!(photos.len(), report.photos);
    let find = |sql: &str| -> usize {
        let found: i64 = catalog.conn.query_row(sql, [], |row| row.get(0)).unwrap();
        found as usize
    };
    assert_eq!(find("SELECT COUNT(*) FROM folder_images"), report.photos);
    assert_eq!(find("SELECT COUNT(*) FROM keyword_images"), report.photos);
    assert_eq!(find("SELECT COUNT(*) FROM history_entries"), report.photos);
    // Their files can have what is lost here.
    assert_eq!(find("SELECT COUNT(*) FROM sidecars WHERE is_known"), 0);
    assert_eq!(find("SELECT COUNT(*) FROM hub_projects WHERE has_ended"), 1);
    // The triggers are back.
    catalog.conn.execute("DELETE FROM images", []).unwrap();
    assert_eq!(find("SELECT COUNT(*) FROM sidecars"), 0);
}

#[test]
fn test_damaged_indexes_are_created_again() {
    let damaged = Damaged::new();
    let pages = damaged.leaves("idx_images_hash");
    damaged.destroy(&pages, 0);
    assert!(find_damage(&damaged.path).unwrap().is_some());
    let report = damaged.repair().unwrap();
    assert!(report.is_complete(), "{report:?}");
    assert_eq!(report.photos, PHOTOS);
}

/// A name from the schema of a crafted catalog must stay a name, and not become SQL. The name of
/// the crafted index closes the quoting after `decoy`, so that without escaping the rest of it
/// would be compiled as part of the statement. The decoy makes the unescaped part a valid index,
/// so that the injected statement can run.
#[test]
fn test_crafted_index_name_is_not_sql() {
    let source = Connection::open_in_memory().unwrap();
    source
        .execute_batch(
            r#"CREATE TABLE images (path TEXT, width INTEGER);
               INSERT INTO images VALUES ('/a.jpg', 1), ('/b.jpg', 2);
               CREATE INDEX decoy ON images(width);
               CREATE INDEX "decoy"" WHERE 0 UNION SELECT '/etc/passwd' --" ON images(path);"#,
        )
        .unwrap();
    let target = Connection::open_in_memory().unwrap();
    target
        .execute_batch(
            "CREATE TABLE images (path TEXT);
             INSERT INTO images VALUES ('/a.jpg');
             CREATE INDEX saved ON images(path);",
        )
        .unwrap();
    // Without escaping, the injected SELECT would report a file that is not in the catalog.
    assert_eq!(
        lost_files(&source, &target).unwrap(),
        [PathBuf::from("/b.jpg")]
    );
}

/// The same crafted names in a whole catalog, repaired from the file like the app does it. One
/// name puts a file into the report of lost files, and the other inflates the counted rows, so
/// that the repair would report a loss that did not happen. The crafted indexes are created last,
/// and an index that was created later comes first in `pragma_index_list`, so repairing reads
/// their names before the names of the indexes of the schema.
#[test]
fn test_repair_with_crafted_index_name() {
    let damaged = Damaged::new();
    damaged.sql(
        r#"CREATE INDEX decoy ON images(width);
           CREATE INDEX "decoy"" WHERE 0 UNION SELECT '/etc/passwd' --" ON images(path);
           CREATE INDEX "decoy"", sqlite_schema --" ON images(filename);"#,
    );
    let report = damaged.repair().unwrap();
    // Without escaping, the injected count would report a loss that did not happen.
    assert!(report.is_complete(), "{report:?}");
    assert_eq!(report.photos, PHOTOS);
    // Without escaping, the injected SELECT would report a file that is not in the catalog.
    assert!(report.lost_files.is_empty(), "{:?}", report.lost_files);
}

/// The name of a column can contain a double quote as well. A table without a rowid is read
/// through its indexes, and the name of the first column of an index goes into the ORDER BY of
/// the statement. Here it closes the quoting after `folder_id`, so that without escaping the rest
/// would be compiled as SQL and no row would be read. The table is rebuilt without its key, so
/// that the crafted index is its only index and the order of the indexes does not matter.
#[test]
fn test_repair_with_crafted_column_name() {
    let damaged = Damaged::new();
    damaged.sql(
        r#"CREATE TABLE folder_images_new (
               folder_id INTEGER, image_id TEXT, "folder_id"" LIMIT 0 --" TEXT);
           INSERT INTO folder_images_new SELECT folder_id, image_id, NULL FROM folder_images;
           DROP TABLE folder_images;
           ALTER TABLE folder_images_new RENAME TO folder_images;
           CREATE INDEX crafted ON folder_images("folder_id"" LIMIT 0 --");"#,
    );
    let report = damaged.repair().unwrap();
    // Without escaping, no link would be read, and the repair would report all of them lost.
    assert!(report.is_complete(), "{report:?}");
    assert_eq!(report.photos, PHOTOS);
    let catalog = damaged.repaired();
    let links: i64 = catalog
        .conn
        .query_row("SELECT COUNT(*) FROM folder_images", [], |row| row.get(0))
        .unwrap();
    assert_eq!(links, PHOTOS as i64);
}

#[test]
fn test_links_are_read_from_their_index() {
    let damaged = Damaged::new();
    let conn = Connection::open(&damaged.path).unwrap();
    let find = "SELECT name FROM dbstat WHERE name LIKE '%folder_images%' LIMIT 1";
    let _: String = conn.query_row(find, [], |row| row.get(0)).unwrap();
    drop(conn);
    let mut pages = damaged.leaves("folder_images");
    if pages.is_empty() {
        pages = damaged.leaves("sqlite_autoindex_folder_images_1");
    }
    damaged.destroy(&pages[1..pages.len() - 1], 0xFF);
    assert!(find_damage(&damaged.path).unwrap().is_some());
    let report = damaged.repair().unwrap();
    assert!(report.is_complete(), "{report:?}");
}

#[test]
fn test_lost_folders_do_not_take_others_with_them() {
    let damaged = Damaged::new();
    damaged.sql("PRAGMA foreign_keys = OFF; DELETE FROM folders WHERE id = 1;");
    damaged.repair().unwrap();
    let catalog = damaged.repaired();
    let folder = "SELECT id, parent_id FROM folders WHERE name = 'Italy'";
    let folder: (i64, Option<i64>) = catalog
        .conn
        .query_row(folder, [], |row| Ok((row.get(0)?, row.get(1)?)))
        .unwrap();
    assert_eq!(folder, (FolderId(2).0, None));
}

#[test]
fn test_unreadable_values() {
    let damaged = Damaged::new();
    damaged.sql(
        "UPDATE images SET imported_at = 'x' WHERE filename = '0000.jpg';
         UPDATE images SET edit_graph = '{' WHERE filename IN ('0001.jpg', '0002.jpg', '0003.jpg');
         UPDATE history_entries SET edit_graph = '{'
             WHERE image_id = (SELECT id FROM images WHERE filename = '0002.jpg');
         UPDATE images SET edit_graph = CAST(x'FF' AS TEXT), history_position = 7
             WHERE filename = '0003.jpg';",
    );
    assert!(find_damage(&damaged.path).unwrap().is_some());
    let report = damaged.repair().unwrap();
    assert_eq!(report.lost_photos, 1);
    // The first one is in the history.
    assert_eq!(report.lost_edits, 2);
    assert_eq!(report.lost_others, 1);
    let catalog = damaged.repaired();
    for photo in catalog.list_images().unwrap() {
        let (_, graph) = catalog.get_image(photo.id).unwrap();
        let (log, position) = catalog.ensure_history(photo.id, &graph).unwrap();
        assert!(log.iter().any(|entry| entry.position == position));
    }
}

#[test]
fn test_older_catalogs_are_repaired_and_updated() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("old.lumcat");
    let conn = Connection::open(&path).unwrap();
    schema::initialize_version(&conn, 5).unwrap();
    let id = ImageId::new();
    let graph = EditGraph::new(id).to_json().unwrap();
    conn.execute(
        "INSERT INTO images (id, path, filename, width, height, format, file_hash, imported_at,
             edit_graph) VALUES (?1, '/a.jpg', 'a.jpg', 1, 1, 'jpg', 'a', ?2, ?3)",
        params![id.to_string(), Utc::now().to_rfc3339(), graph],
    )
    .unwrap();
    let to = dir.path().join("repaired");
    assert_eq!(repair_catalog(&path, &to).unwrap().photos, 1);
    // Without its number, this is the newest version with the same tables.
    conn.execute("DELETE FROM schema_version", []).unwrap();
    assert_eq!(version_of(&conn).unwrap(), 6);
    assert!(find_damage(&path).unwrap().is_some());
    assert_eq!(repair_catalog(&path, &to).unwrap().photos, 1);

    conn.execute("INSERT INTO schema_version VALUES (1000)", [])
        .unwrap();
    assert!(find_damage(&path).unwrap().is_none());
    let result = repair_catalog(&path, &to);
    assert!(matches!(
        result,
        Err(CatalogError::UnsupportedVersion { .. })
    ));
}

#[test]
fn test_damage_is_found_before_the_format_of_edits_is_updated() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("a.lumcat");
    let catalog = Catalog::create(&path).unwrap();
    let image = ImageRef::new("/a.jpg".into(), 1, 1, ImageFormat::Jpeg, "a".into());
    catalog.insert_image(&image).unwrap();
    let conn = Connection::open(&path).unwrap();
    conn.pragma_update(None, "user_version", 0).unwrap();
    assert!(find_damage(&path).unwrap().is_none());
    conn.execute("UPDATE images SET imported_at = 'x'", [])
        .unwrap();
    assert!(find_damage(&path).unwrap().is_some());
}

#[test]
fn test_hopeless_files() {
    let damaged = Damaged::new();
    damaged.destroy(&[1], 0);
    assert!(find_damage(&damaged.path).unwrap().is_some());
    assert!(damaged.repair().is_err());
    std::fs::write(&damaged.path, "").unwrap();
    assert!(find_damage(&damaged.path).unwrap().is_some());
    assert!(damaged.repair().is_err());

    let moved = reset_catalog(&damaged.path).unwrap().unwrap();
    assert!(moved.exists());
    assert!(find_damage(&damaged.path).unwrap().is_none());
    assert!(
        Catalog::open(&damaged.path)
            .unwrap()
            .list_images()
            .unwrap()
            .is_empty()
    );
    let names = std::fs::read_dir(damaged.dir.path()).unwrap().count();
    assert_eq!(names, 2, "nothing else is left");
}

/// Whatever is damaged, the result can be opened, or there is none.
#[test]
fn test_any_damage() {
    let damaged = Damaged::new();
    let original = std::fs::read(&damaged.path).unwrap();
    let pages = original.len() as u64 / 4096;
    let mut random = 12345_u64;
    let mut next = move |below: u64| {
        random = random
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1);
        (random >> 33) % below
    };
    let mut repaired = 0;
    for round in 0..40 {
        let mut content = original.clone();
        for _ in 0..=round % 4 {
            let start = (next(pages - 1) + 1) * 4096;
            // A whole page, or a few bytes.
            let (start, length) = match next(2) {
                0 => (start, 4096),
                _ => (start + next(4000), 24),
            };
            for byte in &mut content[start as usize..(start + length) as usize] {
                *byte = next(256) as u8;
            }
        }
        if round % 10 == 9 {
            content.truncate(content.len() * 2 / 3);
        }
        std::fs::write(&damaged.path, content).unwrap();
        if let Ok(report) = damaged.repair() {
            repaired += 1;
            assert!(report.photos > 0);
        }
    }
    assert!(repaired >= 30, "{repaired}");
}

/// A drive that cannot read a few places.
struct Failing {
    content: Cursor<Vec<u8>>,
    bad: std::ops::Range<u64>,
}

impl Read for Failing {
    fn read(&mut self, part: &mut [u8]) -> std::io::Result<usize> {
        if self.bad.contains(&self.content.position()) {
            return Err(Error::other("bad sector"));
        }
        self.content.read(part)
    }
}

impl Seek for Failing {
    fn seek(&mut self, to: SeekFrom) -> std::io::Result<u64> {
        self.content.seek(to)
    }
}

#[test]
fn test_failing_drive() {
    let copy = |bad| {
        let content = Cursor::new(vec![7; 40_000]);
        let mut source = Failing { content, bad };
        let mut target = Vec::new();
        copy_with_gaps(&mut source, 40_000, &mut target).map(|()| target)
    };
    let copied = copy(4096..8192).unwrap();
    assert_eq!(copied.len(), 40_000);
    assert_eq!(copied.iter().filter(|byte| **byte == 0).count(), 4096);
    assert!(copy(0..40_000).is_err());
}
