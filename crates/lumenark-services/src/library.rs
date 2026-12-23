//! The photo library: which photos are shown, and how they are organized.

use std::collections::{HashMap, HashSet};

use chrono::NaiveDate;
use lumenark_catalog::Catalog;
use lumenark_core::{ColorLabel, Flag, Folder, FolderId, ImageId, ImageRef};

use crate::error::ServiceError;

/// A part of the library that can be shown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Place {
    #[default]
    AllPhotos,
    /// Photos that are in no virtual folder.
    Unsorted,
    /// A virtual folder with all of its subfolders.
    Folder(FolderId),
}

/// Conditions for photos to be shown. All of them must be met.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PhotoFilter {
    /// Part of the file name. Upper and lower case are the same.
    pub text: String,
    pub min_rating: u8,
    /// Shows photos with any of these labels, or all photos if empty.
    pub labels: Vec<ColorLabel>,
    pub flag: Option<Flag>,
    /// First day on which a photo was taken.
    pub from: Option<NaiveDate>,
    /// Last day on which a photo was taken.
    pub to: Option<NaiveDate>,
}

impl PhotoFilter {
    pub fn is_active(&self) -> bool {
        *self != Self::default()
    }

    fn matches(&self, image: &ImageRef) -> bool {
        let day = image.captured_at.map(|time| time.date());
        image.rating >= self.min_rating
            && (self.labels.is_empty() || image.label.is_some_and(|l| self.labels.contains(&l)))
            && self.flag.is_none_or(|flag| image.flag == flag)
            && self.from.is_none_or(|from| day.is_some_and(|d| d >= from))
            && self.to.is_none_or(|to| day.is_some_and(|d| d <= to))
            && (self.text.is_empty()
                || image
                    .filename
                    .to_lowercase()
                    .contains(&self.text.to_lowercase()))
    }
}

/// Everything in the catalog except for edits, kept in memory to show it quickly.
///
/// Changes are written to the catalog first. If that fails, nothing changes.
#[derive(Default)]
pub struct Library {
    /// The latest photos first.
    images: Vec<ImageRef>,
    positions: HashMap<ImageId, usize>,
    folders: Vec<Folder>,
    contents: HashMap<FolderId, HashSet<ImageId>>,
}

impl Library {
    pub fn load(catalog: &Catalog) -> Result<Self, ServiceError> {
        // An import may add photos at the same time.
        catalog.read_consistently(Self::read)
    }

    fn read(catalog: &Catalog) -> Result<Self, ServiceError> {
        let mut images = catalog.list_images()?;
        images.sort_by(|a, b| {
            let time = |image: &ImageRef| {
                image
                    .captured_at
                    .unwrap_or_else(|| image.imported_at.naive_utc())
            };
            time(b)
                .cmp(&time(a))
                .then_with(|| a.path.cmp(&b.path))
                .then_with(|| a.variant.cmp(&b.variant))
        });
        let positions = images.iter().enumerate().map(|(i, image)| (image.id, i));
        Ok(Self {
            positions: positions.collect(),
            images,
            folders: catalog.folders()?,
            contents: catalog.folder_contents()?,
        })
    }

    pub fn image(&self, id: ImageId) -> Option<&ImageRef> {
        self.images.get(*self.positions.get(&id)?)
    }

    /// All virtual folders, sorted by name.
    pub fn folders(&self) -> &[Folder] {
        &self.folders
    }

    /// Photos in a place that match the filter, each once, the latest first.
    pub fn photos(&self, place: Place, filter: &PhotoFilter) -> Vec<ImageId> {
        let members = self.members(place);
        self.images
            .iter()
            .filter(|image| match place {
                Place::AllPhotos => true,
                Place::Unsorted => !members.contains(&image.id),
                Place::Folder(_) => members.contains(&image.id),
            })
            .filter(|image| filter.matches(image))
            .map(|image| image.id)
            .collect()
    }

