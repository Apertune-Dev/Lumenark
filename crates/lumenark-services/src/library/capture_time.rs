//! Correcting when photos were taken.

use std::collections::HashSet;

use chrono::{Datelike, NaiveDateTime, TimeDelta};
use lumenark_catalog::{CaptureTimeUpdate, Catalog, LibraryChange, PhotoValue};
use lumenark_core::{CaptureTimeDetails, CaptureTimeProvenance, ImageId, ImageRef};

use crate::error::ServiceError;
use crate::library::{Library, LibraryStepKind};

/// How to correct the times of photos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeChange {
    /// Later, or earlier if it is negative.
    Move(TimeDelta),
    /// The exact time of one photo. The others move by the same amount.
    Align { photo: ImageId, time: NaiveDateTime },
}

/// What a [`TimeChange`] does to a photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NewTime {
    pub photo: ImageId,
    /// `None` if it is unknown.
    pub old: Option<NaiveDateTime>,
    /// `None` if the photo has to stay as it is.
    pub new: Option<NaiveDateTime>,
}

impl Library {
    /// What a change would do, in the order of `ids`.
    pub fn preview_times(&self, ids: &[ImageId], change: TimeChange) -> Vec<NewTime> {
        let time_of = |id| self.image(id).and_then(|image| image.captured_at);
        let delta = match change {
            TimeChange::Move(delta) => Some(delta),
            TimeChange::Align { photo, time } => time_of(photo).map(|old| time - old),
        };
        let new_time = |id, old: Option<NaiveDateTime>| match change {
            TimeChange::Align { photo, time } if photo == id => Some(time),
            _ => old?.checked_add_signed(delta?),
        };
        // EXIF dates have four digits for the year.
        let is_valid = |time: &NaiveDateTime| (1..=9999).contains(&time.year());
        let times = ids.iter().map(|&photo| {
            let old = time_of(photo);
            let new = new_time(photo, old).filter(is_valid);
            NewTime { photo, old, new }
        });
        times.collect()
    }

    /// Change when photos were taken, together with their virtual copies. Returns how many of
    /// `ids` have another time now.
    pub fn change_times(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        change: TimeChange,
    ) -> Result<usize, ServiceError> {
        let is_new = |time: &NewTime| time.new.is_some() && time.new != time.old;
        let count = self
            .preview_times(ids, change)
            .iter()
            .filter(|t| is_new(t))
            .count();

        let mut edits = Vec::new();
        for time in self.preview_times(&self.same_shot_ids(ids), change) {
            let (Some(new), Some(image)) = (time.new, self.image(time.photo)) else {
                continue;
            };
            if time.new == time.old {
                continue;
            }
            let mut details = user_details(image);
            if let Some(old) = time.old {
                details.mark_user(old, image.has_capture_time);
            } else {
                details.provenance = CaptureTimeProvenance::User;
            }
            let update = CaptureTimeUpdate {
                time: new,
                is_known: true,
                details: Some(details),
            };
            if let Some(edit) = edited_time(image, update) {
                edits.push(edit);
            }
        }
        self.apply_time_edits(catalog, edits, LibraryStepKind::CaptureTime)?;
        Ok(count)
    }

    /// Change the numeric offset without changing local clock readings, including virtual copies.
    pub fn change_offset(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        offset_seconds: Option<i32>,
    ) -> Result<usize, ServiceError> {
        let mut edits = Vec::new();
        for id in self.same_shot_ids(ids) {
            let Some(image) = self.image(id) else {
                continue;
            };
            let Some(time) = image.captured_at else {
                continue;
            };
            let mut details = user_details(image);
            details.mark_user(time, image.has_capture_time);
            details.set_offset(offset_seconds);
            let update = CaptureTimeUpdate {
                time,
                is_known: image.has_capture_time,
                details: Some(details),
            };
            if let Some(edit) = edited_time(image, update) {
                edits.push(edit);
            }
        }
        let count = edits.iter().filter(|edit| ids.contains(&edit.id)).count();
        self.apply_time_edits(catalog, edits, LibraryStepKind::CaptureTimeOffset)?;
        Ok(count)
    }

    /// Restore the original file values, including their known/estimated flags and virtual copies.
    pub fn reset_capture_times(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
    ) -> Result<usize, ServiceError> {
        let mut edits = Vec::new();
        for id in self.same_shot_ids(ids) {
            let Some(image) = self.image(id) else {
                continue;
            };
            let Some(details) = &image.capture_time_details else {
                continue;
            };
            let (Some(original), Some(reset)) = (details.original.clone(), details.reset()) else {
                continue;
            };
            let update = CaptureTimeUpdate {
                time: original.local,
                is_known: original.has_capture_time,
                details: Some(reset),
            };
            if let Some(edit) = edited_time(image, update) {
                edits.push(edit);
            }
        }
        let count = edits.iter().filter(|edit| ids.contains(&edit.id)).count();
        self.apply_time_edits(catalog, edits, LibraryStepKind::ResetCaptureTime)?;
        Ok(count)
    }

