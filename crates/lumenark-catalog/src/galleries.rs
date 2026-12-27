//! Galleries of a Lumenark Hub, and which photos are in them (ADR-056).
//!
//! The Hub cannot list the photos of a gallery, so this is the only connection between its photos
//! and those of the library. It is also the queue: what waits here is sent, also after a restart.
//!
//! Photos that were removed from the library stay here, because their pictures are still published.

use chrono::{DateTime, Utc};
use lumenark_core::{
    Gallery, GalleryPhoto, GalleryPhotoState, GalleryState, ImageId, WatermarkConfig,
};
use rusqlite::{OptionalExtension, Row, params};
use uuid::Uuid;

use crate::error::CatalogError;
use crate::store::Catalog;

/// Everything of a gallery that is not needed for finding it is stored as JSON in `details`.
const COLUMNS: &str = "details, state, problem, collection_id, share_id, link, has_all_feedback";

impl Catalog {
    /// All galleries, the newest first.
    pub fn galleries(&self) -> Result<Vec<Gallery>, CatalogError> {
        let sql = format!("SELECT {COLUMNS} FROM hub_galleries ORDER BY created_at DESC, id");
        let mut statement = self.conn.prepare(&sql)?;
        let rows = statement.query_map([], StoredGallery::read)?;
        rows.map(|row| row?.into_gallery()).collect()
    }

    pub fn gallery(&self, id: Uuid) -> Result<Option<Gallery>, CatalogError> {
        let sql = format!("SELECT {COLUMNS} FROM hub_galleries WHERE id = ?1");
        let mut statement = self.conn.prepare(&sql)?;
        let row = statement.query_row([id.to_string()], StoredGallery::read);
        row.optional()?.map(StoredGallery::into_gallery).transpose()
    }

    /// The oldest gallery of this server with something to send.
    pub fn next_gallery(&self, server: &str) -> Result<Option<Gallery>, CatalogError> {
        let sql = format!(
            "SELECT {COLUMNS} FROM hub_galleries WHERE server = ?1 AND state = ?2
             ORDER BY created_at, id LIMIT 1"
        );
        let mut statement = self.conn.prepare(&sql)?;
        let state = name(GalleryState::Publishing)?;
        let row = statement.query_row(params![server, state], StoredGallery::read);
        row.optional()?.map(StoredGallery::into_gallery).transpose()
    }

    /// Store a gallery, or change a stored one, and let these photos wait for being sent. Photos
    /// that are in the gallery already are sent again.
    pub fn publish_photos(
        &self,
        gallery: &Gallery,
        photos: &[(ImageId, String)],
        watermark: Option<&WatermarkConfig>,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        self.store_gallery(gallery)?;
        let position = "SELECT COALESCE(MAX(position), 0) FROM hub_gallery_photos
                        WHERE gallery_id = ?1";
        let id = gallery.id.to_string();
        let last: i64 = tx.query_row(position, [&id], |row| row.get(0))?;
        let sql = "INSERT INTO hub_gallery_photos (gallery_id, image_id, label, position, state, watermark)
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                   ON CONFLICT (gallery_id, image_id) DO UPDATE
                   SET label = ?3, state = ?5, watermark = ?6, problem = NULL,
                       revision = revision + 1";
        let waiting = name(GalleryPhotoState::Waiting)?;
        let watermark = watermark.map(serde_json::to_string).transpose()?;
        for (index, (image, label)) in photos.iter().enumerate() {
            let position = last + 1 + index as i64;
            let values = params![id, image.to_string(), label, position, waiting, watermark];
            tx.execute(sql, values)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Change what the user decides, and the state. What the Hub answered stays, because it can
    /// arrive at any time.
    pub fn change_gallery(
        &self,
        id: Uuid,
        change: impl FnOnce(&mut Gallery),
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let mut gallery = self.gallery(id)?.ok_or(CatalogError::EntryNotFound)?;
        change(&mut gallery);
        self.store_gallery(&gallery)?;
        tx.commit()?;
        Ok(())
    }

    fn store_gallery(&self, gallery: &Gallery) -> Result<(), CatalogError> {
        let sql = "INSERT INTO hub_galleries (id, server, created_at, details, state, problem)
                   VALUES (?1, ?2, ?3, ?4, ?5, ?6)
                   ON CONFLICT (id) DO UPDATE SET details = ?4, state = ?5, problem = ?6";
        self.conn.execute(
            sql,
            params![
                gallery.id.to_string(),
                gallery.server,
                time(gallery.created_at),
                serde_json::to_string(gallery)?,
                name(gallery.state)?,
                gallery.problem,
            ],
        )?;
        Ok(())
    }

    pub fn set_gallery_collection(&self, id: Uuid, collection: Uuid) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_galleries SET collection_id = ?2 WHERE id = ?1";
        self.conn
            .execute(sql, [id.to_string(), collection.to_string()])?;
        Ok(())
    }

    pub fn set_gallery_link(&self, id: Uuid, share: Uuid, link: &str) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_galleries SET share_id = ?2, link = ?3 WHERE id = ?1";
        self.conn
            .execute(sql, params![id.to_string(), share.to_string(), link])?;
        Ok(())
    }

