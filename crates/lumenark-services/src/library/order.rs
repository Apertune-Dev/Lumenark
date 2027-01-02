//! The order in which the library shows photos.

use std::cmp::Reverse;

use chrono::NaiveDateTime;
use lumenark_core::{ColorLabel, ImageId, ImageRef, PhotoFilter, PhotoOrder, Place, SortKey};

use super::Library;

/// When a photo was taken, or added to the library if that is not known.
pub(super) fn time_of(image: &ImageRef) -> NaiveDateTime {
    image
        .captured_at
        .unwrap_or_else(|| image.imported_at.naive_utc())
}

impl Library {
    /// Like [`Self::photos`], in the order that the user chose.
    pub fn photos_in_order(
        &self,
        place: Place,
        filter: &PhotoFilter,
        order: PhotoOrder,
    ) -> Vec<ImageId> {
        // They have the latest first, which stays for photos that are equal.
        let mut ids = self.photos(place, filter);
        let PhotoOrder { key, is_reversed } = order;
        match key {
            SortKey::CaptureTime if !is_reversed => {}
            SortKey::CaptureTime => self.sort_by(&mut ids, false, time_of),
            SortKey::ImportTime => self.sort_by(&mut ids, !is_reversed, |image| image.imported_at),
            SortKey::FileName => {
                self.sort_by(&mut ids, is_reversed, |image| name_key(&image.filename));
            }
            SortKey::Rating => self.sort_by(&mut ids, !is_reversed, |image| image.rating),
            SortKey::ColorLabel => {
                self.sort_by(&mut ids, is_reversed, |image| position_of(image.label));
                let has_label = |id| self.image(id).is_some_and(|image| image.label.is_some());
                ids.sort_by_key(|id| !has_label(*id));
            }
        }
        ids
    }

    /// Put the smallest value first, or the largest one. Equal photos stay as they are.
    fn sort_by<K: Ord>(
        &self,
        ids: &mut [ImageId],
        largest_first: bool,
        value: impl Fn(&ImageRef) -> K,
    ) {
        let value = |id: &ImageId| self.image(*id).map(&value);
        if largest_first {
            ids.sort_by_cached_key(|id| Reverse(value(id)));
        } else {
            ids.sort_by_cached_key(value);
        }
    }
}

fn position_of(label: Option<ColorLabel>) -> Option<usize> {
    ColorLabel::ALL
        .iter()
        .position(|other| Some(*other) == label)
}

