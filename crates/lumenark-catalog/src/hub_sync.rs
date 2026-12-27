//! Finding, sending, and receiving changes of shared projects (ADR-056).
//!
//! Nothing here knows how a change was made. Triggers mark photos and folders that could be
//! different, and [`Catalog::collect`] compares their values with those in `hub_records`:
//!
//! - `digest` is the value that the Hub has
//! - `applied` is what this computer had when both agreed. It is not always the same value, for
//!   example if a name is taken here. The user changed something if the value is different from it
//!
//! A change waits in `hub_outbox` until the Hub has confirmed it, with an ID that stays the same.
//! So it can be sent again after a lost answer. A value that was changed on both sides goes to
//! `hub_conflicts`, and neither is lost.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;

use chrono::{DateTime, Utc};
use lumenark_core::{
    ImageId, MemberRights, NewSharedChange, SharedChange, SharedField, SharedKind, SharedOutcome,
    SharedValue,
};
use rusqlite::{OptionalExtension, params, params_from_iter};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::CatalogError;
use crate::galleries::{parse_id, time};
use crate::hub_files::ReceivedPhoto;
use crate::hub_values::{Applied, FolderValue};
use crate::store::{Catalog, image_id};
use crate::tree::FOLDERS;

/// What is different after changes of others were received.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ReceivedChanges {
    /// Photos with other values, or that are new or gone.
    pub images: BTreeSet<Uuid>,
    /// Whether folders are different.
    pub has_folders: bool,
}

/// Changes of others in the order of the Hub.
pub struct Received<'a> {
    pub changes: &'a [SharedChange],
    /// The number of the last one.
    pub cursor: i64,
}

/// How others are received on this computer.
#[derive(Debug, Clone, Copy)]
pub struct ReceiveOptions<'a> {
    /// Where files go that are not here yet.
    pub files: &'a Path,
    /// A photo that the user is editing, so its edits must not be replaced.
    pub editing: Option<ImageId>,
}

/// A photo or folder of a project.
struct Item {
    record: Uuid,
    image: Option<ImageId>,
    folder: Option<i64>,
    /// By this computer or by others.
    is_removed: bool,
    /// Who removed it, if it was not this computer.
    removed_by: Option<String>,
    is_missing: bool,
    has_preview: bool,
}

/// A row of `hub_records`.
#[derive(Default)]
struct Agreed {
    seq: i64,
    revision: u32,
    digest: Option<String>,
    applied: Option<String>,
    waiting: Option<String>,
}

impl Catalog {
    /// The changes to send next, in their order. They stay in the outbox until
    /// [`Self::finish_sending`]. The Hub needs the cursor of the project with them. Those of the
    /// records and fields in `except` wait.
    pub fn next_changes(
        &self,
        project: Uuid,
        max_count: usize,
        max_bytes: usize,
        except: &HashSet<(Uuid, String)>,
    ) -> Result<Vec<NewSharedChange>, CatalogError> {
        let tx = self.write_transaction()?;
        self.collect(project)?;
        let mut changes = Vec::new();
        {
            // An own change that was not received yet would be a conflict with the next one.
            let mut statement = tx.prepare_cached(
                "SELECT o.id, o.record_id, kind, o.field, o.revision, o.value, time
                 FROM hub_outbox o JOIN hub_projects p ON p.id = o.project_id
                 LEFT JOIN hub_records r ON r.project_id = o.project_id
                     AND r.record_id = o.record_id AND r.field = o.field
                 WHERE o.project_id = ?1 AND problem IS NULL AND COALESCE(r.seq, 0) <= cursor
                 ORDER BY number LIMIT ?2",
            )?;
            let mut rows = statement.query(params![project.to_string(), max_count as i64])?;
            let mut bytes = 0;
            while let Some(row) = rows.next()? {
                let value: Option<String> = row.get(5)?;
                let record = parse_id(&row.get::<_, String>(1)?)?;
                let field = row.get(3)?;
                let key = (record, field);
                if except.contains(&key) {
                    continue;
                }
                let (record, field) = key;
                bytes += value.as_ref().map_or(0, String::len) + 500;
                if bytes > max_bytes && !changes.is_empty() {
                    break;
                }
                let kind: String = row.get(2)?;
                changes.push(NewSharedChange {
                    id: parse_id(&row.get::<_, String>(0)?)?,
                    record,
                    kind: serde_json::from_str(&kind)?,
                    field,
                    revision: row.get(4)?,
                    value: value.as_deref().map(serde_json::from_str).transpose()?,
                    time: parse_time(&row.get::<_, String>(6)?)?,
                });
            }
        }
        let mut statement = tx.prepare_cached("UPDATE hub_outbox SET is_sent = 1 WHERE id = ?1")?;
        for change in &changes {
            statement.execute([change.id.to_string()])?;
        }
        drop(statement);
        tx.commit()?;
        Ok(changes)
    }

    /// Store what the Hub did with changes.
    pub fn finish_sending(
        &self,
        project: Uuid,
        outcomes: &[(Uuid, SharedOutcome)],
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        for (id, outcome) in outcomes {
            match outcome {
                SharedOutcome::Accepted(seq) => {
                    self.accept(project, *id, *seq)?;
                }
                // The change of the others is received next, and compared then.
                SharedOutcome::Conflict => {
                    let sql = "DELETE FROM hub_outbox WHERE id = ?1 RETURNING record_id";
                    let mut statement = tx.prepare_cached(sql)?;
                    let record = statement.query_row([id.to_string()], |row| row.get(0));
                    if let Some(record) = record.optional()? {
                        self.mark_dirty(project, record)?;
                    }
                }
                SharedOutcome::Refused(problem) => {
                    let sql = "UPDATE hub_outbox SET problem = ?2 WHERE id = ?1";
                    tx.execute(sql, params![id.to_string(), problem])?;
                }
            }
        }
        tx.commit()?;
        Ok(())
    }

