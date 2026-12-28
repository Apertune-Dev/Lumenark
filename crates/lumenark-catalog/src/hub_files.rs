//! Files of photos in shared projects (ADR-056): which are not here, and what was asked for.
//!
//! Files come from other computers through the Hub. `lumenark-services` transfers them.

use std::collections::HashMap;
use std::path::PathBuf;

use chrono::{DateTime, Utc};
use lumenark_core::{ImageFormat, ImageId, ImageRef, SharedFileKind};
use rusqlite::{OptionalExtension, Row, params};
use uuid::Uuid;

use crate::error::CatalogError;
use crate::galleries::{parse_id, time};
use crate::store::{Catalog, image_id};

/// A photo of somebody else whose original is not on this computer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AwaitedPhoto {
    pub project: Uuid,
    /// Its ID for all computers.
    pub record: Uuid,
    /// Whether a preview is here.
    pub has_preview: bool,
    /// Whether the photo was edited after the preview.
    pub is_outdated: bool,
    /// Whether the original comes, and not only a preview.
    pub gets_original: bool,
    /// Whether there cannot be a preview.
    pub is_video: bool,
    is_removed: bool,
}

impl AwaitedPhoto {
    /// A photo of which nothing is here.
    pub fn new(project: Uuid, record: Uuid, gets_original: bool) -> Self {
        Self {
            project,
            record,
            has_preview: false,
            is_outdated: false,
            gets_original,
            is_video: false,
            is_removed: false,
        }
    }

    pub fn needs_preview(&self) -> bool {
        !self.is_removed && !self.is_video && (!self.has_preview || self.is_outdated)
    }

    /// Whether another file is expected for it.
    pub fn is_waiting(&self) -> bool {
        self.needs_preview() || (self.gets_original && !self.is_removed)
    }
}

/// A file that this computer has asked the others for.
#[derive(Debug, Clone, PartialEq)]
pub struct SentFileRequest {
    /// Its ID in the Hub.
    pub id: Uuid,
    pub project: Uuid,
    pub record: Uuid,
    pub kind: SharedFileKind,
    pub asked_at: DateTime<Utc>,
}

/// A photo whose file others can get from this computer.
#[derive(Debug, Clone)]
pub struct SharedPhotoFile {
    pub image: ImageRef,
    /// Whether the edits here are those that everybody has.
    pub has_agreed_edits: bool,
}

/// A photo that came from others, with its file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceivedPhoto {
    pub image: ImageId,
    pub record: Uuid,
    /// Where the original is, or would be.
    pub path: PathBuf,
}

/// Previews show the edits up to the last change that the Hub had numbered.
const AWAITED: &str = "
    SELECT i.image_id, i.project_id, i.record_id, i.preview_seq, COALESCE(r.seq, 0),
        p.has_originals, m.format, i.is_removed
    FROM hub_items i
    JOIN hub_projects p ON p.id = i.project_id
    JOIN images m ON m.id = i.image_id
    LEFT JOIN hub_records r
        ON r.project_id = i.project_id AND r.record_id = i.record_id AND r.field = 'edits'
    WHERE i.file = 'missing'";

fn awaited_from_row(row: &Row) -> rusqlite::Result<(ImageId, String, String, AwaitedPhoto)> {
    let (shown, newest): (Option<i64>, i64) = (row.get(3)?, row.get(4)?);
    let is_removed: bool = row.get(7)?;
    let format = ImageFormat::from_extension(&row.get::<_, String>(6)?);
    let photo = AwaitedPhoto {
        has_preview: shown.is_some(),
        is_outdated: !is_removed && shown.is_some_and(|shown| shown < newest),
        is_video: format.is_some_and(|format| format.is_video()),
        is_removed,
        ..AwaitedPhoto::new(Uuid::nil(), Uuid::nil(), row.get(5)?)
    };
    Ok((
        image_id(&row.get::<_, String>(0)?)?,
        row.get(1)?,
        row.get(2)?,
        photo,
    ))
}