    /// Number of photos in a place.
    pub fn count(&self, place: Place) -> usize {
        match place {
            Place::AllPhotos => self.images.len(),
            Place::Unsorted => self.images.len() - self.members(place).len(),
            Place::Folder(_) => self.members(place).len(),
        }
    }

    /// Photos in a folder and its subfolders. For other places, photos in any folder.
    fn members(&self, place: Place) -> HashSet<ImageId> {
        let folders: Vec<FolderId> = match place {
            Place::AllPhotos => Vec::new(),
            Place::Unsorted => self.contents.keys().copied().collect(),
            Place::Folder(id) => self.with_subfolders(id),
        };
        let contents = folders.iter().filter_map(|id| self.contents.get(id));
        contents.flatten().copied().collect()
    }

    fn with_subfolders(&self, id: FolderId) -> Vec<FolderId> {
        let mut found = vec![id];
        let mut next = 0;
        while let Some(&parent) = found.get(next) {
            let children = self.folders.iter().filter(|f| f.parent == Some(parent));
            found.extend(children.map(|folder| folder.id));
            next += 1;
        }
        found
    }

    /// How many of the photos are directly in a folder.
    pub fn count_in_folder(&self, folder: FolderId, ids: &[ImageId]) -> usize {
        let Some(contents) = self.contents.get(&folder) else {
            return 0;
        };
        ids.iter().filter(|id| contents.contains(id)).count()
    }

    pub fn set_rating(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        rating: u8,
    ) -> Result<(), ServiceError> {
        catalog.set_rating(ids, rating)?;
        self.update(ids, |image| image.rating = rating);
        Ok(())
    }

    pub fn set_label(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        label: Option<ColorLabel>,
    ) -> Result<(), ServiceError> {
        catalog.set_label(ids, label)?;
        self.update(ids, |image| image.label = label);
        Ok(())
    }

    pub fn set_flag(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        flag: Flag,
    ) -> Result<(), ServiceError> {
        catalog.set_flag(ids, flag)?;
        self.update(ids, |image| image.flag = flag);
        Ok(())
    }

    fn update(&mut self, ids: &[ImageId], change: impl Fn(&mut ImageRef)) {
        for id in ids {
            if let Some(&position) = self.positions.get(id) {
                change(&mut self.images[position]);
            }
        }
    }

    /// Show photos in a virtual folder as well. No file is moved.
    pub fn add_to_folder(
        &mut self,
        catalog: &Catalog,
        folder: FolderId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        catalog.add_to_folder(folder, ids)?;
        self.contents.entry(folder).or_default().extend(ids);
        Ok(())
    }

    /// Stop showing photos in a virtual folder and its subfolders. They stay in the
    /// library.
    pub fn remove_from_folder(
        &mut self,
        catalog: &Catalog,
        folder: FolderId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        for folder in self.with_subfolders(folder) {
            catalog.remove_from_folder(folder, ids)?;
            if let Some(contents) = self.contents.get_mut(&folder) {
                ids.iter().for_each(|id| {
                    contents.remove(id);
                });
            }
        }
        Ok(())
    }

