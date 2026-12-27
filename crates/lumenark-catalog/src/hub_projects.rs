//! Projects that are shared through a Lumenark Hub (ADR-056): which there are, and their state.
//!
//! `hub_sync` has how changes are found, sent, and received.

use std::collections::{HashMap, HashSet};

use chrono::{DateTime, Utc};
use lumenark_core::{FolderId, ImageId, MemberRights, SharedChange, SharedField, SharedValue};
use rusqlite::{OptionalExtension, Row, params};
use uuid::Uuid;

use crate::error::CatalogError;
use crate::galleries::{parse_id, time};
use crate::store::{Catalog, image_id};
use crate::tree::FOLDERS;

/// A project that other computers have as well.
#[derive(Debug, Clone, PartialEq)]
pub struct SharedProject {
    /// Its ID in the Hub.
    pub id: Uuid,
    /// Address of the Hub.
    pub server: String,
    pub folder: FolderId,
    pub rights: MemberRights,
    /// Whether the others get originals, and not only previews.
    pub has_originals: bool,
    /// Whether removed photos take the files with them that others received.
    pub deletes_files: bool,
    /// The last change of the Hub that is here.
    pub cursor: i64,
    /// Whether the user has no access any more.
    pub has_ended: bool,
    pub synced_at: Option<DateTime<Utc>>,
}

/// What the Hub says about a project, and what can change at any time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SharedSettings {
    pub rights: MemberRights,
    pub has_originals: bool,
    pub deletes_files: bool,
}

impl SharedProject {
    pub fn settings(&self) -> SharedSettings {
        SharedSettings {
            rights: self.rights,
            has_originals: self.has_originals,
            deletes_files: self.deletes_files,
        }
    }
}

/// How much of a shared project is not synced.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SharedCounts {
    /// Photos and folders with changes that the Hub does not have.
    pub waiting: usize,
    pub conflicts: usize,
    /// Changes that the Hub refused.
    pub refused: usize,
    /// Photos whose edits need a newer version of the app.
    pub too_new: usize,
    /// Photos with an original or a preview that has not arrived.
    pub files: usize,
}

/// A photo that somebody else removed from a shared project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RemovedPhoto {
    /// Name of the other person.
    pub by: String,
    /// Whether it can get the edits and metadata again that it had before.
    pub can_restore: bool,
}

/// A value that was changed here and by somebody else, without knowing of each other.
#[derive(Debug, Clone, PartialEq)]
pub struct SharedConflict {
    pub project: Uuid,
    pub record: Uuid,
    pub image: ImageId,
    pub field: SharedField,
    pub mine: Option<SharedValue>,
    pub theirs: SharedChange,
}

const COLUMNS: &str = "id, server, folder_id, rights, has_originals, cursor, has_ended, synced_at,
    deletes_files";