/// Compares names without upper and lower case, and numbers in them by their value.
fn name_key(name: &str) -> Vec<u8> {
    let name = name.to_lowercase();
    let mut key = Vec::with_capacity(name.len() + 8);
    let mut rest = name.as_str();
    while let Some(first) = rest.chars().next() {
        let is_number = first.is_ascii_digit();
        let end = rest.find(|c: char| c.is_ascii_digit() != is_number);
        let (part, next) = rest.split_at(end.unwrap_or(rest.len()));
        if is_number {
            // A longer number is larger, so its length comes first. The zero keeps numbers in
            // their place between other characters.
            let digits = part.trim_start_matches('0');
            key.push(b'0');
            key.extend((digits.len() as u32).to_be_bytes());
            key.extend(digits.bytes());
        } else {
            key.extend(part.bytes());
        }
        rest = next;
    }
    key
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, NaiveDate, Utc};
    use lumenark_catalog::Catalog;
    use lumenark_core::ImageFormat;

    use super::*;

    /// A photo with the day it was taken, the day it was imported, a rating, and a label.
    type Photo = (&'static str, Option<u32>, u32, u8, Option<ColorLabel>);

    fn library(photos: &[Photo]) -> Library {
        let catalog = Catalog::in_memory().unwrap();
        for (path, taken, imported, rating, label) in photos {
            let noon = |day| {
                let day = NaiveDate::from_ymd_opt(2025, 3, day).unwrap();
                day.and_hms_opt(12, 0, 0).unwrap()
            };
            let path = format!("/photos/{path}").into();
            let mut image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, String::new());
            image.captured_at = taken.map(noon);
            image.imported_at = DateTime::<Utc>::from_naive_utc_and_offset(noon(*imported), Utc);
            image.rating = *rating;
            image.label = *label;
            catalog.insert_image(&image).unwrap();
        }
        Library::load(&catalog).unwrap()
    }

    fn names(library: &Library, key: SortKey, is_reversed: bool) -> Vec<&str> {
        let order = PhotoOrder { key, is_reversed };
        let ids = library.photos_in_order(Place::AllPhotos, &PhotoFilter::default(), order);
        let names = ids.iter().map(|id| library.image(*id).unwrap());
        names.map(|image| image.filename.as_str()).collect()
    }

    #[test]
    fn test_each_order_in_both_directions() {
        let (red, blue) = (Some(ColorLabel::Red), Some(ColorLabel::Blue));
        let library = library(&[
            ("b.jpg", Some(1), 9, 3, blue),
            ("a.jpg", Some(2), 8, 0, None),
            ("c.jpg", Some(3), 7, 5, red),
        ]);
        for (key, expected, reversed) in [
            (SortKey::CaptureTime, "c a b", "b a c"),
            (SortKey::ImportTime, "b a c", "c a b"),
            (SortKey::FileName, "a b c", "c b a"),
            (SortKey::Rating, "c b a", "a b c"),
            // Without a label is last in both directions.
            (SortKey::ColorLabel, "c b a", "b c a"),
        ] {
            let sorted = |is_reversed| {
                let names = names(&library, key, is_reversed);
                names.join(" ").replace(".jpg", "")
            };
            assert_eq!(sorted(false), expected, "{key:?}");
            assert_eq!(sorted(true), reversed, "{key:?} reversed");
        }
    }

    #[test]
    fn test_equal_photos_have_the_latest_first() {
        let library = library(&[
            ("a.jpg", Some(1), 9, 2, None),
            ("b.jpg", Some(3), 9, 2, None),
            ("c.jpg", Some(2), 9, 2, None),
        ]);
        for key in [SortKey::ImportTime, SortKey::Rating, SortKey::ColorLabel] {
            for is_reversed in [false, true] {
                let names = names(&library, key, is_reversed);
                assert_eq!(names, ["b.jpg", "c.jpg", "a.jpg"], "{key:?}");
            }
        }
    }

    #[test]
    fn test_the_same_name_in_several_folders_has_the_latest_first() {
        let library = library(&[
            ("x/a.jpg", Some(1), 9, 0, None),
            ("y/a.jpg", Some(3), 9, 0, None),
            ("z/A.jpg", Some(2), 9, 0, None),
        ]);
        for is_reversed in [false, true] {
            let order = PhotoOrder {
                key: SortKey::FileName,
                is_reversed,
            };
            let ids = library.photos_in_order(Place::AllPhotos, &PhotoFilter::default(), order);
            let images = ids.iter().map(|id| library.image(*id).unwrap());
            let days: Vec<_> = images.map(|image| image.captured_at.unwrap()).collect();
            assert!(days.is_sorted_by(|a, b| a > b));
        }
    }

    #[test]
    fn test_photos_taken_at_the_same_time_stay_in_the_order_of_their_files() {
        let library = library(&[
            ("2.jpg", Some(1), 9, 0, None),
            ("1.jpg", Some(1), 9, 0, None),
            ("3.jpg", Some(2), 9, 0, None),
        ]);
        let names = |is_reversed| names(&library, SortKey::CaptureTime, is_reversed);
        assert_eq!(names(false), ["3.jpg", "1.jpg", "2.jpg"]);
        assert_eq!(names(true), ["1.jpg", "2.jpg", "3.jpg"]);
    }

    #[test]
    fn test_a_photo_without_a_capture_time_uses_its_import() {
        let library = library(&[
            ("a.jpg", Some(1), 9, 0, None),
            ("b.jpg", None, 2, 0, None),
            ("c.jpg", Some(3), 9, 0, None),
        ]);
        let names = names(&library, SortKey::CaptureTime, true);
        assert_eq!(names, ["a.jpg", "b.jpg", "c.jpg"]);
    }

    #[test]
    fn test_numbers_in_names_have_their_value() {
        let sorted = [
            "2.jpg",
            "010.jpg",
            "100.jpg",
            "DSC_9.jpg",
            "dsc_10.JPG",
            "DSC_10a.jpg",
            "img_1_2.jpg",
            "IMG_1_10.jpg",
            "IMG_99999999999999999999999.jpg",
            "Zoo.jpg",
            "ärger.jpg",
        ];
        let mut names = sorted;
        names.reverse();
        names.sort_by_key(|name| name_key(name));
        assert_eq!(names, sorted);
    }

    #[test]
    fn test_the_order_keeps_the_filter_and_the_place() {
        let library = library(&[
            ("a.jpg", Some(1), 9, 1, None),
            ("b.jpg", Some(2), 9, 4, None),
            ("c.jpg", Some(3), 9, 5, None),
        ]);
        let filter = PhotoFilter {
            min_rating: 2,
            ..PhotoFilter::default()
        };
        let order = PhotoOrder {
            key: SortKey::Rating,
            is_reversed: true,
        };
        let shown = library.photos_in_order(Place::Unsorted, &filter, order);
        let ratings = shown.iter().map(|id| library.image(*id).unwrap().rating);
        assert_eq!(ratings.collect::<Vec<_>>(), [4, 5]);
    }
}