    /// Pause a gallery that is being published. One that the user ended meanwhile stays like that.
    pub fn pause_gallery(&self, id: Uuid, problem: Option<&str>) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_galleries SET state = ?2, problem = ?3 WHERE id = ?1 AND state = ?4";
        let (paused, publishing) = (name(GalleryState::Paused)?, name(GalleryState::Publishing)?);
        self.conn
            .execute(sql, params![id.to_string(), paused, problem, publishing])?;
        Ok(())
    }

    /// Stop publishing until the user continues, for example because the catalog is an old one
    /// from a backup.
    pub fn pause_galleries(&self) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_galleries SET state = ?1, problem = NULL WHERE state = ?2";
        let states = [name(GalleryState::Paused)?, name(GalleryState::Publishing)?];
        self.conn.execute(sql, states)?;
        Ok(())
    }

    /// A gallery is ready if no photo waits any more. Returns whether it is.
    pub fn finish_gallery(&self, id: Uuid) -> Result<bool, CatalogError> {
        let sql = "UPDATE hub_galleries SET state = ?2, problem = NULL
                   WHERE id = ?1 AND state = ?3 AND NOT EXISTS (SELECT 1 FROM hub_gallery_photos
                       WHERE gallery_id = ?1 AND state = ?4)";
        let values = params![
            id.to_string(),
            name(GalleryState::Ready)?,
            name(GalleryState::Publishing)?,
            name(GalleryPhotoState::Waiting)?,
        ];
        Ok(self.conn.execute(sql, values)? > 0)
    }

    /// The photos of a gallery in the order in which they were added, also those that were taken
    /// out.
    pub fn gallery_photos(&self, id: Uuid) -> Result<Vec<GalleryPhoto>, CatalogError> {
        let sql = "SELECT image_id, label, photo_id, state, problem, is_shown, revision,
                          watermark
                   FROM hub_gallery_photos WHERE gallery_id = ?1 ORDER BY position";
        let mut statement = self.conn.prepare_cached(sql)?;
        let rows = statement.query_map([id.to_string()], |row| {
            let values: (
                String,
                String,
                Option<String>,
                String,
                _,
                _,
                _,
                Option<String>,
            ) = (
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
                row.get(5)?,
                row.get(6)?,
                row.get(7)?,
            );
            Ok(values)
        })?;
        rows.map(|row| {
            let (image, label, photo, state, problem, is_shown, revision, watermark) = row?;
            Ok(GalleryPhoto {
                image: ImageId(parse_id(&image)?),
                label,
                photo: photo.as_deref().map(parse_id).transpose()?,
                state: parse_name(&state)?,
                problem,
                is_shown,
                revision,
                watermark: watermark.as_deref().map(serde_json::from_str).transpose()?,
            })
        })
        .collect()
    }

    /// Remember what the Hub calls a photo, before its picture is sent. `None` if the Hub does not
    /// know it any more.
    pub fn set_gallery_photo_id(
        &self,
        gallery: Uuid,
        image: ImageId,
        photo: Option<Uuid>,
    ) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_gallery_photos SET photo_id = ?3
                   WHERE gallery_id = ?1 AND image_id = ?2";
        let photo = photo.map(|id| id.to_string());
        self.conn
            .execute(sql, params![gallery.to_string(), image.to_string(), photo])?;
        Ok(())
    }

    /// Store the result for a photo that waited: sent, or why not. Ignored if the user published
    /// it again meanwhile, because it then waits with newer edits.
    pub fn finish_gallery_photo(
        &self,
        gallery: Uuid,
        photo: &GalleryPhoto,
        problem: Option<&str>,
    ) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_gallery_photos SET
                       state = CASE WHEN revision = ?3 THEN ?4 ELSE state END,
                       problem = CASE WHEN revision = ?3 THEN ?5 ELSE problem END,
                       is_shown = is_shown OR ?5 IS NULL
                   WHERE gallery_id = ?1 AND image_id = ?2";
        let state = match problem {
            None => GalleryPhotoState::Sent,
            Some(_) => GalleryPhotoState::Failed,
        };
        let values = params![
            gallery.to_string(),
            photo.image.to_string(),
            photo.revision,
            name(state)?,
            problem
        ];
        self.conn.execute(sql, values)?;
        Ok(())
    }

    /// Send the photos again that failed.
    pub fn retry_gallery_photos(&self, gallery: Uuid) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_gallery_photos SET state = ?2, problem = NULL
                   WHERE gallery_id = ?1 AND state = ?3";
        let (waiting, failed) = (
            name(GalleryPhotoState::Waiting)?,
            name(GalleryPhotoState::Failed)?,
        );
        self.conn
            .execute(sql, params![gallery.to_string(), waiting, failed])?;
        Ok(())
    }

    /// A photo was taken out of a gallery. If it is published there again, the Hub gets a new one.
    pub fn remove_gallery_photo(&self, gallery: Uuid, image: ImageId) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_gallery_photos
                   SET state = ?3, photo_id = NULL, problem = NULL, is_shown = 0,
                       revision = revision + 1
                   WHERE gallery_id = ?1 AND image_id = ?2";
        let removed = name(GalleryPhotoState::Removed)?;
        let values = params![gallery.to_string(), image.to_string(), removed];
        self.conn.execute(sql, values)?;
        Ok(())
    }
}