impl Catalog {
    /// All shared projects whose folder still exists.
    pub fn shared_projects(&self) -> Result<Vec<SharedProject>, CatalogError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM hub_projects
             WHERE folder_id IN (SELECT id FROM folders) ORDER BY id"
        );
        let mut statement = self.conn.prepare_cached(&sql)?;
        let rows = statement.query_map([], StoredProject::read)?;
        rows.map(|row| row?.into_project()).collect()
    }

    /// `None` if it is not shared here, or if its folder was deleted.
    pub fn shared_project(&self, id: Uuid) -> Result<Option<SharedProject>, CatalogError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM hub_projects
             WHERE id = ?1 AND folder_id IN (SELECT id FROM folders)"
        );
        let mut statement = self.conn.prepare_cached(&sql)?;
        let row = statement.query_row([id.to_string()], StoredProject::read);
        row.optional()?.map(StoredProject::into_project).transpose()
    }

    /// Start to share a project that exists here. Everything in it waits for being sent then.
    pub fn share_project(
        &self,
        folder: FolderId,
        id: Uuid,
        server: &str,
        has_originals: bool,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let settings = SharedSettings {
            rights: MemberRights::Owner,
            has_originals,
            deletes_files: false,
        };
        self.insert_shared(folder, id, server, settings)?;
        tx.commit()?;
        Ok(())
    }

    /// Add a project that is shared already. It is empty until it is synced.
    pub fn join_project(
        &self,
        name: &str,
        id: Uuid,
        server: &str,
        settings: SharedSettings,
    ) -> Result<FolderId, CatalogError> {
        let tx = self.write_transaction()?;
        let folder = self.insert_project(name)?;
        self.insert_shared(folder, id, server, settings)?;
        // The name here can have a number, which is nothing that others need.
        self.keep_name(id)?;
        tx.commit()?;
        Ok(folder)
    }

    fn insert_shared(
        &self,
        folder: FolderId,
        id: Uuid,
        server: &str,
        settings: SharedSettings,
    ) -> Result<(), CatalogError> {
        // An earlier one can be left whose folder was deleted.
        self.conn.execute(
            "DELETE FROM hub_projects WHERE id = ?1
             AND folder_id NOT IN (SELECT id FROM folders)",
            [id.to_string()],
        )?;
        self.conn.execute(
            "INSERT INTO hub_projects
                 (id, server, folder_id, rights, has_originals, deletes_files)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                id.to_string(),
                server,
                folder.0,
                serde_json::to_string(&settings.rights)?,
                settings.has_originals,
                settings.deletes_files
            ],
        )?;
        self.conn.execute(
            "INSERT INTO hub_items (project_id, record_id, folder_id) VALUES (?1, ?1, ?2)",
            params![id.to_string(), folder.0],
        )?;
        Ok(())
    }

    /// Stop syncing a project here. It becomes a normal one, with everything in it.
    pub fn stop_sharing(&self, id: Uuid) -> Result<(), CatalogError> {
        let sql = "DELETE FROM hub_projects WHERE id = ?1";
        self.conn.execute(sql, [id.to_string()])?;
        Ok(())
    }

    /// Delete the folders of a project that was shared, if no photo is left in them.
    pub fn delete_empty_project(&self, folder: FolderId) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let folders = self.folders_of_project(folder.0)?;
        if self.photos_in(&folders)?.is_empty() {
            FOLDERS.delete(self, folder.0)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The Hub has confirmed that the user has no access any more.
    pub fn end_shared_project(&self, id: Uuid) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_projects SET has_ended = 1 WHERE id = ?1";
        self.conn.execute(sql, [id.to_string()])?;
        Ok(())
    }

    /// Store what the Hub says about a project.
    pub fn update_shared_project(
        &self,
        id: Uuid,
        settings: SharedSettings,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let Some(before) = self.shared_project(id)? else {
            return Ok(());
        };
        if before.rights != settings.rights {
            // What the user did with the earlier rights is sent, so that they hear about it if
            // the Hub does not accept it any more.
            self.collect(id)?;
        }
        tx.execute(
            "UPDATE hub_projects SET rights = ?2, has_originals = ?3, deletes_files = ?4
             WHERE id = ?1",
            params![
                id.to_string(),
                serde_json::to_string(&settings.rights)?,
                settings.has_originals,
                settings.deletes_files
            ],
        )?;
        if settings.rights.may_change_all() && !before.rights.may_change_all() {
            let sql = "UPDATE hub_outbox SET problem = NULL WHERE project_id = ?1";
            tx.execute(sql, [id.to_string()])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Everything was sent and received now.
    pub fn mark_synced(&self, id: Uuid) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_projects SET synced_at = ?2 WHERE id = ?1";
        self.conn
            .execute(sql, params![id.to_string(), time(Utc::now())])?;
        Ok(())
    }

    /// The projects with something that is not synced.
    pub fn shared_counts(&self) -> Result<HashMap<Uuid, SharedCounts>, CatalogError> {
        let mut counts: HashMap<_, SharedCounts> = HashMap::new();
        let mut count = |sql: &str, set: fn(&mut SharedCounts, usize)| {
            let mut statement = self.conn.prepare_cached(sql)?;
            let mut rows = statement.query([])?;
            while let Some(row) = rows.next()? {
                let project = parse_id(&row.get::<_, String>(0)?)?;
                set(
                    counts.entry(project).or_default(),
                    row.get::<_, u32>(1)? as usize,
                );
            }
            Ok::<_, CatalogError>(())
        };
        count(
            "SELECT project_id, COUNT(*) FROM (
                 SELECT project_id, record_id FROM hub_items
                 WHERE is_dirty AND (removed_by IS NULL)
                 UNION SELECT project_id, record_id FROM hub_outbox WHERE problem IS NULL
             ) GROUP BY project_id",
            |counts, count| counts.waiting = count,
        )?;
        count(
            "SELECT project_id, COUNT(*) FROM hub_conflicts GROUP BY project_id",
            |counts, count| counts.conflicts = count,
        )?;
        count(
            "SELECT project_id, COUNT(*) FROM hub_outbox WHERE problem IS NOT NULL
             GROUP BY project_id",
            |counts, count| counts.refused = count,
        )?;
        count(
            "SELECT project_id, COUNT(*) FROM hub_records
             WHERE waiting IS NOT NULL AND field = 'edits' GROUP BY project_id",
            |counts, count| counts.too_new = count,
        )?;
        for photo in self.awaited_photos()?.into_values() {
            if photo.is_waiting() {
                counts.entry(photo.project).or_default().files += 1;
            }
        }
        Ok(counts)
    }

    /// Photos that somebody edited with a version that this one cannot read. Edits of the user stay
    /// on this computer, and the user decides after an update.
    pub fn photos_with_newer_edits(&self) -> Result<HashSet<ImageId>, CatalogError> {
        self.shared_photos(
            "SELECT image_id FROM hub_items JOIN hub_records USING (project_id, record_id)
             WHERE field = 'edits' AND waiting IS NOT NULL AND image_id IS NOT NULL",
        )
    }

    fn shared_photos(&self, sql: &str) -> Result<HashSet<ImageId>, CatalogError> {
        let mut statement = self.conn.prepare_cached(sql)?;
        let rows = statement.query_map([], |row| image_id(&row.get::<_, String>(0)?))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// Photos of shared projects that somebody else removed. They stay here until the user removes
    /// them as well.
    pub fn removed_by_others(&self) -> Result<HashMap<ImageId, RemovedPhoto>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT image_id, removed_by, values_before IS NOT NULL FROM hub_items
             WHERE removed_by IS NOT NULL AND image_id IN (SELECT id FROM images)",
        )?;
        let rows = statement.query_map([], |row| {
            let removed = RemovedPhoto {
                by: row.get(1)?,
                can_restore: row.get(2)?,
            };
            Ok((image_id(&row.get::<_, String>(0)?)?, removed))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// All values that the user has to decide about, in the order of their photos.
    pub fn shared_conflicts(&self) -> Result<Vec<SharedConflict>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT project_id, record_id, image_id, field, theirs
             FROM hub_conflicts JOIN hub_items USING (project_id, record_id)
             WHERE image_id IN (SELECT id FROM images)
             ORDER BY project_id, record_id, field",
        )?;
        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                image_id(&row.get::<_, String>(2)?)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })?;
        let mut conflicts = Vec::new();
        for row in rows {
            let (project, record, image, field, theirs) = row?;
            let project = parse_id(&project)?;
            let Some(field) = SharedField::from_name(&field) else {
                continue;
            };
            conflicts.push(SharedConflict {
                project,
                record: parse_id(&record)?,
                image,
                mine: self.photo_value(project, &self.image(image)?, &field)?,
                field,
                theirs: serde_json::from_str(&theirs)?,
            });
        }
        Ok(conflicts)
    }
}

