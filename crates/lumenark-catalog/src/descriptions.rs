//! Titles, captions, creators, copyright, and locations of photos.

use std::path::PathBuf;

use lumenark_core::{
    CaptureTimeDetails, CaptureTimeProvenance, Description, ImageId, ImageRef, SharedKind,
};
use rusqlite::{OptionalExtension, params};

use crate::error::CatalogError;
use crate::sidecars::PhotoMetadata;
use crate::store::{CAPTURE_TIME, Catalog, IMAGE_COLUMNS, image_from_row, image_id};

/// A complete effective capture-time value written by an edit, reset, or undo.
#[derive(Debug, Clone, PartialEq)]
pub struct CaptureTimeUpdate {
    pub time: chrono::NaiveDateTime,
    pub is_known: bool,
    pub details: Option<CaptureTimeDetails>,
}

impl Catalog {
    /// Change descriptions, all or none of them. Returns the new ones of those that changed.
    pub fn change_descriptions(
        &self,
        ids: &[ImageId],
        change: impl Fn(&ImageRef, &mut Description),
    ) -> Result<Vec<(ImageId, Description)>, CatalogError> {
        let tx = self.write_transaction()?;
        let mut changed = Vec::new();
        for &id in ids {
            let image = self.image(id)?;
            let mut description = image.description.clone();
            change(&image, &mut description);
            if description != image.description {
                self.check_may_change(&[id], SharedKind::MetadataField)?;
                self.write_description(id, &description)?;
                self.mark_description_as_own(id)?;
                changed.push((id, description));
            }
        }
        tx.commit()?;
        Ok(changed)
    }

    /// A photo without its edits, which [`Self::get_image`] returns as well.
    pub fn image(&self, id: ImageId) -> Result<ImageRef, CatalogError> {
        let sql = format!("SELECT {IMAGE_COLUMNS} FROM images WHERE id = ?1");
        let mut statement = self.conn.prepare_cached(&sql)?;
        let image = statement.query_row([id.to_string()], image_from_row);
        image
            .optional()?
            .ok_or_else(|| CatalogError::ImageNotFound(id.to_string()))
    }