    fn same_shot_ids(&self, ids: &[ImageId]) -> Vec<ImageId> {
        let paths = ids.iter().filter_map(|id| Some(&self.image(*id)?.path));
        let paths: HashSet<_> = paths.collect();
        self.images()
            .iter()
            .filter(|image| paths.contains(&image.path))
            .map(|image| image.id)
            .collect()
    }

    fn apply_time_edits(
        &mut self,
        catalog: &Catalog,
        edits: Vec<EditedTime>,
        kind: LibraryStepKind,
    ) -> Result<(), ServiceError> {
        if edits.is_empty() {
            return Ok(());
        }
        let changes = edits
            .iter()
            .map(|edit| LibraryChange::Value {
                image: edit.id,
                before: edit.before.clone(),
                after: updated_value(&edit.update),
            })
            .collect();
        let updates: Vec<_> = edits
            .into_iter()
            .map(|edit| (edit.id, edit.update))
            .collect();
        catalog.set_capture_times(&updates)?;
        for (id, update) in &updates {
            self.update(&[*id], |image| {
                image.captured_at = Some(update.time);
                image.has_capture_time = update.is_known;
                image.capture_time_details = update.details.clone();
            });
        }
        self.sort();
        self.record(catalog, kind, changes);
        Ok(())
    }
}

struct EditedTime {
    id: ImageId,
    before: PhotoValue,
    update: CaptureTimeUpdate,
}

fn capture_value(image: &ImageRef) -> PhotoValue {
    PhotoValue::CaptureTime {
        time: image.captured_at,
        is_known: image.has_capture_time,
        details: image.capture_time_details.clone().map(Box::new),
    }
}

fn updated_value(update: &CaptureTimeUpdate) -> PhotoValue {
    PhotoValue::CaptureTime {
        time: Some(update.time),
        is_known: update.is_known,
        details: update.details.clone().map(Box::new),
    }
}

fn edited_time(image: &ImageRef, update: CaptureTimeUpdate) -> Option<EditedTime> {
    let before = capture_value(image);
    (before != updated_value(&update)).then_some(EditedTime {
        id: image.id,
        before,
        update,
    })
}

fn user_details(image: &ImageRef) -> CaptureTimeDetails {
    image.capture_time_details.clone().unwrap_or_else(|| {
        let provenance = if image.has_capture_time {
            CaptureTimeProvenance::Legacy
        } else {
            CaptureTimeProvenance::FileModified
        };
        CaptureTimeDetails::new(provenance)
    })
}

#[cfg(test)]
mod tests {
    use lumenark_core::{ImageFormat, ImageRef, PhotoFilter, Place};

    use super::*;

    fn time(text: &str) -> NaiveDateTime {
        NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S").unwrap()
    }

    fn library(times: &[Option<&str>]) -> (Catalog, Library, Vec<ImageId>) {
        let catalog = Catalog::in_memory().unwrap();
        let ids = (0..).zip(times).map(|(number, text)| {
            let path = format!("/{number}.jpg").into();
            let mut image = ImageRef::new(path, 6, 4, ImageFormat::Jpeg, String::new());
            image.captured_at = text.map(time);
            image.has_capture_time = number != 0;
            catalog.insert_image(&image).unwrap();
            image.id
        });
        let ids = ids.collect();
        let library = Library::load(&catalog).unwrap();
        (catalog, library, ids)
    }

    fn times(library: &Library, ids: &[ImageId]) -> Vec<Option<NaiveDateTime>> {
        let time = |id: &ImageId| library.image(*id).unwrap().captured_at;
        ids.iter().map(time).collect()
    }

    fn order(library: &Library) -> Vec<ImageId> {
        library.photos(Place::AllPhotos, &PhotoFilter::default())
    }

    #[test]
    fn test_align_undo_and_redo() {
        let (catalog, _, mut ids) = library(&[
            Some("2025-05-01 10:00:00"),
            Some("2025-05-01 11:00:00"),
            Some("2025-05-01 12:30:00"),
        ]);
        let copy = catalog.create_variant(ids[1]).unwrap().id;
        let mut library = Library::load(&catalog).unwrap();
        let before = order(&library);
        assert_eq!(before, [ids[2], ids[1], copy, ids[0]]);

        let change = TimeChange::Align {
            photo: ids[0],
            time: time("2025-05-01 12:00:00"),
        };
        let count = library.change_times(&catalog, &ids[..2], change).unwrap();
        assert_eq!(count, 2);
        ids.push(copy);
        let expected = [
            "2025-05-01 12:00:00",
            "2025-05-01 13:00:00",
            "2025-05-01 12:30:00",
            "2025-05-01 13:00:00",
        ];
        let expected = expected.map(|text| Some(time(text)));
        assert_eq!(times(&library, &ids), expected);
        assert_eq!(order(&library), [ids[1], copy, ids[2], ids[0]]);
        assert!(library.image(ids[0]).unwrap().has_capture_time);
        assert_eq!(catalog.pending_sidecars(9).unwrap().len(), 3);

        library.undo(&catalog).unwrap();
        assert_eq!(order(&library), before);
        assert!(!library.image(ids[0]).unwrap().has_capture_time);
        assert_eq!(library.undo(&catalog).unwrap(), None);
        library.redo(&catalog).unwrap();
        assert_eq!(times(&library, &ids), expected);
        let loaded = Library::load(&catalog).unwrap();
        assert_eq!(times(&loaded, &ids), expected);
        assert_eq!(order(&loaded), order(&library));
    }

