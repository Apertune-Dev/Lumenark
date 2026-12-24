//! Correcting when photos were taken.

use std::collections::HashSet;

use chrono::{Datelike, NaiveDateTime, TimeDelta};
use lumenark_catalog::{Catalog, LibraryChange, PhotoValue};
use lumenark_core::ImageId;

use crate::error::ServiceError;
use crate::library::Library;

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

        let paths = ids.iter().filter_map(|id| Some(&self.image(*id)?.path));
        let paths: HashSet<_> = paths.collect();
        let same_shots = self.images().iter();
        let same_shots = same_shots.filter(|image| paths.contains(&image.path));
        let same_shots: Vec<_> = same_shots.map(|image| image.id).collect();

        let mut times = Vec::new();
        let mut changes = Vec::new();
        for time in self.preview_times(&same_shots, change) {
            if let (Some(new), Some(image)) = (time.new, self.image(time.photo))
                && time.new != time.old
            {
                times.push((time.photo, new));
                changes.push(LibraryChange::Value {
                    image: time.photo,
                    before: PhotoValue::CaptureTime {
                        time: time.old,
                        is_known: image.has_capture_time,
                    },
                    after: PhotoValue::CaptureTime {
                        time: time.new,
                        is_known: true,
                    },
                });
            }
        }
        catalog.set_capture_times(&times)?;
        for (id, time) in times {
            self.update(&[id], |image| {
                image.captured_at = Some(time);
                image.has_capture_time = true;
            });
        }
        self.sort();
        self.record(catalog, "Capture time", changes);
        Ok(count)
    }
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
    fn test_photos_that_stay_as_they_are() {
        let (catalog, mut library, ids) = library(&[None, Some("9999-12-31 23:00:00")]);
        let later = TimeChange::Move(TimeDelta::hours(2));
        assert_eq!(library.change_times(&catalog, &ids, later).unwrap(), 0);
        assert_eq!(library.name_of_undo(), None);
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