    /// Set when photos were taken, all or none of them.
    pub fn set_capture_times(
        &self,
        times: &[(ImageId, CaptureTimeUpdate)],
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        for (id, update) in times {
            self.check_may_change(&[*id], SharedKind::MetadataField)?;
            self.write_capture_time(*id, update)?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Like [`Self::set_capture_times`], as a part of another change.
    pub(crate) fn write_capture_time(
        &self,
        id: ImageId,
        update: &CaptureTimeUpdate,
    ) -> Result<(), CatalogError> {
        let details = update
            .details
            .as_ref()
            .map(CaptureTimeDetails::to_json)
            .transpose()?;
        let changed = self.conn.execute(
            "UPDATE images SET captured_at = ?1, has_capture_time = ?2,
                 capture_time_details = ?3
             WHERE id = ?4",
            params![
                update.time.format(CAPTURE_TIME).to_string(),
                update.is_known,
                details,
                id.to_string()
            ],
        )?;
        if changed == 0 {
            return Err(CatalogError::ImageNotFound(id.to_string()));
        }
        self.mark_description_as_own(id)
    }

    pub(crate) fn write_description(
        &self,
        id: ImageId,
        description: &Description,
    ) -> Result<(), CatalogError> {
        self.conn.execute(
            "UPDATE images SET title = ?1, caption = ?2, copyright = ?3, creator = ?4,
                 latitude = ?5, longitude = ?6, location_is_removed = ?7
             WHERE id = ?8",
            params![
                description.title,
                description.caption,
                description.copyright,
                description.creator,
                description.location.map(|[latitude, _]| latitude),
                description.location.map(|[_, longitude]| longitude),
                description.location_is_removed,
                id.to_string()
            ],
        )?;
        Ok(())
    }

    /// Whether the user described a photo, so that its files say something else.
    pub fn has_own_description(&self, id: ImageId) -> Result<bool, CatalogError> {
        let sql = "SELECT has_own_description FROM images WHERE id = ?1";
        let result = self.conn.query_row(sql, [id.to_string()], |row| row.get(0));
        Ok(result.optional()?.unwrap_or(false))
    }

    /// Its sidecar must be written, even if the user changed nothing else.
    pub(crate) fn mark_description_as_own(&self, id: ImageId) -> Result<(), CatalogError> {
        let id = id.to_string();
        let sql = "UPDATE images SET has_own_description = 1 WHERE id = ?1";
        self.conn.execute(sql, [&id])?;
        self.conn.execute(
            "INSERT INTO sidecars (image_id) VALUES (?1)
             ON CONFLICT (image_id) DO UPDATE SET change = change + 1",
            [&id],
        )?;
        Ok(())
    }

    /// Photos of versions that did not read descriptions, in the order of their IDs.
    pub fn photos_without_description(
        &self,
        after: Option<ImageId>,
        limit: usize,
    ) -> Result<Vec<(ImageId, PathBuf, String)>, CatalogError> {
        let mut statement = self.conn.prepare_cached(
            "SELECT id, path, file_hash FROM images
             WHERE is_described = 0 AND id > ?1 ORDER BY id LIMIT ?2",
        )?;
        let after = after.map(|id| id.to_string()).unwrap_or_default();
        let photos = statement.query_map(params![after, limit as i64], |row| {
            let path: String = row.get(1)?;
            Ok((
                image_id(&row.get::<_, String>(0)?)?,
                PathBuf::from(path),
                row.get(2)?,
            ))
        })?;
        Ok(photos.collect::<Result<_, _>>()?)
    }

    /// Add what the file of a photo says, without changing anything that is known. This is not a
    /// reason to write its sidecar. The expected hash prevents metadata from a replacement file
    /// at the same path being attached to the old catalog identity.
    pub fn fill_description(
        &self,
        id: ImageId,
        metadata: &PhotoMetadata,
        expected_hash: &str,
    ) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        let hash_matches = tx
            .query_row(
                "SELECT file_hash = ?2 FROM images WHERE id = ?1",
                params![id.to_string(), expected_hash],
                |row| row.get::<_, bool>(0),
            )
            .optional()?;
        if hash_matches != Some(true) {
            return Err(CatalogError::ImageNotFound(id.to_string()));
        }
        let key = id.to_string();
        let sql = "SELECT change FROM sidecars WHERE image_id = ?1";
        let change: Option<i64> = tx.query_row(sql, [&key], |row| row.get(0)).optional()?;

        let image = self.image(id)?;
        let preserve_capture_time = image.captured_at.is_some()
            && (self.has_own_description(id)?
                || image
                    .capture_time_details
                    .as_ref()
                    .is_some_and(|details| details.provenance == CaptureTimeProvenance::User));
        let mut description = image.description.clone();
        description.fill(metadata.description.clone());
        self.write_description(id, &description)?;
        let time = metadata.captured_at;
        let details = metadata
            .capture_time_details
            .as_ref()
            .map(CaptureTimeDetails::to_json)
            .transpose()?;
        tx.execute(
            "UPDATE images SET is_described = 1,
                 captured_at = IIF(
                     has_capture_time OR ?5,
                     captured_at,
                     COALESCE(?1, captured_at)
                 ),
                 capture_time_details = CASE
                     WHEN ?1 IS NOT NULL
                         AND ?5 = 0
                         AND (
                             NOT has_capture_time OR
                             (capture_time_details IS NULL AND captured_at = ?1 AND ?4 = 0)
                         )
                     THEN ?2
                     ELSE capture_time_details
                 END,
                 has_capture_time = CASE
                     WHEN ?5 THEN has_capture_time
                     ELSE has_capture_time OR (?1 IS NOT NULL AND ?4 = 0)
                 END
             WHERE id = ?3",
            params![
                time.map(|time| time.format(CAPTURE_TIME).to_string()),
                details,
                key,
                metadata.capture_time_is_estimated,
                preserve_capture_time
            ],
        )?;

        match change {
            Some(change) => tx.execute(
                "UPDATE sidecars SET change = ?1 WHERE image_id = ?2",
                params![change, key],
            )?,
            None => tx.execute("DELETE FROM sidecars WHERE image_id = ?1", [&key])?,
        };
        tx.commit()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::{DescriptionText, ImageFormat};

    use super::*;

    fn catalog_with_photo() -> (Catalog, ImageId) {
        let catalog = Catalog::in_memory().unwrap();
        let image = ImageRef::new("/a.jpg".into(), 6, 4, ImageFormat::Jpeg, "hash".into());
        catalog.insert_image(&image).unwrap();
        (catalog, image.id)
    }

    fn has_pending(catalog: &Catalog) -> bool {
        !catalog.pending_sidecars(1).unwrap().is_empty()
    }

    #[test]
    fn test_changes_are_stored_and_written_to_sidecars() {
        let (catalog, id) = catalog_with_photo();
        let same = catalog.change_descriptions(&[id], |_, _| {}).unwrap();
        assert!(same.is_empty() && !has_pending(&catalog));
        assert!(!catalog.has_own_description(id).unwrap());

        // Removing an unknown location is a change, because the file can contain one.
        let changed = catalog.change_descriptions(&[id], |_, d| d.set_location(None));
        assert_eq!(changed.unwrap().len(), 1);
        assert!(has_pending(&catalog) && catalog.has_own_description(id).unwrap());
        let copy = catalog.create_variant(id).unwrap();
        assert!(copy.description.location_is_removed);
        let (image, _) = catalog.get_image(copy.id).unwrap();
        assert_eq!(image.description, copy.description);

        let unknown = catalog.change_descriptions(&[id, ImageId::new()], |_, description| {
            description.set_text(DescriptionText::Title, "x");
        });
        assert!(unknown.is_err());
        let (image, _) = catalog.get_image(id).unwrap();
        assert_eq!(image.description.title, None, "all or none");
    }

    #[test]
    fn test_own_capture_time_is_kept() {
        let (catalog, id) = catalog_with_photo();
        let time = chrono::DateTime::UNIX_EPOCH.naive_utc();
        let other = time + chrono::TimeDelta::days(1);
        let value = |time| CaptureTimeUpdate {
            time,
            is_known: true,
            details: None,
        };
        let update = |time| {
            catalog.update_file_info(
                "/a.jpg".as_ref(),
                [9, 9],
                crate::store::FileCaptureTime {
                    captured_at: Some(time),
                    has_capture_time: true,
                    details: None,
                    file_hash: "hash",
                },
                None,
            )
        };
        update(other).unwrap();
        assert_eq!(catalog.image(id).unwrap().captured_at, Some(other));

        catalog.set_capture_times(&[(id, value(time))]).unwrap();
        update(other).unwrap();
        let image = catalog.image(id).unwrap();
        assert_eq!((image.captured_at, image.width), (Some(time), 9));
        assert!(has_pending(&catalog));

        let unknown = [(id, value(other)), (ImageId::new(), value(other))];
        assert!(catalog.set_capture_times(&unknown).is_err());
        let time_now = catalog.image(id).unwrap().captured_at;
        assert_eq!(time_now, Some(time), "all or none");
    }

    #[test]
    fn test_description_fill_rejects_a_different_file_hash() {
        let (catalog, id) = catalog_with_photo();
        let metadata = PhotoMetadata {
            description: Description {
                title: Some("Replacement".into()),
                ..Description::default()
            },
            captured_at: chrono::DateTime::UNIX_EPOCH.naive_utc().into(),
            ..PhotoMetadata::default()
        };
        assert!(
            catalog
                .fill_description(id, &metadata, "different hash")
                .is_err()
        );
        let image = catalog.image(id).unwrap();
        assert_eq!(image.description.title, None);
        assert_eq!(image.captured_at, None);
        assert_eq!(image.capture_time_details, None);
        assert_eq!(
            catalog.photos_without_description(None, 1).unwrap().len(),
            1
        );
    }

    #[test]
    fn test_description_fill_does_not_mix_known_time_with_estimated_details() {
        let (catalog, id) = catalog_with_photo();
        let time = chrono::DateTime::UNIX_EPOCH.naive_utc();
        catalog
            .set_capture_times(&[(
                id,
                CaptureTimeUpdate {
                    time,
                    is_known: true,
                    details: None,
                },
            )])
            .unwrap();
        let details = lumenark_core::CaptureTimeDetails::from_source(
            time,
            false,
            None,
            None,
            lumenark_core::CaptureTimeProvenance::FileModified,
            "estimated".into(),
        );
        let metadata = PhotoMetadata {
            captured_at: Some(time),
            capture_time_details: Some(details),
            capture_time_is_estimated: true,
            ..PhotoMetadata::default()
        };
        catalog.fill_description(id, &metadata, "hash").unwrap();
        let stored = catalog.image(id).unwrap();
        assert!(stored.has_capture_time);
        assert_eq!(stored.captured_at, Some(time));
        assert_eq!(stored.capture_time_details, None);
    }

    #[test]
    fn test_description_fill_preserves_a_user_estimated_time() {
        let (catalog, id) = catalog_with_photo();
        let user_time = chrono::DateTime::UNIX_EPOCH.naive_utc();
        let file_time = user_time + chrono::TimeDelta::days(1);
        catalog
            .set_capture_times(&[(
                id,
                CaptureTimeUpdate {
                    time: user_time,
                    is_known: false,
                    details: None,
                },
            )])
            .unwrap();
        let file_details = lumenark_core::CaptureTimeDetails::from_source(
            file_time,
            true,
            Some(7_200),
            None,
            lumenark_core::CaptureTimeProvenance::Exif,
            "file".into(),
        );
        let metadata = PhotoMetadata {
            captured_at: Some(file_time),
            capture_time_details: Some(file_details),
            capture_time_is_estimated: false,
            ..PhotoMetadata::default()
        };

        catalog.fill_description(id, &metadata, "hash").unwrap();
        let stored = catalog.image(id).unwrap();
        assert_eq!(stored.captured_at, Some(user_time));
        assert!(!stored.has_capture_time);
        assert_eq!(stored.capture_time_details, None);
        assert!(
            catalog
                .photos_without_description(None, 9)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn test_description_fill_preserves_user_details_without_ownership_flag() {
        let catalog = Catalog::in_memory().unwrap();
        let mut image = ImageRef::new("/a.jpg".into(), 6, 4, ImageFormat::Jpeg, "hash".into());
        let user_time = chrono::DateTime::UNIX_EPOCH.naive_utc();
        let file_time = user_time + chrono::TimeDelta::days(1);
        let mut user_details = CaptureTimeDetails::new(CaptureTimeProvenance::User);
        user_details.offset_seconds = Some(3_600);
        image.captured_at = Some(user_time);
        image.has_capture_time = false;
        image.capture_time_details = Some(user_details.clone());
        catalog.insert_image(&image).unwrap();
        let id = image.id;
        assert!(!catalog.has_own_description(id).unwrap());
        assert_eq!(
            catalog.photos_without_description(None, 9).unwrap().len(),
            1
        );
        let file_details = CaptureTimeDetails::from_source(
            file_time,
            true,
            Some(7_200),
            None,
            CaptureTimeProvenance::Exif,
            "file".into(),
        );
        let metadata = PhotoMetadata {
            captured_at: Some(file_time),
            capture_time_details: Some(file_details),
            capture_time_is_estimated: false,
            ..PhotoMetadata::default()
        };

        catalog.fill_description(id, &metadata, "hash").unwrap();
        let stored = catalog.image(id).unwrap();
        assert_eq!(stored.captured_at, Some(user_time));
        assert!(!stored.has_capture_time);
        assert_eq!(stored.capture_time_details, Some(user_details));
    }

    #[test]
    fn test_older_photos_get_descriptions_without_losing_changes() {
        let (catalog, id) = catalog_with_photo();
        catalog
            .change_descriptions(&[id], |_, description| {
                description.set_text(DescriptionText::Title, "Mine");
                description.set_location(None);
            })
            .unwrap();
        let pending = catalog.pending_sidecars(1).unwrap();
        catalog.finish_sidecars(&pending, &[]).unwrap();

        let found = catalog.photos_without_description(None, 9).unwrap();
        assert_eq!(found, [(id, PathBuf::from("/a.jpg"), "hash".into())]);
        let time = chrono::DateTime::UNIX_EPOCH.naive_utc();
        let metadata = PhotoMetadata {
            description: Description {
                title: Some("Theirs".into()),
                creator: Some("Someone".into()),
                location: Some([1.0, 2.0]),
                ..Description::default()
            },
            captured_at: Some(time),
            ..PhotoMetadata::default()
        };
        catalog.fill_description(id, &metadata, "hash").unwrap();
        let (image, _) = catalog.get_image(id).unwrap();
        let description = &image.description;
        assert_eq!(description.title.as_deref(), Some("Mine"));
        assert_eq!(description.creator.as_deref(), Some("Someone"));
        assert_eq!(description.location, None);
        assert_eq!(
            (image.captured_at, image.has_capture_time),
            (Some(time), true)
        );
        assert!(!has_pending(&catalog));
        assert!(
            catalog
                .photos_without_description(None, 9)
                .unwrap()
                .is_empty()
        );
    }
}