struct StoredProject {
    id: String,
    server: String,
    folder: i64,
    rights: String,
    has_originals: bool,
    cursor: i64,
    has_ended: bool,
    synced_at: Option<String>,
    deletes_files: bool,
}

impl StoredProject {
    fn read(row: &Row) -> rusqlite::Result<Self> {
        Ok(Self {
            id: row.get(0)?,
            server: row.get(1)?,
            folder: row.get(2)?,
            rights: row.get(3)?,
            has_originals: row.get(4)?,
            cursor: row.get(5)?,
            has_ended: row.get(6)?,
            synced_at: row.get(7)?,
            deletes_files: row.get(8)?,
        })
    }

    fn into_project(self) -> Result<SharedProject, CatalogError> {
        let synced_at = self.synced_at.map(|time| {
            let parsed = DateTime::parse_from_rfc3339(&time);
            parsed.map_err(|e| CatalogError::Damaged(format!("{time}: {e}")))
        });
        Ok(SharedProject {
            id: parse_id(&self.id)?,
            server: self.server,
            folder: FolderId(self.folder),
            rights: serde_json::from_str(&self.rights)?,
            has_originals: self.has_originals,
            deletes_files: self.deletes_files,
            cursor: self.cursor,
            has_ended: self.has_ended,
            synced_at: synced_at.transpose()?.map(|time| time.with_timezone(&Utc)),
        })
    }
}