struct StoredGallery {
    details: String,
    state: String,
    problem: Option<String>,
    collection: Option<String>,
    share: Option<String>,
    link: Option<String>,
    has_all_feedback: bool,
}

impl StoredGallery {
    fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        Ok(Self {
            details: row.get(0)?,
            state: row.get(1)?,
            problem: row.get(2)?,
            collection: row.get(3)?,
            share: row.get(4)?,
            link: row.get(5)?,
            has_all_feedback: row.get(6)?,
        })
    }

    /// The columns can be newer than the details.
    fn into_gallery(self) -> Result<Gallery, CatalogError> {
        let details: Gallery = serde_json::from_str(&self.details)?;
        Ok(Gallery {
            state: parse_name(&self.state)?,
            problem: self.problem,
            collection: self.collection.as_deref().map(parse_id).transpose()?,
            share: self.share.as_deref().map(parse_id).transpose()?,
            link: self.link,
            has_all_feedback: self.has_all_feedback,
            ..details
        })
    }
}

/// Always with the same number of digits, so that texts have the order of the times.
pub(crate) fn time(time: DateTime<Utc>) -> String {
    time.to_rfc3339_opts(chrono::SecondsFormat::Micros, true)
}

fn name(state: impl serde::Serialize) -> Result<String, CatalogError> {
    match serde_json::to_value(state)? {
        serde_json::Value::String(name) => Ok(name),
        other => Err(CatalogError::Damaged(format!("{other} is no state"))),
    }
}

fn parse_name<T: serde::de::DeserializeOwned>(name: &str) -> Result<T, CatalogError> {
    Ok(serde_json::from_value(name.into())?)
}

pub(crate) fn parse_id(id: &str) -> Result<Uuid, CatalogError> {
    Uuid::parse_str(id).map_err(|e| CatalogError::Damaged(format!("{id}: {e}")))
}

#[cfg(test)]
pub(crate) mod tests {
    use chrono::TimeDelta;
    use lumenark_core::{FeedbackChoice, GalleryMetadata, GalleryPictures, VisitorRights};

    use super::*;

    const SERVER: &str = "https://hub.example.com";

    pub(crate) fn gallery(name: &str, age: i64) -> Gallery {
        let now = Utc::now();
        Gallery {
            id: Uuid::new_v4(),
            server: SERVER.into(),
            name: name.into(),
            rights: VisitorRights::Comment,
            brings_back: FeedbackChoice::default(),
            expires_at: now + TimeDelta::days(30),
            metadata: GalleryMetadata::default(),
            pictures: GalleryPictures::default(),
            state: GalleryState::Publishing,
            problem: None,
            created_at: now - TimeDelta::minutes(age),
            collection: None,
            share: None,
            link: None,
            has_all_feedback: false,
        }
    }

