//! What visitors of galleries say about the photos (ADR-056).
//!
//! Nothing here reads or writes the user's own ratings, labels, or comments.

use std::collections::HashMap;

use chrono::DateTime;
use lumenark_core::{ColorLabel, Contribution, Feedback, FeedbackChoice, FeedbackValue, ImageId};
use rusqlite::{Transaction, params};
use uuid::Uuid;

use crate::error::CatalogError;
use crate::galleries::{parse_id, time};
use crate::store::Catalog;

/// What is stored about a contribution, except for what never changes.
#[derive(PartialEq)]
struct Known {
    author: String,
    value: String,
    is_hidden: bool,
}

impl Catalog {
    /// Store what the Hub knows about a gallery, and forget what it does not know any more.
    /// Returns how much is new for the user.
    ///
    /// `is_complete` says that there will be no more. Kinds that the user does not want are left
    /// out. The photos of others can have left the gallery, so their feedback only stays if it is
    /// known.
    pub fn store_feedback(
        &self,
        gallery: Uuid,
        wanted: FeedbackChoice,
        received: &[Contribution],
        is_complete: bool,
    ) -> Result<usize, CatalogError> {
        let tx = self.write_transaction()?;
        let sql = "UPDATE hub_galleries SET has_all_feedback = ?2 WHERE id = ?1";
        if tx.execute(sql, params![gallery.to_string(), is_complete])? == 0 {
            // The catalog can be another one by now.
            return Ok(0);
        }
        let photos = photos_of(&tx, gallery)?;
        let mut known = known_feedback(&tx, gallery)?;
        let mut new = 0;
        for contribution in received {
            if !wanted.includes(contribution.value.kind()) {
                continue;
            }
            let (kind, value) = to_text(&contribution.value);
            let id = contribution.id.to_string();
            let current = Known {
                author: contribution.author.clone(),
                value,
                is_hidden: contribution.is_hidden,
            };
            if let Some(before) = known.remove(&id) {
                let has_new_value = before.value != current.value;
                if before == current {
                    continue;
                }
                let sql = "UPDATE hub_feedback SET author = ?2, value = ?3, time = ?4,
                               is_hidden = ?5, is_hidden_by_user = is_hidden_by_user AND ?5,
                               is_seen = is_seen AND NOT ?6
                           WHERE id = ?1";
                tx.execute(
                    sql,
                    params![
                        id,
                        current.author,
                        current.value,
                        time(contribution.time),
                        current.is_hidden,
                        has_new_value
                    ],
                )?;
                new += usize::from(has_new_value && !current.is_hidden);
            } else if !current.is_hidden
                && let Some(image) = photos.get(&contribution.photo.to_string())
            {
                let sql = "INSERT OR IGNORE INTO hub_feedback
                               (id, gallery_id, image_id, kind, author, value, time)
                           VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)";
                new += tx.execute(
                    sql,
                    params![
                        id,
                        gallery.to_string(),
                        image,
                        kind,
                        current.author,
                        current.value,
                        time(contribution.time)
                    ],
                )?;
            }
        }
        for id in known.keys() {
            tx.execute("DELETE FROM hub_feedback WHERE id = ?1", [id])?;
        }
        tx.commit()?;
        Ok(new)
    }

    /// The Hub has nothing more about a gallery. What is here stays.
    pub fn finish_feedback(&self, gallery: Uuid) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_galleries SET has_all_feedback = 1 WHERE id = ?1";
        self.conn.execute(sql, [gallery.to_string()])?;
        Ok(())
    }

    /// The feedback about a photo from all galleries, the oldest first. Without what visitors
    /// deleted.
    pub fn feedback(&self, image: ImageId) -> Result<Vec<Feedback>, CatalogError> {
        let sql = "SELECT id, gallery_id, kind, author, value, time, is_hidden, is_seen
                   FROM hub_feedback
                   WHERE image_id = ?1 AND (NOT is_hidden OR is_hidden_by_user)
                   ORDER BY time, id";
        let mut statement = self.conn.prepare_cached(sql)?;
        let rows = statement.query_map([image.to_string()], |row| {
            let ids: [String; 2] = [row.get(0)?, row.get(1)?];
            let value: [String; 2] = [row.get(2)?, row.get(4)?];
            let author: String = row.get(3)?;
            let time: String = row.get(5)?;
            let flags: [bool; 2] = [row.get(6)?, row.get(7)?];
            Ok((ids, value, author, time, flags))
        })?;
        rows.map(|row| {
            let ([id, gallery], [kind, value], author, time, [is_hidden, is_seen]) = row?;
            Ok(Feedback {
                id: parse_id(&id)?,
                gallery: parse_id(&gallery)?,
                author,
                value: from_text(&kind, value)?,
                time: DateTime::parse_from_rfc3339(&time)
                    .map_err(|e| CatalogError::Damaged(format!("{time}: {e}")))?
                    .to_utc(),
                is_hidden,
                is_new: !is_seen && !is_hidden,
            })
        })
        .collect()
    }

    /// Photos with feedback that the user has not seen.
    pub fn photos_with_new_feedback(&self) -> Result<HashMap<ImageId, usize>, CatalogError> {
        let sql = "SELECT image_id, COUNT(*) FROM hub_feedback
                   WHERE NOT is_seen AND NOT is_hidden GROUP BY image_id";
        let mut statement = self.conn.prepare(sql)?;
        let rows = statement.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })?;
        rows.map(|row| {
            let (image, count) = row?;
            Ok((ImageId(parse_id(&image)?), count.unsigned_abs() as usize))
        })
        .collect()
    }

    /// How many comments, ratings, and color marks a gallery has.
    pub fn feedback_count(&self, gallery: Uuid) -> Result<usize, CatalogError> {
        let sql = "SELECT COUNT(*) FROM hub_feedback WHERE gallery_id = ?1 AND NOT is_hidden";
        let count: i64 = (self.conn).query_row(sql, [gallery.to_string()], |row| row.get(0))?;
        Ok(count.unsigned_abs() as usize)
    }

    pub fn mark_feedback_seen(&self, ids: &[Uuid]) -> Result<(), CatalogError> {
        let tx = self.write_transaction()?;
        for id in ids {
            let sql = "UPDATE hub_feedback SET is_seen = 1 WHERE id = ?1";
            tx.execute(sql, [id.to_string()])?;
        }
        tx.commit()?;
        Ok(())
    }

    /// The user hid something from visitors, or shows it again.
    pub fn set_feedback_hidden(&self, id: Uuid, is_hidden: bool) -> Result<(), CatalogError> {
        let sql = "UPDATE hub_feedback SET is_hidden = ?2, is_hidden_by_user = ?2, is_seen = 1
                   WHERE id = ?1";
        self.conn.execute(sql, params![id.to_string(), is_hidden])?;
        Ok(())
    }
}