    /// Send changes again that the Hub refused, for example after the rights are different.
    pub fn retry_refused(&self, project: Uuid) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_outbox SET problem = NULL WHERE project_id = ?1";
        self.conn.execute(sql, [project.to_string()])?;
        Ok(())
    }

    /// Apply changes of others, and store that they are here, all or nothing. Changes that were
    /// received before are ignored.
    pub fn receive_changes(
        &self,
        project: Uuid,
        received: &Received,
        options: ReceiveOptions,
    ) -> Result<ReceivedChanges, CatalogError> {
        let tx = self.write_transaction()?;
        let mut report = ReceivedChanges::default();
        if self.shared_project(project)?.is_none() {
            return Ok(report);
        }
        // What the user did before must not be mixed with what others did.
        self.collect(project)?;
        for change in received.changes {
            self.receive(project, change, options, &mut report)?;
        }
        self.receive_waiting(project, options, &mut report)?;
        self.keep_in_project(project, &mut report)?;
        tx.execute(
            "UPDATE hub_projects SET cursor = MAX(cursor, ?2) WHERE id = ?1",
            params![project.to_string(), received.cursor],
        )?;
        tx.commit()?;
        Ok(report)
    }

    /// End a conflict. The value of the user is sent as a new change, or that of the others is
    /// used, and the other one stays in the history of the photo if it is about edits.
    pub fn resolve_conflict(
        &self,
        project: Uuid,
        record: Uuid,
        field: &SharedField,
        takes_theirs: bool,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let ids = params![project.to_string(), record.to_string(), field.name()];
        let theirs: Option<String> = tx
            .query_row(
                "DELETE FROM hub_conflicts WHERE project_id = ?1 AND record_id = ?2 AND field = ?3
                 RETURNING theirs",
                ids,
                |row| row.get(0),
            )
            .optional()?;
        let item = self.item(project, record)?;
        let image = item.and_then(|item| item.image);
        if let (Some(theirs), Some(image)) = (theirs, image)
            && takes_theirs
        {
            let theirs: SharedChange = serde_json::from_str(&theirs)?;
            let (value, author) = (theirs.value.as_ref(), &theirs.author);
            self.apply_photo_value(project, image, field, value, author)?;
            let mut agreed = self.agreed(project, record, field)?;
            let value = self.photo_value(project, &self.image(image)?, field)?;
            agreed.applied = field.digest(value.as_ref());
            self.set_agreed(project, record, field, &agreed)?;
        }
        self.mark_dirty(project, record.to_string())?;
        tx.commit()?;
        Ok(())
    }

    /// Give a photo that somebody else removed the edits and metadata again that it had before.
    pub fn restore_values(&self, image: ImageId) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let sql = "SELECT project_id, values_before FROM hub_items
                   WHERE image_id = ?1 AND values_before IS NOT NULL";
        let mut statement = tx.prepare(sql)?;
        let rows = statement.query_map([image.to_string()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for (project, values) in rows.collect::<Result<Vec<_>, _>>()? {
            let project = parse_id(&project)?;
            let values: Vec<(String, SharedValue)> = serde_json::from_str(&values)?;
            for (field, value) in values {
                if let Some(field) = SharedField::from_name(&field) {
                    self.apply_photo_value(project, image, &field, Some(&value), "")?;
                }
            }
        }
        drop(statement);
        let sql = "UPDATE hub_items SET values_before = NULL WHERE image_id = ?1";
        tx.execute(sql, [image.to_string()])?;
        self.keep_file(image)?;
        tx.commit()?;
        Ok(())
    }

    /// Whether something in a project could be different from what was sent.
    pub fn has_unsent_changes(&self, project: Uuid) -> Result<bool, CatalogError> {
        let sql = "SELECT EXISTS (SELECT 1 FROM hub_projects WHERE id = ?1 AND is_dirty)
                       OR EXISTS (SELECT 1 FROM hub_items WHERE project_id = ?1 AND is_dirty)
                       OR EXISTS (SELECT 1 FROM hub_outbox
                                  WHERE project_id = ?1 AND problem IS NULL)";
        let mut statement = self.conn.prepare_cached(sql)?;
        Ok(statement.query_row([project.to_string()], |row| row.get(0))?)
    }

    /// Put everything into the outbox that the user changed. Needs a transaction.
    pub(crate) fn collect(&self, project: Uuid) -> Result<(), CatalogError> {
        let Some(shared) = self.shared_project(project)? else {
            return Ok(());
        };
        let id = project.to_string();
        let sql = "UPDATE hub_projects SET is_dirty = 0 WHERE id = ?1 AND is_dirty";
        if self.conn.execute(sql, [&id])? > 0 {
            self.collect_items(project, shared.folder.0, shared.rights)?;
        }
        let sql = "UPDATE hub_items SET is_dirty = 0 WHERE project_id = ?1 AND is_dirty
                   RETURNING record_id, folder_id IS NULL";
        let mut statement = self.conn.prepare_cached(sql)?;
        let rows = statement.query_map([&id], |row| {
            Ok((row.get::<_, bool>(1)?, row.get::<_, String>(0)?))
        })?;
        let mut records = rows.collect::<Result<Vec<_>, _>>()?;
        // Others need folders before the photos in them.
        records.sort_unstable();
        for (_, record) in records {
            let record = parse_id(&record)?;
            if let Some(item) = self.item(project, record)? {
                self.collect_values(project, &item, shared.rights)?;
            }
        }
        Ok(())
    }

    /// Find photos and folders that were added to a project or removed from it.
    fn collect_items(
        &self,
        project: Uuid,
        root: i64,
        rights: MemberRights,
    ) -> Result<(), CatalogError> {
        let folders = self.folders_of_project(root)?;
        let photos = self.photos_in(&folders)?;
        let mut new_folders: BTreeSet<_> = folders.into_iter().collect();
        let mut new_photos: HashMap<_, _> = photos.into_iter().map(|id| (id, ())).collect();
        for item in self.items(project)? {
            let is_here = match (item.folder, item.image) {
                (Some(folder), _) => new_folders.remove(&folder),
                (None, Some(image)) => {
                    let is_here = new_photos.contains_key(&image);
                    if is_here && item.is_final() && self.knows_removal(project, item.record)? {
                        // The user brought it back. Others may still change the removed one, so
                        // it is a new photo for everybody.
                        self.detach(project, item.record)?;
                        continue;
                    }
                    new_photos.remove(&image);
                    is_here
                }
                (None, None) => false,
            };
            let sql = match (is_here, item.is_removed) {
                (false, false) => "is_removed = 1, is_dirty = 1",
                // Now also here, so it is new if the user adds it again.
                (false, true) if item.removed_by.is_some() => {
                    "removed_by = NULL, values_before = NULL"
                }
                (true, true) if item.is_final() => "is_removed = 0, is_dirty = 1",
                _ => continue,
            };
            let sql =
                format!("UPDATE hub_items SET {sql} WHERE project_id = ?1 AND record_id = ?2");
            let ids = [project.to_string(), item.record.to_string()];
            self.conn.execute(&sql, ids)?;
        }
        if !rights.may_change_all() {
            return Ok(());
        }
        for folder in new_folders {
            self.insert_item(project, Uuid::new_v4(), None, Some(folder), "own")?;
        }
        let mut new_photos: Vec<_> = new_photos.into_keys().collect();
        new_photos.sort_unstable_by_key(|image| image.0);
        for image in new_photos {
            self.insert_item(project, Uuid::new_v4(), Some(image), None, "own")?;
        }
        Ok(())
    }

    /// The virtual folders of a project and the project itself, without smart folders.
    pub(crate) fn folders_of_project(&self, root: i64) -> Result<Vec<i64>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "WITH RECURSIVE tree (id) AS (
                 SELECT ?1
                 UNION SELECT folders.id FROM folders JOIN tree ON parent_id = tree.id
                 WHERE rule IS NULL
             ) SELECT id FROM tree",
        )?;
        let ids = statement.query_map([root], |row| row.get(0))?;
        Ok(ids.collect::<Result<_, _>>()?)
    }

    fn collect_values(
        &self,
        project: Uuid,
        item: &Item,
        rights: MemberRights,
    ) -> Result<(), CatalogError> {
        let collect_value = |record, field: &SharedField, value, kind| {
            self.collect_value(project, record, field, value, kind, rights)
        };
        if item.removed_by.is_some() {
            return Ok(());
        }
        let record = item.record;
        let known = self.known_fields(project, record)?;
        if item.folder.is_some() {
            let field = folder_field(project, record);
            let value = self.folder_value(project, item)?;
            return collect_value(record, &field, value, SharedKind::Project);
        }
        if item.is_removed {
            // Nobody needs its other values any more.
            for field in known.iter().filter(|field| **field != SharedField::Record) {
                self.forget_changes(project, record, field)?;
            }
            let field = SharedField::Record;
            return collect_value(record, &field, None, SharedKind::Photo);
        }
        let Some(image) = item.image else {
            return Ok(());
        };
        let photo = self.image(image)?;
        let mut fields = self.photo_fields(project, image)?;
        let present: HashSet<_> = fields.iter().cloned().collect();
        // The rest was removed. Comments only are when the photo is.
        let is_gone = |field: &SharedField| {
            !present.contains(field) && !matches!(field, SharedField::Comment(_))
        };
        fields.extend(known.into_iter().filter(is_gone));
        for field in fields {
            let value = self.photo_value(project, &photo, &field)?;
            collect_value(record, &field, value, field.kind())?;
        }
        Ok(())
    }

    fn collect_value(
        &self,
        project: Uuid,
        record: Uuid,
        field: &SharedField,
        value: Option<SharedValue>,
        kind: SharedKind,
        rights: MemberRights,
    ) -> Result<(), CatalogError> {
        let digest = field.digest(value.as_ref());
        let agreed = self.agreed(project, record, field)?;
        if agreed.waiting.is_some() {
            return Ok(());
        }
        let ids = [project.to_string(), record.to_string(), field.name()];
        let is_same = digest == agreed.applied;
        let sql = "SELECT 1 FROM hub_conflicts
                   WHERE project_id = ?1 AND record_id = ?2 AND field = ?3";
        let mut statement = self.conn.prepare_cached(sql)?;
        if statement.exists(params_from_iter(&ids))? {
            // The user made the same change, so there is nothing to decide any more.
            if is_same {
                self.forget_changes(project, record, field)?;
            }
            return Ok(());
        }

        let sql = "SELECT is_sent AND problem IS NULL, digest FROM hub_outbox
                   WHERE project_id = ?1 AND record_id = ?2 AND field = ?3";
        let mut statement = self.conn.prepare_cached(sql)?;
        let waiting = statement.query_row(params_from_iter(&ids), |row| {
            Ok((row.get::<_, bool>(0)?, row.get::<_, Option<String>>(1)?))
        });
        match waiting.optional()? {
            // The Hub may have it already. What is different is found after its answer.
            Some((true, _)) => return Ok(()),
            Some((false, waiting)) if !is_same && waiting == digest => return Ok(()),
            Some(_) => {
                let sql = "DELETE FROM hub_outbox
                           WHERE project_id = ?1 AND record_id = ?2 AND field = ?3";
                self.conn.execute(sql, params_from_iter(&ids))?;
            }
            None => {}
        }
        // The user cannot do what the Hub would refuse. So this is something that only affects this
        // computer, for example that a keyword has another name, or that the photo was removed.
        if is_same || !rights.may_change(kind) {
            return Ok(());
        }
        let mut statement = self.conn.prepare_cached(
            "INSERT INTO hub_outbox
                 (id, project_id, record_id, field, kind, revision, value, digest, time)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )?;
        statement.execute(params![
            Uuid::new_v4().to_string(),
            ids[0],
            ids[1],
            ids[2],
            serde_json::to_string(&kind)?,
            agreed.revision + 1,
            value.as_ref().map(serde_json::to_string).transpose()?,
            digest,
            time(Utc::now()),
        ])?;
        Ok(())
    }

    /// The Hub has a change of this computer. Returns whether it was waiting for that.
    fn accept(&self, project: Uuid, id: Uuid, seq: Option<i64>) -> Result<bool, CatalogError> {
        let sql = "DELETE FROM hub_outbox WHERE id = ?1
                   RETURNING record_id, field, digest, revision";
        let mut statement = self.conn.prepare_cached(sql)?;
        let row = statement.query_row([id.to_string()], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, u32>(3)?,
            ))
        });
        let Some((record, name, digest, revision)) = row.optional()? else {
            return Ok(false);
        };
        let record = parse_id(&record)?;
        if let Some(field) = SharedField::from_name(&name) {
            let seq = seq.unwrap_or(self.agreed(project, record, &field)?.seq);
            let agreed = Agreed {
                seq,
                revision,
                applied: digest.clone(),
                digest,
                waiting: None,
            };
            self.set_agreed(project, record, &field, &agreed)?;
        }
        // The user can have changed it again in the meantime.
        self.mark_dirty(project, record.to_string())?;
        Ok(true)
    }

    fn receive(
        &self,
        project: Uuid,
        change: &SharedChange,
        options: ReceiveOptions,
        report: &mut ReceivedChanges,
    ) -> Result<(), CatalogError> {
        let Some(field) = SharedField::from_name(&change.field) else {
            // Something that only newer versions know. It is read again after an update.
            return self.set_waiting(project, change, &change.field);
        };
        let agreed = self.agreed(project, change.record, &field)?;
        if change.seq <= agreed.seq {
            return Ok(());
        }
        if self.accept(project, change.id, Some(change.seq))? {
            return Ok(());
        }
        self.receive_value(project, &field, change, agreed, options, report)
    }

    /// Values that could not be used when they arrived. Others can be the reason, or an earlier
    /// version of the app.
    fn receive_waiting(
        &self,
        project: Uuid,
        options: ReceiveOptions,
        report: &mut ReceivedChanges,
    ) -> Result<(), CatalogError> {
        let sql = "SELECT waiting FROM hub_records
                   WHERE project_id = ?1 AND waiting IS NOT NULL ORDER BY seq";
        let mut before = usize::MAX;
        loop {
            let mut statement = self.conn.prepare_cached(sql)?;
            let rows = statement.query_map([project.to_string()], |row| row.get::<_, String>(0))?;
            let waiting = rows.collect::<Result<Vec<_>, _>>()?;
            // One of them can be needed for another one.
            if waiting.len() >= before || waiting.is_empty() {
                return Ok(());
            }
            before = waiting.len();
            for change in waiting {
                let change: SharedChange = serde_json::from_str(&change)?;
                if let Some(field) = SharedField::from_name(&change.field) {
                    let mut agreed = self.agreed(project, change.record, &field)?;
                    // It was not compared yet.
                    agreed.digest = None;
                    self.receive_value(project, &field, &change, agreed, options, report)?;
                }
            }
        }
    }

    fn receive_value(
        &self,
        project: Uuid,
        field: &SharedField,
        change: &SharedChange,
        mut agreed: Agreed,
        options: ReceiveOptions,
        report: &mut ReceivedChanges,
    ) -> Result<(), CatalogError> {
        let record = change.record;
        let theirs = field.digest(change.value.as_ref());
        let is_same_as_before = agreed.seq > 0 && theirs == agreed.digest;
        agreed.seq = change.seq;
        agreed.revision += 1;
        agreed.digest.clone_from(&theirs);
        agreed.waiting = None;

        if matches!(field, SharedField::Folder | SharedField::Name) {
            if !is_same_as_before {
                self.forget_changes(project, record, field)?;
                if self.apply_folder(project, change)? == Applied::NotYet {
                    return self.set_waiting(project, change, &field.name());
                }
                report.has_folders = true;
                agreed.applied = theirs;
            }
            self.set_agreed(project, record, field, &agreed)?;
            if *field == SharedField::Name {
                self.keep_name(project)?;
            }
            return Ok(());
        }

        let item = self.item(project, record)?;
        if *field == SharedField::Record {
            return self.receive_photo(project, change, item, agreed, options, report);
        }
        let Some(item) = item else {
            return self.set_waiting(project, change, &field.name());
        };
        let Some(image) = item.image.filter(|_| !item.is_removed) else {
            return self.set_agreed(project, record, field, &agreed);
        };
        let photo = self.image(image)?;
        let mine = field.digest(self.photo_value(project, &photo, field)?.as_ref());
        if mine == theirs {
            agreed.applied = mine;
            self.forget_changes(project, record, field)?;
            return self.set_agreed(project, record, field, &agreed);
        }
        if is_same_as_before {
            return self.set_agreed(project, record, field, &agreed);
        }

        let is_editing = *field == SharedField::Edits && options.editing == Some(image);
        let is_unchanged = mine == agreed.applied && !is_editing;
        let is_merged = matches!(field, SharedField::Comment(_));
        if !is_unchanged
            && !is_merged
            && !field.is_presence()
            && (is_editing || self.can_send(project, record, field)?)
        {
            agreed.applied = theirs;
            self.set_agreed(project, record, field, &agreed)?;
            self.forget_changes(project, record, field)?;
            let sql = "INSERT INTO hub_conflicts (project_id, record_id, field, theirs)
                       VALUES (?1, ?2, ?3, ?4)";
            let theirs = serde_json::to_string(change)?;
            self.conn.execute(
                sql,
                params![
                    project.to_string(),
                    record.to_string(),
                    field.name(),
                    theirs
                ],
            )?;
            report.images.insert(image.0);
            return Ok(());
        }

        let (value, author) = (change.value.as_ref(), &change.author);
        if self.apply_photo_value(project, image, field, value, author)? == Applied::NotYet {
            return self.set_waiting(project, change, &field.name());
        }
        self.forget_changes(project, record, field)?;
        // Others need the result of merging as well. The rest is as they want it, even if it is
        // not stored in the same way here.
        agreed.applied = match is_merged {
            true => theirs,
            false => field.digest(
                self.photo_value(project, &self.image(image)?, field)?
                    .as_ref(),
            ),
        };
        self.set_agreed(project, record, field, &agreed)?;
        if is_merged {
            // The version here can be the newer one.
            self.mark_dirty(project, record.to_string())?;
        }
        report.images.insert(image.0);
        Ok(())
    }

    /// Whether what the user has for a value will be sent, or the Hub has refused it.
    fn can_send(
        &self,
        project: Uuid,
        record: Uuid,
        field: &SharedField,
    ) -> Result<bool, CatalogError> {
        let shared = self.shared_project(project)?;
        if shared.is_none_or(|shared| shared.rights.may_change(field.kind())) {
            return Ok(true);
        }
        let sql = "SELECT 1 FROM hub_outbox
                   WHERE project_id = ?1 AND record_id = ?2 AND field = ?3";
        let ids = [project.to_string(), record.to_string(), field.name()];
        Ok(self.conn.prepare_cached(sql)?.exists(ids)?)
    }

    /// Somebody added or removed a photo.
    fn receive_photo(
        &self,
        project: Uuid,
        change: &SharedChange,
        item: Option<Item>,
        mut agreed: Agreed,
        options: ReceiveOptions,
        report: &mut ReceivedChanges,
    ) -> Result<(), CatalogError> {
        let (record, field) = (change.record, SharedField::Record);
        agreed.applied.clone_from(&agreed.digest);
        let has_unsent = self.has_unsent_values(project, record)?;
        self.forget_changes(project, record, &field)?;
        let Some(value) = &change.value else {
            self.set_agreed(project, record, &field, &agreed)?;
            let Some(item) = item else {
                return Ok(());
            };
            if let Some(image) = item.image.filter(|_| !item.is_removed) {
                self.reset_photo(project, &item, image, &change.author)?;
                if change.deletes_files && !has_unsent && options.editing != Some(image) {
                    self.conn.execute(
                        "UPDATE hub_items SET deletes_files = 1
                         WHERE project_id = ?1 AND record_id = ?2 AND file != 'own'",
                        [project.to_string(), record.to_string()],
                    )?;
                }
                report.images.insert(image.0);
            }
            return Ok(());
        };

        if item.is_some() {
            return self.set_agreed(project, record, &field, &agreed);
        }
        if let Some(removed) = self.removed_photo(project, value)? {
            // Somebody took back that they removed it.
            self.replace_item(project, &removed, record)?;
            self.set_agreed(project, record, &field, &agreed)?;
            report.images.extend(removed.image.map(|image| image.0));
            return Ok(());
        }
        let Some((image, file)) = self.insert_shared_photo(value, options.files)? else {
            return self.set_waiting(project, change, &field.name());
        };
        self.insert_item(project, record, Some(image), None, file)?;
        self.set_agreed(project, record, &field, &agreed)?;
        report.images.insert(image.0);
        // It has nothing that the user has done.
        match self.item(project, record)? {
            Some(item) => self.agree_with_all(project, &item),
            None => Ok(()),
        }
    }

    /// Whether the user has changed something about a photo that the others do not know.
    fn has_unsent_values(&self, project: Uuid, record: Uuid) -> Result<bool, CatalogError> {
        let sql = "SELECT EXISTS (SELECT 1 FROM hub_outbox
                                  WHERE project_id = ?1 AND record_id = ?2)
                       OR EXISTS (SELECT 1 FROM hub_conflicts
                                  WHERE project_id = ?1 AND record_id = ?2)";
        let ids = [project.to_string(), record.to_string()];
        let mut statement = self.conn.prepare_cached(sql)?;
        Ok(statement.query_row(ids, |row| row.get(0))?)
    }

    /// Photos with received files that somebody removed for everyone. Not those that the user has
    /// changed since then, which stay from now on.
    pub fn photos_to_delete(&self, project: Uuid) -> Result<Vec<ReceivedPhoto>, CatalogError> {
        let tx = self.write_transaction()?;
        let marked = self.received(project, "AND deletes_files AND removed_by IS NOT NULL")?;
        let mut photos = Vec::new();
        for photo in marked {
            if self.is_as_agreed(project, &photo)? {
                photos.push(photo);
            } else {
                self.keep_file(photo.image)?;
            }
        }
        tx.commit()?;
        Ok(photos)
    }

    /// Whether the user has not changed a photo since it was removed.
    fn is_as_agreed(&self, project: Uuid, photo: &ReceivedPhoto) -> Result<bool, CatalogError> {
        let mut fields = self.photo_fields(project, photo.image)?;
        fields.extend(self.known_fields(project, photo.record)?);
        let image = self.image(photo.image)?;
        for field in fields {
            if matches!(field, SharedField::Record | SharedField::InFolder(_)) {
                continue;
            }
            let agreed = self.agreed(project, photo.record, &field)?;
            let value = self.photo_value(project, &image, &field)?;
            if agreed.waiting.is_none() && field.digest(value.as_ref()) != agreed.applied {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Do not delete the file of a photo any more that somebody else removed.
    fn keep_file(&self, image: ImageId) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_items SET deletes_files = 0 WHERE image_id = ?1";
        self.conn.execute(sql, [image.to_string()])?;
        Ok(())
    }

    /// Changes that the Hub refused stay on this computer, and are not tried again.
    pub fn keep_refused_here(&self, project: Uuid) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let sql = "DELETE FROM hub_outbox WHERE project_id = ?1 AND problem IS NOT NULL
                   RETURNING record_id, field, digest";
        let mut statement = tx.prepare(sql)?;
        let rows = statement.query_map([project.to_string()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?))
        })?;
        for row in rows.collect::<Result<Vec<_>, _>>()? {
            let (record, field, digest): (String, String, Option<String>) = row;
            if let Some(field) = SharedField::from_name(&field) {
                let record = parse_id(&record)?;
                let mut agreed = self.agreed(project, record, &field)?;
                agreed.applied = digest;
                self.set_agreed(project, record, &field, &agreed)?;
            }
        }
        drop(statement);
        tx.commit()?;
        Ok(())
    }

    /// A photo with this file that somebody else removed, and that is still here.
    fn removed_photo(
        &self,
        project: Uuid,
        value: &SharedValue,
    ) -> Result<Option<Item>, CatalogError> {
        let hash = value
            .details
            .as_ref()
            .and_then(|file| file["hash"].as_str());
        let sql = "SELECT record_id FROM hub_items JOIN images ON images.id = image_id
                   WHERE project_id = ?1 AND removed_by IS NOT NULL AND file_hash = ?2
                   ORDER BY variant LIMIT 1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let ids = params![project.to_string(), hash];
        let record = statement.query_row(ids, |row| row.get::<_, String>(0));
        match record.optional()? {
            Some(record) => self.item(project, parse_id(&record)?),
            None => Ok(None),
        }
    }

    /// Let a photo that was removed be another record. What the user has done with it since then
    /// is a change for the new one.
    fn replace_item(&self, project: Uuid, item: &Item, record: Uuid) -> Result<(), CatalogError> {
        let Some(image) = item.image else {
            return Ok(());
        };
        let file = if item.is_missing { "missing" } else { "own" };
        self.insert_item(project, record, Some(image), None, file)?;
        self.conn.execute(
            "UPDATE hub_items SET file = (SELECT file FROM hub_items
                 WHERE project_id = ?1 AND record_id = ?2)
             WHERE project_id = ?1 AND record_id = ?3",
            [
                project.to_string(),
                item.record.to_string(),
                record.to_string(),
            ],
        )?;
        for field in self.known_fields(project, item.record)? {
            match &field {
                SharedField::Record | SharedField::Comment(_) => {}
                // The new one says where it is.
                SharedField::InFolder(folder) => {
                    if let Some(folder) = self.shared_folder(project, *folder)? {
                        self.unlink(folder, image)?;
                    }
                }
                field => {
                    let agreed = Agreed {
                        applied: self.agreed(project, item.record, field)?.applied,
                        ..Agreed::default()
                    };
                    self.set_agreed(project, record, field, &agreed)?;
                }
            }
        }
        self.detach(project, item.record)
    }

    /// A removed record has no photo here any more.
    fn detach(&self, project: Uuid, record: Uuid) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_items SET is_removed = 1, removed_by = NULL, values_before = NULL,
                       image_id = NULL
                   WHERE project_id = ?1 AND record_id = ?2";
        self.conn
            .execute(sql, [project.to_string(), record.to_string()])?;
        Ok(())
    }

    /// Whether the Hub could have got that this computer removed a photo.
    fn knows_removal(&self, project: Uuid, record: Uuid) -> Result<bool, CatalogError> {
        let ids = [project.to_string(), record.to_string()];
        let sql = "SELECT 1 FROM hub_outbox
                   WHERE project_id = ?1 AND record_id = ?2 AND field = '' AND is_sent";
        let is_sent = self.conn.prepare_cached(sql)?.exists(ids)?;
        let agreed = self.agreed(project, record, &SharedField::Record)?;
        Ok(is_sent || (agreed.seq > 0 && agreed.applied.is_none()))
    }

    /// Somebody removed a photo. It stays here, but what was shared about it is taken back.
    fn reset_photo(
        &self,
        project: Uuid,
        item: &Item,
        image: ImageId,
        author: &str,
    ) -> Result<(), CatalogError> {
        let ids = [project.to_string(), item.record.to_string()];
        for table in ["hub_outbox", "hub_conflicts"] {
            let sql = format!("DELETE FROM {table} WHERE project_id = ?1 AND record_id = ?2");
            self.conn.execute(&sql, params_from_iter(&ids))?;
        }
        let author = if author.is_empty() { "?" } else { author };
        if item.is_missing && !item.has_preview {
            // There is nothing to keep without any picture.
            let sql = "DELETE FROM images WHERE id = ?1";
            self.conn.execute(sql, [image.to_string()])?;
            return self.detach(project, item.record);
        }
        let before = self.reset_values(project, image, author)?;
        let before: Vec<_> = before.iter().map(|(f, value)| (f.name(), value)).collect();
        self.conn.execute(
            "UPDATE hub_items SET is_removed = 1, removed_by = ?3, values_before = ?4, is_dirty = 0
             WHERE project_id = ?1 AND record_id = ?2",
            params![ids[0], ids[1], author, serde_json::to_string(&before)?],
        )?;
        self.agree_with_all(project, item)
    }

    /// Take back what the others knew about a photo. Returns what it was.
    fn reset_values(
        &self,
        project: Uuid,
        image: ImageId,
        author: &str,
    ) -> Result<Vec<(SharedField, SharedValue)>, CatalogError> {
        let photo = self.image(image)?;
        let mut before = Vec::new();
        for field in self.photo_fields(project, image)? {
            let is_reset = !matches!(
                field,
                SharedField::Record
                    | SharedField::InFolder(_)
                    | SharedField::Comment(_)
                    | SharedField::CaptureTime
            );
            if is_reset && let Some(value) = self.photo_value(project, &photo, &field)? {
                before.push((field, value));
            }
        }
        for (field, _) in &before {
            self.apply_photo_value(project, image, field, None, author)?;
        }
        Ok(before)
    }

    /// Treat all values that a photo has now as known to the others.
    fn agree_with_all(&self, project: Uuid, item: &Item) -> Result<(), CatalogError> {
        let Some(image) = item.image else {
            return Ok(());
        };
        let photo = self.image(image)?;
        let mut fields = self.photo_fields(project, image)?;
        fields.extend(self.known_fields(project, item.record)?);
        for field in fields {
            if field == SharedField::Record {
                continue;
            }
            let mut agreed = self.agreed(project, item.record, &field)?;
            if agreed.waiting.is_none() {
                let value = self.photo_value(project, &photo, &field)?;
                agreed.applied = field.digest(value.as_ref());
                self.set_agreed(project, item.record, &field, &agreed)?;
            }
        }
        Ok(())
    }

    /// Put photos into the project itself that others only have in folders that are not here.
    /// The others do the same, so this is not sent.
    fn keep_in_project(
        &self,
        project: Uuid,
        report: &mut ReceivedChanges,
    ) -> Result<(), CatalogError> {
        let Some(shared) = self.shared_project(project)? else {
            return Ok(());
        };
        self.remove_substitutes(project, shared.folder.0)?;
        let photos = self.photos_in(&self.folders_of_project(shared.folder.0)?)?;
        let photos: HashSet<_> = photos.into_iter().collect();
        for item in self.items(project)? {
            let is_kept = !item.is_removed || item.removed_by.is_some();
            let Some(image) = item
                .image
                .filter(|image| is_kept && !photos.contains(image))
            else {
                continue;
            };
            if self.image(image).is_err() {
                continue;
            }
            FOLDERS.link(self, shared.folder.0, &[image])?;
            let field = SharedField::InFolder(project);
            let mut agreed = self.agreed(project, item.record, &field)?;
            agreed.applied = field.digest(Some(&SharedValue::new(true)));
            agreed.digest = None;
            self.set_agreed(project, item.record, &field, &agreed)?;
            report.images.insert(image.0);
        }
        Ok(())
    }

    /// Undo [`Self::keep_in_project`] for photos that are in another folder now.
    fn remove_substitutes(&self, project: Uuid, root: i64) -> Result<(), CatalogError> {
        let field = SharedField::InFolder(project);
        let mut statement = self.conn.prepare_cached(
            "SELECT record_id, image_id FROM hub_records JOIN hub_items
                 USING (project_id, record_id)
             WHERE project_id = ?1 AND field = ?2 AND digest IS NULL AND applied IS NOT NULL
                 AND NOT is_removed AND image_id IS NOT NULL",
        )?;
        let rows = statement.query_map([project.to_string(), field.name()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
        })?;
        for (record, image) in rows.collect::<Result<Vec<_>, _>>()? {
            let (record, image) = (parse_id(&record)?, image_id(&image)?);
            let folders = self.shared_folders_of(project, image)?;
            if folders.iter().any(|folder| *folder != project) {
                self.unlink(root, image)?;
                let mut agreed = self.agreed(project, record, &field)?;
                agreed.applied = None;
                self.set_agreed(project, record, &field, &agreed)?;
            }
        }
        Ok(())
    }

    /// The name of the project here can have a number, which the others do not need.
    pub(crate) fn keep_name(&self, project: Uuid) -> Result<(), CatalogError> {
        if let Some(item) = self.item(project, project)? {
            let mut agreed = self.agreed(project, project, &SharedField::Name)?;
            let value = self.folder_value(project, &item)?;
            agreed.applied = SharedField::Name.digest(value.as_ref());
            self.set_agreed(project, project, &SharedField::Name, &agreed)?;
        }
        Ok(())
    }

    fn folder_value(
        &self,
        project: Uuid,
        item: &Item,
    ) -> Result<Option<SharedValue>, CatalogError> {
        let Some(folder) = item.folder.filter(|_| !item.is_removed) else {
            return Ok(None);
        };
        let name = FOLDERS.name(self, folder)?;
        if item.record == project {
            return Ok(Some(SharedValue::new(name)));
        }
        let parent = FOLDERS.parent(self, folder)?;
        let parent = parent.map(|parent| self.record_of_folder(project, parent));
        let parent = parent.transpose()?.flatten().unwrap_or(project);
        let value = serde_json::to_value(FolderValue { name, parent })?;
        Ok(Some(SharedValue::new(value)))
    }

    fn record_of_folder(&self, project: Uuid, folder: i64) -> Result<Option<Uuid>, CatalogError> {
        let sql = "SELECT record_id FROM hub_items WHERE project_id = ?1 AND folder_id = ?2";
        let mut statement = self.conn.prepare_cached(sql)?;
        let ids = params![project.to_string(), folder];
        let record = statement.query_row(ids, |row| row.get::<_, String>(0));
        record
            .optional()?
            .map(|record| parse_id(&record))
            .transpose()
    }

    /// Create, rename, move, or delete a folder like somebody else.
    fn apply_folder(&self, project: Uuid, change: &SharedChange) -> Result<Applied, CatalogError> {
        let record = change.record;
        let known = self.shared_folder(project, record)?;
        let Some(root) = self.shared_folder(project, project)? else {
            return Ok(Applied::NotYet);
        };
        if change.field == SharedField::Name.name() {
            let name = change.value.as_ref().and_then(|value| value.value.as_str());
            let name = name.map(str::trim).filter(|name| !name.is_empty());
            if let Some(name) = name
                && FOLDERS.name(self, root)? != name
            {
                let name = FOLDERS.free_name_for(self, Some(root), None, name)?;
                let sql = "UPDATE folders SET name = ?1 WHERE id = ?2";
                self.conn.execute(sql, params![name, root])?;
            }
            return Ok(Applied::Yes);
        }
        let ids = [project.to_string(), record.to_string()];
        let Some(value) = &change.value else {
            if let Some(folder) = known.filter(|folder| *folder != root) {
                // What others did not know about stays.
                for child in FOLDERS.children(self, folder)? {
                    let name = FOLDERS.free_name(self, Some(root), &FOLDERS.name(self, child)?)?;
                    let sql = "UPDATE folders SET parent_id = ?1, name = ?2 WHERE id = ?3";
                    self.conn.execute(sql, params![root, name, child])?;
                }
                FOLDERS.delete(self, folder)?;
            }
            let sql = "UPDATE hub_items SET is_removed = 1, is_dirty = 0
                       WHERE project_id = ?1 AND record_id = ?2";
            self.conn.execute(sql, params_from_iter(&ids))?;
            return Ok(Applied::Yes);
        };
        let Ok(value) = FolderValue::deserialize(&value.value) else {
            return Ok(Applied::NotYet);
        };
        let Some(mut parent) = self.shared_folder(project, value.parent)? else {
            return Ok(Applied::NotYet);
        };
        if let Some(folder) = known
            && FOLDERS.contains(self, folder, parent)?
        {
            // Two people moved folders into each other.
            parent = root;
        }
        let name = self.name_for(project, record, known, parent, &value.name)?;
        match known {
            Some(folder) => {
                let sql = "UPDATE folders SET parent_id = ?1, name = ?2 WHERE id = ?3";
                self.conn.execute(sql, params![parent, name, folder])?;
            }
            None => {
                let folder = FOLDERS.insert(self, Some(parent), &name)?;
                let sql = "DELETE FROM hub_items WHERE project_id = ?1 AND record_id = ?2";
                self.conn.execute(sql, params_from_iter(&ids))?;
                self.insert_item(project, record, None, Some(folder), "own")?;
            }
        }
        Ok(Applied::Yes)
    }

    /// The name for a folder of others. If it is taken, all computers rename the same one.
    fn name_for(
        &self,
        project: Uuid,
        record: Uuid,
        folder: Option<i64>,
        parent: i64,
        name: &str,
    ) -> Result<String, CatalogError> {
        let other = FOLDERS.find(self, Some(parent), name)?;
        let Some(other) = other.filter(|other| Some(*other) != folder) else {
            return Ok(name.to_string());
        };
        let free = FOLDERS.free_name(self, Some(parent), name)?;
        let other_record = self.record_of_folder(project, other)?;
        if other_record.is_some_and(|other| other < record) {
            return Ok(free);
        }
        let sql = "UPDATE folders SET name = ?1 WHERE id = ?2";
        self.conn.execute(sql, params![free, other])?;
        Ok(name.to_string())
    }

    fn insert_item(
        &self,
        project: Uuid,
        record: Uuid,
        image: Option<ImageId>,
        folder: Option<i64>,
        file: &str,
    ) -> Result<(), CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "INSERT INTO hub_items (project_id, record_id, image_id, folder_id, file)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        let image = image.map(|image| image.to_string());
        let ids = (project.to_string(), record.to_string());
        statement.execute(params![ids.0, ids.1, image, folder, file])?;
        Ok(())
    }

    fn items(&self, project: Uuid) -> Result<Vec<Item>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT record_id, image_id, folder_id, is_removed, removed_by, file = 'missing',
                 preview_seq IS NOT NULL
             FROM hub_items WHERE project_id = ?1",
        )?;
        let rows = statement.query_map([project.to_string()], Item::read)?;
        rows.map(|row| row?).collect()
    }

    fn item(&self, project: Uuid, record: Uuid) -> Result<Option<Item>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT record_id, image_id, folder_id, is_removed, removed_by, file = 'missing',
                 preview_seq IS NOT NULL
             FROM hub_items WHERE project_id = ?1 AND record_id = ?2",
        )?;
        let ids = [project.to_string(), record.to_string()];
        statement.query_row(ids, Item::read).optional()?.transpose()
    }

    fn mark_dirty(&self, project: Uuid, record: String) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_items SET is_dirty = 1 WHERE project_id = ?1 AND record_id = ?2";
        let mut statement = self.conn.prepare_cached(sql)?;
        statement.execute([project.to_string(), record])?;
        Ok(())
    }

    /// The fields of a record that the others know, or that wait for being sent to them.
    fn known_fields(&self, project: Uuid, record: Uuid) -> Result<Vec<SharedField>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT field FROM hub_records WHERE project_id = ?1 AND record_id = ?2
             UNION SELECT field FROM hub_outbox WHERE project_id = ?1 AND record_id = ?2",
        )?;
        let ids = [project.to_string(), record.to_string()];
        let names = statement.query_map(ids, |row| row.get::<_, String>(0))?;
        let names = names.collect::<Result<Vec<_>, _>>()?;
        let fields = names.iter().filter_map(|name| SharedField::from_name(name));
        Ok(fields.collect())
    }

    fn agreed(
        &self,
        project: Uuid,
        record: Uuid,
        field: &SharedField,
    ) -> Result<Agreed, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT seq, revision, digest, applied, waiting FROM hub_records
             WHERE project_id = ?1 AND record_id = ?2 AND field = ?3",
        )?;
        let ids = [project.to_string(), record.to_string(), field.name()];
        let agreed = statement.query_row(ids, |row| {
            Ok(Agreed {
                seq: row.get(0)?,
                revision: row.get(1)?,
                digest: row.get(2)?,
                applied: row.get(3)?,
                waiting: row.get(4)?,
            })
        });
        Ok(agreed.optional()?.unwrap_or_default())
    }

    fn set_agreed(
        &self,
        project: Uuid,
        record: Uuid,
        field: &SharedField,
        agreed: &Agreed,
    ) -> Result<(), CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "INSERT OR REPLACE INTO hub_records
                 (project_id, record_id, field, seq, revision, digest, applied, waiting)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        )?;
        statement.execute(params![
            project.to_string(),
            record.to_string(),
            field.name(),
            agreed.seq,
            agreed.revision,
            agreed.digest,
            agreed.applied,
            agreed.waiting,
        ])?;
        Ok(())
    }

    /// Keep a value of others that cannot be used now. Nothing is sent for it until then.
    fn set_waiting(
        &self,
        project: Uuid,
        change: &SharedChange,
        field: &str,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT INTO hub_records (project_id, record_id, field, seq, revision, waiting)
             VALUES (?1, ?2, ?3, ?4, 1, ?5)
             ON CONFLICT DO UPDATE SET seq = ?4, revision = revision + 1, waiting = ?5
             WHERE seq <= ?4",
            params![
                project.to_string(),
                change.record.to_string(),
                field,
                change.seq,
                serde_json::to_string(change)?
            ],
        )?;
        Ok(())
    }

    /// Nothing about a value has to be sent or decided any more.
    fn forget_changes(
        &self,
        project: Uuid,
        record: Uuid,
        field: &SharedField,
    ) -> Result<(), CatalogError> {
        let ids = [project.to_string(), record.to_string(), field.name()];
        for table in ["hub_outbox", "hub_conflicts"] {
            let sql = format!(
                "DELETE FROM {table} WHERE project_id = ?1 AND record_id = ?2 AND field = ?3"
            );
            self.conn
                .prepare_cached(&sql)?
                .execute(params_from_iter(&ids))?;
        }
        Ok(())
    }
}

impl Item {
    /// Removed by this computer, or by others and here as well.
    fn is_final(&self) -> bool {
        self.is_removed && self.removed_by.is_none()
    }

    fn read(row: &rusqlite::Row) -> rusqlite::Result<Result<Self, CatalogError>> {
        let record: String = row.get(0)?;
        let image: Option<String> = row.get(1)?;
        let item = Self {
            record: Uuid::nil(),
            image: image.map(|image| image_id(&image)).transpose()?,
            folder: row.get(2)?,
            is_removed: row.get(3)?,
            removed_by: row.get(4)?,
            is_missing: row.get(5)?,
            has_preview: row.get(6)?,
        };
        Ok(parse_id(&record).map(|record| Self { record, ..item }))
    }
}

/// Folders have one value. The project itself only has a name.
fn folder_field(project: Uuid, record: Uuid) -> SharedField {
    if record == project {
        SharedField::Name
    } else {
        SharedField::Folder
    }
}

fn parse_time(text: &str) -> Result<DateTime<Utc>, CatalogError> {
    let time = DateTime::parse_from_rfc3339(text);
    let time = time.map_err(|e| CatalogError::Damaged(format!("{text}: {e}")))?;
    Ok(time.with_timezone(&Utc))
}