    #[test]
    fn test_details_offset_undo_and_reset_after_reload() {
        let (catalog, _, ids) = library(&[Some("2025-05-01 10:00:00")]);
        let id = ids[0];
        let original_time = time("2025-05-01 10:00:00");
        let original = CaptureTimeDetails::from_source(
            original_time,
            true,
            Some(7_200),
            Some("Europe/Helsinki".into()),
            CaptureTimeProvenance::Exif,
            "original raw".into(),
        );
        catalog
            .set_capture_times(&[(
                id,
                CaptureTimeUpdate {
                    time: original_time,
                    is_known: true,
                    details: Some(original.clone()),
                },
            )])
            .unwrap();
        let copy = catalog.create_variant(id).unwrap().id;
        let mut library = Library::load(&catalog).unwrap();

        let moved = TimeChange::Move(TimeDelta::hours(2));
        assert_eq!(library.change_times(&catalog, &ids, moved).unwrap(), 1);
        for photo in [id, copy] {
            let image = library.image(photo).unwrap();
            let details = image.capture_time_details.as_ref().unwrap();
            assert_eq!(details.offset_seconds, Some(7_200));
            assert_eq!(details.zone_name.as_deref(), Some("Europe/Helsinki"));
            assert_eq!(details.provenance, CaptureTimeProvenance::User);
            assert_eq!(details.original.as_ref().unwrap().local, original_time);
        }
        library.undo(&catalog).unwrap();
        assert_eq!(
            library.image(id).unwrap().capture_time_details,
            Some(original.clone())
        );
        library.redo(&catalog).unwrap();

        assert_eq!(
            library.change_offset(&catalog, &ids, Some(19_800)).unwrap(),
            1
        );
        for photo in [id, copy] {
            let image = library.image(photo).unwrap();
            assert_eq!(image.captured_at, Some(time("2025-05-01 12:00:00")));
            let details = image.capture_time_details.as_ref().unwrap();
            assert_eq!(details.offset_seconds, Some(19_800));
            assert_eq!(details.zone_name, None);
            assert_eq!(details.original.as_ref().unwrap().local, original_time);
        }
        library.undo(&catalog).unwrap();
        assert_eq!(
            library
                .image(copy)
                .unwrap()
                .capture_time_details
                .as_ref()
                .unwrap()
                .offset_seconds,
            Some(7_200)
        );
        library.redo(&catalog).unwrap();

        // Undo history is intentionally in-memory; the edited values and original are not.
        let mut loaded = Library::load(&catalog).unwrap();
        assert_eq!(loaded.reset_capture_times(&catalog, &ids).unwrap(), 1);
        for photo in [id, copy] {
            let image = loaded.image(photo).unwrap();
            assert_eq!(image.captured_at, Some(original_time));
            assert!(image.has_capture_time);
            assert_eq!(image.capture_time_details, Some(original.clone()));
        }
        let loaded = Library::load(&catalog).unwrap();
        assert_eq!(
            loaded.image(copy).unwrap().capture_time_details,
            Some(original)
        );
    }

    #[test]
    fn test_photos_that_stay_as_they_are() {
        let (catalog, mut library, ids) = library(&[None, Some("9999-12-31 23:00:00")]);
        let later = TimeChange::Move(TimeDelta::hours(2));
        assert_eq!(library.change_times(&catalog, &ids, later).unwrap(), 0);
        assert_eq!(library.kind_of_undo(), None);
        let preview = library.preview_times(&ids, later);
        assert!(preview.iter().all(|time| time.new.is_none()));

        // The others cannot move by an unknown amount.
        let new = time("2025-05-01 12:00:00");
        let change = TimeChange::Align {
            photo: ids[0],
            time: new,
        };
        assert_eq!(library.change_times(&catalog, &ids, change).unwrap(), 1);
        assert_eq!(times(&library, &ids)[0], Some(new));

        let earlier = TimeChange::Move(-TimeDelta::hours(2));
        assert_eq!(library.change_times(&catalog, &ids, earlier).unwrap(), 2);
        assert_eq!(times(&library, &ids)[0], Some(time("2025-05-01 10:00:00")));
        let same = TimeChange::Move(TimeDelta::zero());
        assert_eq!(library.change_times(&catalog, &ids, same).unwrap(), 0);
        assert!(library.change_times(&catalog, &[], earlier).unwrap() == 0);
    }
}