/// What the Hub calls the photos of a gallery, and what they are here.
fn photos_of(tx: &Transaction<'_>, gallery: Uuid) -> Result<HashMap<String, String>, CatalogError> {
    let sql = "SELECT photo_id, image_id FROM hub_gallery_photos
               WHERE gallery_id = ?1 AND photo_id IS NOT NULL";
    let mut statement = tx.prepare(sql)?;
    let rows = statement.query_map([gallery.to_string()], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn known_feedback(
    tx: &Transaction<'_>,
    gallery: Uuid,
) -> Result<HashMap<String, Known>, CatalogError> {
    let sql = "SELECT id, author, value, is_hidden FROM hub_feedback WHERE gallery_id = ?1";
    let mut statement = tx.prepare(sql)?;
    let rows = statement.query_map([gallery.to_string()], |row| {
        let known = Known {
            author: row.get(1)?,
            value: row.get(2)?,
            is_hidden: row.get(3)?,
        };
        Ok((row.get(0)?, known))
    })?;
    Ok(rows.collect::<Result<_, _>>()?)
}

fn to_text(value: &FeedbackValue) -> (&'static str, String) {
    match value {
        FeedbackValue::Comment(text) => ("comment", text.clone()),
        FeedbackValue::Rating(stars) => ("rating", stars.to_string()),
        FeedbackValue::Color(color) => ("color", color.as_str().to_string()),
    }
}

fn from_text(kind: &str, value: String) -> Result<FeedbackValue, CatalogError> {
    let known = match kind {
        "comment" => return Ok(FeedbackValue::Comment(value)),
        "rating" => value.parse().ok().map(FeedbackValue::Rating),
        "color" => ColorLabel::from_name(&value).map(FeedbackValue::Color),
        _ => None,
    };
    known.ok_or_else(|| CatalogError::Damaged(format!("{value} is no {kind}")))
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use lumenark_core::{GalleryState, VisitorRights};

    use super::*;
    use crate::galleries::tests::gallery;

    struct Setup {
        catalog: Catalog,
        gallery: Uuid,
        image: ImageId,
        photo: Uuid,
    }

    impl Setup {
        fn new() -> Self {
            let catalog = Catalog::in_memory().unwrap();
            let gallery = gallery("Wedding", 1);
            let (image, photo) = (ImageId::new(), Uuid::new_v4());
            let photos = [(image, "a.jpg".to_string())];
            catalog.publish_photos(&gallery, &photos, None).unwrap();
            catalog
                .set_gallery_photo_id(gallery.id, image, Some(photo))
                .unwrap();
            Self {
                catalog,
                gallery: gallery.id,
                image,
                photo,
            }
        }

        fn store(&self, received: &[Contribution]) -> usize {
            let all = FeedbackChoice::default();
            (self.catalog)
                .store_feedback(self.gallery, all, received, false)
                .unwrap()
        }

        fn contribution(&self, value: FeedbackValue) -> Contribution {
            Contribution {
                id: Uuid::new_v4(),
                photo: self.photo,
                author: "Anna".into(),
                value,
                time: Utc::now(),
                is_hidden: false,
            }
        }

        fn shown(&self) -> Vec<Feedback> {
            self.catalog.feedback(self.image).unwrap()
        }

        fn new_count(&self) -> usize {
            let photos = self.catalog.photos_with_new_feedback().unwrap();
            photos.get(&self.image).copied().unwrap_or_default()
        }
    }

    #[test]
    fn test_new_and_changed_feedback_is_marked_until_seen() {
        let setup = Setup::new();
        let mut rating = setup.contribution(FeedbackValue::Rating(2));
        let comment = setup.contribution(FeedbackValue::Comment("Nice".into()));
        let unknown = Contribution {
            photo: Uuid::new_v4(),
            ..setup.contribution(FeedbackValue::Rating(1))
        };
        let received = [rating.clone(), comment.clone(), unknown];
        assert_eq!(setup.store(&received), 2);
        assert_eq!(setup.new_count(), 2);
        let shown = setup.shown();
        assert_eq!(shown.len(), 2);
        assert!(shown.iter().all(|one| one.is_new && one.author == "Anna"));

        let ids: Vec<_> = shown.iter().map(|one| one.id).collect();
        setup.catalog.mark_feedback_seen(&ids).unwrap();
        assert_eq!(setup.store(&received), 0);
        assert_eq!(setup.new_count(), 0);
        rating.value = FeedbackValue::Rating(5);
        // The other one is not known to the Hub any more.
        assert_eq!(setup.store(&[rating]), 1);
        let shown = setup.shown();
        assert_eq!(shown.len(), 1);
        assert_eq!(shown[0].value, FeedbackValue::Rating(5));
        assert!(shown[0].is_new);
        assert_eq!(setup.catalog.feedback_count(setup.gallery).unwrap(), 1);
    }

    #[test]
    fn test_only_the_user_can_show_hidden_feedback_again() {
        let setup = Setup::new();
        let color = setup.contribution(FeedbackValue::Color(ColorLabel::Blue));
        let mut comment = setup.contribution(FeedbackValue::Comment("No".into()));
        setup.store(&[color.clone(), comment.clone()]);
        // The visitor deleted it.
        let deleted = Contribution {
            is_hidden: true,
            ..color
        };
        setup.store(&[deleted.clone(), comment.clone()]);
        assert_eq!(setup.shown().len(), 1);
        assert_eq!(setup.new_count(), 1);

        let hide = |is_hidden| {
            let catalog = &setup.catalog;
            catalog.set_feedback_hidden(comment.id, is_hidden).unwrap();
        };
        hide(true);
        comment.is_hidden = true;
        assert_eq!(setup.store(&[deleted.clone(), comment.clone()]), 0);
        let shown = setup.shown();
        assert!(shown[0].is_hidden && !shown[0].is_new);
        hide(false);
        comment.is_hidden = false;
        assert_eq!(setup.store(&[deleted, comment.clone()]), 0);
        assert!(!setup.shown()[0].is_hidden);
        assert_eq!(setup.new_count(), 0);
    }

    #[test]
    fn test_feedback_stays_with_photos_that_left_the_gallery() {
        let setup = Setup::new();
        let comment = setup.contribution(FeedbackValue::Comment("Nice".into()));
        let rating = setup.contribution(FeedbackValue::Rating(3));
        setup.store(&[comment.clone(), rating.clone()]);
        let catalog = &setup.catalog;
        catalog
            .remove_gallery_photo(setup.gallery, setup.image)
            .unwrap();
        assert_eq!(setup.store(&[comment.clone(), rating.clone()]), 0);
        assert_eq!(setup.shown().len(), 2);

        // The user only wants comments now.
        let wanted = FeedbackChoice {
            comments: true,
            ratings: false,
        };
        let received = [comment.clone(), rating];
        catalog
            .store_feedback(setup.gallery, wanted, &received, true)
            .unwrap();
        assert_eq!(setup.shown()[0].id, comment.id);
        assert_eq!(setup.shown().len(), 1);
        assert!(
            catalog
                .gallery(setup.gallery)
                .unwrap()
                .unwrap()
                .has_all_feedback
        );
        let other = catalog.store_feedback(Uuid::new_v4(), wanted, &received, false);
        assert_eq!(other.unwrap(), 0);
    }

    #[test]
    fn test_ask_until_all_feedback_is_here() {
        let now = Utc::now();
        let mut gallery = gallery("Wedding", 1);
        gallery.state = GalleryState::Ready;
        assert!(!gallery.can_have_feedback(now));
        gallery.share = Some(Uuid::new_v4());
        gallery.has_all_feedback = true;
        assert!(gallery.can_have_feedback(now));
        // The last ones can have arrived just before.
        for has_all in [false, true] {
            gallery.has_all_feedback = has_all;
            assert_eq!(gallery.can_have_feedback(gallery.expires_at), !has_all);
            gallery.rights = VisitorRights::View;
            assert_eq!(gallery.can_have_feedback(now), !has_all);
            gallery.rights = VisitorRights::Comment;
        }
        gallery.state = GalleryState::Ended;
        assert!(!gallery.can_have_feedback(now));
    }
}