    /// Create a virtual folder. Adds a number if the name is taken.
    pub fn create_folder(
        &mut self,
        catalog: &Catalog,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<FolderId, ServiceError> {
        let id = catalog.create_folder(parent, name)?;
        self.folders = catalog.folders()?;
        Ok(id)
    }

    pub fn rename_folder(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        name: &str,
    ) -> Result<(), ServiceError> {
        catalog.rename_folder(id, name)?;
        self.folders = catalog.folders()?;
        Ok(())
    }

    /// Delete a virtual folder and its subfolders. The photos stay in the library.
    pub fn delete_folder(&mut self, catalog: &Catalog, id: FolderId) -> Result<(), ServiceError> {
        catalog.delete_folder(id)?;
        self.folders = catalog.folders()?;
        self.contents = catalog.folder_contents()?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageFormat;

    use super::*;

    fn library(names: &[&str]) -> (Catalog, Library, Vec<ImageId>) {
        let catalog = Catalog::in_memory().unwrap();
        let mut ids = Vec::new();
        for (day, name) in (1..).zip(names) {
            let path = format!("/photos/{name}").into();
            let mut image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, String::new());
            let date = NaiveDate::from_ymd_opt(2025, 3, day).unwrap();
            image.captured_at = date.and_hms_opt(23, 0, 0);
            catalog.insert_image(&image).unwrap();
            ids.push(image.id);
        }
        let library = Library::load(&catalog).unwrap();
        (catalog, library, ids)
    }

    #[test]
    fn test_places() {
        let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
        let all = PhotoFilter::default();
        let trips = library.create_folder(&catalog, None, "Trips").unwrap();
        let italy = library
            .create_folder(&catalog, Some(trips), "Italy")
            .unwrap();
        library.add_to_folder(&catalog, trips, &ids[..1]).unwrap();
        library.add_to_folder(&catalog, italy, &ids[..2]).unwrap();

        assert_eq!(
            library.photos(Place::AllPhotos, &all),
            [ids[2], ids[1], ids[0]]
        );
        // Each photo once, although one is in both folders.
        assert_eq!(library.photos(Place::Folder(trips), &all), [ids[1], ids[0]]);
        assert_eq!(library.count(Place::Folder(trips)), 2);
        assert_eq!(library.photos(Place::Unsorted, &all), [ids[2]]);
        assert_eq!(library.count(Place::Unsorted), 1);

        // Otherwise the photo would still be shown.
        library
            .remove_from_folder(&catalog, trips, &ids[..1])
            .unwrap();
        assert_eq!(library.photos(Place::Folder(trips), &all), [ids[1]]);
        assert_eq!(library.count(Place::AllPhotos), 3);

        // The memory contains the same as the catalog.
        let reloaded = Library::load(&catalog).unwrap();
        assert_eq!(reloaded.photos(Place::Folder(trips), &all), [ids[1]]);

        library.delete_folder(&catalog, trips).unwrap();
        assert_eq!(library.count(Place::Unsorted), 3);
    }

    #[test]
    fn test_filter() {
        let (catalog, mut library, ids) = library(&["IMG_1.jpg", "IMG_2.jpg", "DSC_3.jpg"]);
        library.set_rating(&catalog, &ids[1..], 4).unwrap();
        library
            .set_label(&catalog, &ids[..2], Some(ColorLabel::Red))
            .unwrap();
        library.set_flag(&catalog, &ids[..1], Flag::Pick).unwrap();

        let shown = |filter: PhotoFilter| {
            assert!(filter.is_active());
            library.photos(Place::AllPhotos, &filter)
        };
        let default = PhotoFilter::default;
        let day = |day| NaiveDate::from_ymd_opt(2025, 3, day);
        let rated = PhotoFilter {
            min_rating: 4,
            ..default()
        };
        assert_eq!(shown(rated.clone()), [ids[2], ids[1]]);
        let red = vec![ColorLabel::Red, ColorLabel::Blue];
        let rated_and_red = PhotoFilter {
            labels: red,
            ..rated
        };
        assert_eq!(shown(rated_and_red), [ids[1]]);
        let picked = PhotoFilter {
            flag: Some(Flag::Pick),
            ..default()
        };
        assert_eq!(shown(picked), [ids[0]]);
        let text = "img".to_string();
        assert_eq!(shown(PhotoFilter { text, ..default() }), [ids[1], ids[0]]);
        // Both days are included completely.
        let days = PhotoFilter {
            from: day(2),
            to: day(3),
            ..default()
        };
        assert_eq!(shown(days), [ids[2], ids[1]]);
        assert!(!default().is_active());
    }
}