impl Catalog {
    /// All photos of others whose original is not here.
    pub fn awaited_photos(&self) -> Result<HashMap<ImageId, AwaitedPhoto>, CatalogError> {
        let mut statement = self.conn.prepare_cached(AWAITED)?;
        let mut photos = HashMap::new();
        for row in statement.query_map([], awaited_from_row)? {
            let (image, project, record, photo) = row?;
            let (project, record) = (parse_id(&project)?, parse_id(&record)?);
            let photo = AwaitedPhoto {
                project,
                record,
                ..photo
            };
            photos.insert(image, photo);
        }
        Ok(photos)
    }

    /// Photos of a project that came from others. Not those that the user had already, and not those
    /// that another shared project has as well.
    pub fn received_photos(&self, project: Uuid) -> Result<Vec<ReceivedPhoto>, CatalogError> {
        self.received(project, "AND (NOT is_removed OR removed_by IS NOT NULL)")
    }

    pub(crate) fn received(
        &self,
        project: Uuid,
        filter: &str,
    ) -> Result<Vec<ReceivedPhoto>, CatalogError> {
        let sql = format!(
            "SELECT i.image_id, i.record_id, path FROM hub_items i
             JOIN images ON images.id = i.image_id
             WHERE i.project_id = ?1 AND file != 'own' {filter}
                 AND NOT EXISTS (SELECT 1 FROM hub_items o JOIN hub_projects p ON p.id = o.project_id
                     WHERE o.image_id = i.image_id AND o.project_id != i.project_id
                         AND NOT o.is_removed AND NOT has_ended)
             ORDER BY path, variant"
        );
        let mut statement = self.conn.prepare_cached(&sql)?;
        let rows = statement.query_map([project.to_string()], |row| {
            Ok((
                image_id(&row.get::<_, String>(0)?)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;
        let mut photos = Vec::new();
        for row in rows {
            let (image, record, path) = row?;
            photos.push(ReceivedPhoto {
                image,
                record: parse_id(&record)?,
                path: path.into(),
            });
        }
        Ok(photos)
    }

    /// Files of a project that nobody was asked for yet, photo by photo in the order of the library,
    /// so that those on the screen come first. Photos that share a file need it once.
    pub fn files_to_ask_for(
        &self,
        project: Uuid,
    ) -> Result<Vec<(Uuid, SharedFileKind)>, CatalogError> {
        let sql = format!(
            "{AWAITED} AND i.project_id = ?1
             ORDER BY COALESCE(m.captured_at, m.imported_at) DESC, m.path, m.variant"
        );
        let mut statement = self.conn.prepare_cached(&sql)?;
        let rows = statement.query_map([project.to_string()], awaited_from_row)?;
        let sent = self.sent_file_requests(project)?;
        let mut files = Vec::new();
        for row in rows {
            let (image, _, record, photo) = row?;
            let record = parse_id(&record)?;
            let is_asked = |kind| sent.iter().any(|r| r.record == record && r.kind == kind);
            if photo.needs_preview() && !is_asked(SharedFileKind::Preview) {
                files.push((record, SharedFileKind::Preview));
            }
            if photo.gets_original
                && photo.is_waiting()
                && self.first_with_file(image)? == Some(record)
                && !is_asked(SharedFileKind::Original)
            {
                files.push((record, SharedFileKind::Original));
            }
        }
        Ok(files)
    }

    /// Several photos can use the file of an awaited one. Only this one asks for it.
    fn first_with_file(&self, image: ImageId) -> Result<Option<Uuid>, CatalogError> {
        let sql = "SELECT record_id FROM hub_items i
                   JOIN images m ON m.id = i.image_id
                   JOIN hub_projects p ON p.id = i.project_id
                   WHERE m.path = (SELECT path FROM images WHERE id = ?1)
                       AND file = 'missing' AND NOT is_removed AND has_originals AND NOT has_ended
                   ORDER BY m.variant, record_id LIMIT 1";
        let mut statement = self.conn.prepare_cached(sql)?;
        let record = statement.query_row([image.to_string()], |row| row.get::<_, String>(0));
        record.optional()?.map(|id| parse_id(&id)).transpose()
    }

    /// What this computer has asked for and not got yet, the oldest first.
    pub fn sent_file_requests(&self, project: Uuid) -> Result<Vec<SentFileRequest>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT id, project_id, record_id, kind, asked_at FROM hub_file_requests
             WHERE project_id = ?1 ORDER BY asked_at, id",
        )?;
        let rows = statement.query_map([project.to_string()], |row| {
            Ok([
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ])
        })?;
        rows.map(|row| sent_request(row?)).collect()
    }

    /// `None` if it was forgotten, or if its project is not shared any more.
    pub fn sent_file_request(&self, id: Uuid) -> Result<Option<SentFileRequest>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT id, project_id, record_id, kind, asked_at FROM hub_file_requests
             WHERE id = ?1",
        )?;
        let row = statement.query_row([id.to_string()], |row| {
            Ok([
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ])
        });
        row.optional()?.map(sent_request).transpose()
    }