    fn states(catalog: &Catalog, id: Uuid) -> Vec<GalleryPhotoState> {
        let photos = catalog.gallery_photos(id).unwrap();
        photos.iter().map(|photo| photo.state).collect()
    }

    #[test]
    fn test_queue() {
        let catalog = Catalog::in_memory().unwrap();
        let (old, new) = (gallery("Old", 5), gallery("New", 1));
        let [a, b] = [ImageId::new(), ImageId::new()];
        let photos = [(a, "a.jpg".to_string()), (b, "b.jpg".to_string())];
        catalog.publish_photos(&new, &photos[..1], None).unwrap();
        catalog.publish_photos(&old, &photos, None).unwrap();
        assert_eq!(catalog.galleries().unwrap(), [new.clone(), old.clone()]);
        assert_eq!(catalog.next_gallery(SERVER).unwrap(), Some(old.clone()));
        assert_eq!(catalog.next_gallery("https://other").unwrap(), None);

        let hub_photo = Uuid::new_v4();
        assert!(!catalog.finish_gallery(old.id).unwrap());
        let waiting = catalog.gallery_photos(old.id).unwrap();
        catalog
            .set_gallery_photo_id(old.id, a, Some(hub_photo))
            .unwrap();
        let finish = |photo, problem| catalog.finish_gallery_photo(old.id, photo, problem);
        finish(&waiting[0], None).unwrap();
        finish(&waiting[1], Some("Too large")).unwrap();
        let (share, collection) = (Uuid::new_v4(), Uuid::new_v4());
        catalog.set_gallery_collection(old.id, collection).unwrap();
        catalog.set_gallery_link(old.id, share, "link").unwrap();
        assert!(catalog.finish_gallery(old.id).unwrap());
        assert_eq!(catalog.next_gallery(SERVER).unwrap().unwrap().id, new.id);
        let stored = catalog.gallery(old.id).unwrap().unwrap();
        assert_eq!(stored.state, GalleryState::Ready);
        assert_eq!(
            (stored.collection, stored.share, stored.link.as_deref()),
            (Some(collection), Some(share), Some("link"))
        );

        // Again: the photo keeps its place at the Hub, and visitors still see the old picture.
        catalog.publish_photos(&old, &photos[..1], None).unwrap();
        let again = &catalog.gallery_photos(old.id).unwrap()[0];
        assert_eq!(again.photo, Some(hub_photo));
        assert!(again.is_shown);
        let link = catalog.gallery(old.id).unwrap().unwrap().link;
        assert_eq!(link.as_deref(), Some("link"));
        // The answer is about the previous edits.
        finish(&waiting[0], None).unwrap();
        assert_eq!(
            states(&catalog, old.id),
            [GalleryPhotoState::Waiting, GalleryPhotoState::Failed]
        );
        catalog.retry_gallery_photos(old.id).unwrap();
        assert_eq!(states(&catalog, old.id), [GalleryPhotoState::Waiting; 2]);
        catalog.remove_gallery_photo(old.id, a).unwrap();
        let stored = &catalog.gallery_photos(old.id).unwrap()[0];
        assert_eq!((stored.photo, stored.is_shown), (None, false));
    }

    #[test]
    fn test_paused_galleries_wait_for_the_user() {
        let catalog = Catalog::in_memory().unwrap();
        let mut ended = gallery("Ended", 2);
        ended.state = GalleryState::Ended;
        let running = gallery("Running", 1);
        for gallery in [&ended, &running] {
            catalog.publish_photos(gallery, &[], None).unwrap();
        }
        catalog.pause_gallery(ended.id, Some("no")).unwrap();
        catalog.pause_gallery(running.id, Some("offline")).unwrap();
        assert_eq!(catalog.next_gallery(SERVER).unwrap(), None);
        let of = |id| catalog.gallery(id).unwrap().unwrap();
        assert_eq!(of(ended.id).state, GalleryState::Ended);
        assert_eq!(of(running.id).problem.as_deref(), Some("offline"));
        assert!(!catalog.finish_gallery(running.id).unwrap());
        let publish = |gallery: &mut Gallery| gallery.state = GalleryState::Publishing;
        catalog.change_gallery(running.id, publish).unwrap();
        catalog.pause_galleries().unwrap();
        assert_eq!(of(running.id).state, GalleryState::Paused);
        assert_eq!(of(ended.id).state, GalleryState::Ended);
    }
}