    /// Whether the file is still of use here.
    pub fn is_file_needed(&self, request: &SentFileRequest) -> Result<bool, CatalogError> {
        let sql = format!("{AWAITED} AND i.project_id = ?1 AND i.record_id = ?2");
        let mut statement = self.conn.prepare_cached(&sql)?;
        let ids = [request.project.to_string(), request.record.to_string()];
        let photo = statement.query_row(ids, awaited_from_row).optional()?;
        Ok(photo.is_some_and(|(.., photo)| match request.kind {
            SharedFileKind::Original => photo.gets_original && !photo.is_removed,
            SharedFileKind::Preview => photo.needs_preview(),
        }))
    }

    /// Remember that the others were asked for a file.
    pub fn add_file_request(
        &self,
        id: Uuid,
        project: Uuid,
        record: Uuid,
        kind: SharedFileKind,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "INSERT OR REPLACE INTO hub_file_requests
                 (id, project_id, record_id, kind, edits_seq, asked_at)
             VALUES (?1, ?2, ?3, ?4, COALESCE((SELECT seq FROM hub_records
                 WHERE project_id = ?2 AND record_id = ?3 AND field = 'edits'), 0), ?5)",
            params![
                id.to_string(),
                project.to_string(),
                record.to_string(),
                serde_json::to_string(&kind)?,
                time(Utc::now())
            ],
        )?;
        Ok(())
    }

    pub fn forget_file_request(&self, id: Uuid) -> Result<(), CatalogError> {
        let sql = "DELETE FROM hub_file_requests WHERE id = ?1";
        self.conn.execute(sql, [id.to_string()])?;
        Ok(())
    }

    /// The preview that was asked for is here. Returns its photo.
    pub fn finish_preview(
        &self,
        request: &SentFileRequest,
    ) -> Result<Option<ImageId>, CatalogError> {
        let tx = self.write_transaction()?;
        let ids = [request.project.to_string(), request.record.to_string()];
        self.conn.execute(
            "UPDATE hub_items SET preview_seq =
                 (SELECT edits_seq FROM hub_file_requests WHERE id = ?3)
             WHERE project_id = ?1 AND record_id = ?2 AND file = 'missing'",
            params![ids[0], ids[1], request.id.to_string()],
        )?;
        self.forget_file_request(request.id)?;
        let image = self.image_of_record(&ids)?;
        tx.commit()?;
        Ok(image)
    }

    /// The original that was asked for is here. Returns all photos that use it.
    pub fn finish_original(&self, request: &SentFileRequest) -> Result<Vec<ImageId>, CatalogError> {
        let tx = self.write_transaction()?;
        let ids = [request.project.to_string(), request.record.to_string()];
        let mut images = Vec::new();
        if let Some(image) = self.image_of_record(&ids)? {
            let path = self.image(image)?.path;
            for image in self.list_variants(&path)? {
                self.conn.execute(
                    "UPDATE hub_items SET file = 'received', preview_seq = NULL
                     WHERE image_id = ?1 AND file = 'missing'",
                    [image.id.to_string()],
                )?;
                images.push(image.id);
            }
        }
        self.forget_file_request(request.id)?;
        tx.commit()?;
        Ok(images)
    }

    /// The photo of a request, if its original is still not here.
    pub fn awaited_file(
        &self,
        request: &SentFileRequest,
    ) -> Result<Option<ImageRef>, CatalogError> {
        let ids = [request.project.to_string(), request.record.to_string()];
        match self.image_of_record(&ids)? {
            Some(image) if self.check_has_original(image).is_err() => Ok(Some(self.image(image)?)),
            _ => Ok(None),
        }
    }

    fn image_of_record(&self, ids: &[String; 2]) -> Result<Option<ImageId>, CatalogError> {
        let sql = "SELECT image_id FROM hub_items JOIN images ON images.id = image_id
                   WHERE project_id = ?1 AND record_id = ?2";
        let mut statement = self.conn.prepare_cached(sql)?;
        let image = statement.query_row([&ids[0], &ids[1]], |row| {
            image_id(&row.get::<_, String>(0)?)
        });
        Ok(image.optional()?)
    }

    /// The photo that somebody asks for, if its original should be on this computer and it is
    /// still in the project.
    pub fn shared_photo_file(
        &self,
        project: Uuid,
        record: Uuid,
    ) -> Result<Option<SharedPhotoFile>, CatalogError> {
        let sql = "SELECT image_id, NOT EXISTS (
                       SELECT 1 FROM hub_records r WHERE r.project_id = i.project_id
                           AND r.record_id = i.record_id AND field = 'edits'
                           AND waiting IS NOT NULL
                       UNION ALL SELECT 1 FROM hub_conflicts c WHERE c.project_id = i.project_id
                           AND c.record_id = i.record_id AND field = 'edits')
                   FROM hub_items i JOIN images ON images.id = image_id
                   WHERE project_id = ?1 AND record_id = ?2 AND file != 'missing'
                       AND NOT is_removed";
        let mut statement = self.conn.prepare_cached(sql)?;
        let ids = [project.to_string(), record.to_string()];
        let found = statement.query_row(ids, |row| {
            Ok((image_id(&row.get::<_, String>(0)?)?, row.get(1)?))
        });
        let Some((image, has_agreed_edits)) = found.optional()? else {
            return Ok(None);
        };
        Ok(Some(SharedPhotoFile {
            image: self.image(image)?,
            has_agreed_edits,
        }))
    }

    /// Fail for photos that only have a preview here, or nothing. Edits need the original.
    pub(crate) fn check_has_original(&self, image: ImageId) -> Result<(), CatalogError> {
        let sql = "SELECT 1 FROM hub_items WHERE image_id = ?1 AND file = 'missing'";
        let is_awaited = self.conn.prepare_cached(sql)?.exists([image.to_string()])?;
        match is_awaited {
            true => Err(CatalogError::NoOriginal),
            false => Ok(()),
        }
    }
}

fn sent_request(
    [id, project, record, kind, asked_at]: [String; 5],
) -> Result<SentFileRequest, CatalogError> {
    let asked_at = DateTime::parse_from_rfc3339(&asked_at)
        .map_err(|e| CatalogError::Damaged(format!("{asked_at}: {e}")))?;
    Ok(SentFileRequest {
        id: parse_id(&id)?,
        project: parse_id(&project)?,
        record: parse_id(&record)?,
        kind: serde_json::from_str(&kind)?,
        asked_at: asked_at.with_timezone(&Utc),
    })
}
