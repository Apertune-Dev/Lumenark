//! The photo library: which photos are shown, and how they are organized.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use chrono::{Datelike, Days, Local, NaiveDate};
use lumenark_catalog::Catalog;
use lumenark_core::{
    ColorLabel, Description, DescriptionTemplate, DescriptionText, Flag, Folder, FolderId, ImageId,
    ImageRef, Keyword, KeywordId, PhotoFilter, Place, ProjectSettings, SmartRule,
};

use crate::error::ServiceError;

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
    keywords: Vec<Keyword>,
    keyword_contents: HashMap<KeywordId, HashSet<ImageId>>,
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
            keywords: catalog.keywords()?,
            keyword_contents: catalog.keyword_contents()?,
        })
    }

    pub fn image(&self, id: ImageId) -> Option<&ImageRef> {
        self.images.get(*self.positions.get(&id)?)
    }

    /// All virtual folders, sorted by name.
    pub fn folders(&self) -> &[Folder] {
        &self.folders
    }

    /// All keywords, sorted by name.
    pub fn keywords(&self) -> &[Keyword] {
        &self.keywords
    }

    /// Photos in a place that match the filter, each once, the latest first.
    pub fn photos(&self, place: Place, filter: &PhotoFilter) -> Vec<ImageId> {
        self.photos_on(Local::now().date_naive(), place, filter)
    }

    fn photos_on(&self, today: NaiveDate, place: Place, filter: &PhotoFilter) -> Vec<ImageId> {
        let mut conditions = vec![Condition::new(self, today, place, filter)];
        if let Some(rule) = self.rule_of(place) {
            // The catalog never contains such a rule, but it would not end.
            if self.rule_of(rule.place).is_some() {
                return Vec::new();
            }
            conditions[0].members = None;
            conditions.push(Condition::new(self, today, rule.place, &rule.filter));
        }
        let images = self.images.iter();
        images
            .filter(|image| conditions.iter().all(|condition| condition.matches(image)))
            .map(|image| image.id)
            .collect()
    }

    /// The rule of a smart folder.
    pub fn rule_of(&self, place: Place) -> Option<&SmartRule> {
        let Place::Folder(id) = place else {
            return None;
        };
        let folder = self.folders.iter().find(|folder| folder.id == id)?;
        folder.rule.as_ref()
    }

    /// Whether a place still exists.
    pub fn has_place(&self, place: Place) -> bool {
        match place {
            Place::AllPhotos | Place::Unsorted => true,
            Place::Folder(id) => self.folders.iter().any(|folder| folder.id == id),
            Place::Keyword(id) => self.keywords.iter().any(|keyword| keyword.id == id),
        }
    }

    /// Number of photos in a place.
    pub fn count(&self, place: Place) -> usize {
        match place {
            Place::AllPhotos => self.images.len(),
            Place::Unsorted => self.images.len() - self.in_any_folder().len(),
            _ if self.rule_of(place).is_some() => self.photos(place, &PhotoFilter::default()).len(),
            Place::Folder(id) => self.in_folder(id).len(),
            Place::Keyword(id) => self.with_keyword(&[id]).len(),
        }
    }

    /// Number of photos in each folder, as [`Self::count`] returns it.
    pub fn folder_counts(&self) -> HashMap<FolderId, usize> {
        let nodes = self.folders.iter().map(|folder| (folder.id, folder.parent));
        let mut counts = tree_counts(nodes, &self.contents);
        for folder in self.folders.iter().filter(|folder| folder.rule.is_some()) {
            counts.insert(folder.id, self.count(Place::Folder(folder.id)));
        }
        counts
    }

    /// Number of photos with each keyword, as [`Self::count`] returns it.
    pub fn keyword_counts(&self) -> HashMap<KeywordId, usize> {
        let nodes = self.keywords.iter().map(|k| (k.id, k.parent));
        tree_counts(nodes, &self.keyword_contents)
    }

    fn in_any_folder(&self) -> HashSet<ImageId> {
        self.contents.values().flatten().copied().collect()
    }

    /// Photos in a folder and its subfolders. Smart folders inside of it do not count.
    fn in_folder(&self, id: FolderId) -> HashSet<ImageId> {
        let folders = self.with_subfolders(id);
        union(&self.contents, &folders)
    }

    /// Photos with any of the keywords or one inside of them.
    fn with_keyword(&self, ids: &[KeywordId]) -> HashSet<ImageId> {
        union(&self.keyword_contents, &self.with_inner_keywords(ids))
    }

    fn with_subfolders(&self, id: FolderId) -> Vec<FolderId> {
        let nodes = self.folders.iter().map(|folder| (folder.id, folder.parent));
        with_descendants(&[id], nodes)
    }

    fn with_inner_keywords(&self, ids: &[KeywordId]) -> Vec<KeywordId> {
        let nodes = self.keywords.iter().map(|k| (k.id, k.parent));
        with_descendants(ids, nodes)
    }

    /// How many of the photos are directly in a folder.
    pub fn count_in_folder(&self, folder: FolderId, ids: &[ImageId]) -> usize {
        count_in(self.contents.get(&folder), ids)
    }

    /// How many of the photos have exactly this keyword.
    pub fn count_with_keyword(&self, keyword: KeywordId, ids: &[ImageId]) -> usize {
        count_in(self.keyword_contents.get(&keyword), ids)
    }

    /// Remove photos from the library with their edits, ratings, and keywords. Their
    /// files stay on disk.
    pub fn remove_photos(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        catalog.delete_images(ids)?;
        *self = Self::load(catalog)?;
        Ok(())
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

    /// Change a text of photos, or remove it if `value` is empty.
    pub fn set_text(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        text: DescriptionText,
        value: &str,
    ) -> Result<(), ServiceError> {
        self.change_descriptions(catalog, ids, |_, description| {
            description.set_text(text, value);
        })?;
        Ok(())
    }

    /// Change where photos were taken, or remove it. Exports do not contain it then, even if the
    /// original does.
    pub fn set_location(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        location: Option<[f64; 2]>,
    ) -> Result<(), ServiceError> {
        self.change_descriptions(catalog, ids, |_, description| {
            description.set_location(location);
        })?;
        Ok(())
    }

    /// Fill in creator and copyright where they are missing. Returns the number of photos that
    /// changed.
    pub fn apply_template(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        template: &DescriptionTemplate,
    ) -> Result<usize, ServiceError> {
        self.change_descriptions(catalog, ids, |image, description| {
            let year = image.captured_at.map(|time| time.year());
            template.apply(description, year);
        })
    }

    fn change_descriptions(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        change: impl Fn(&ImageRef, &mut Description),
    ) -> Result<usize, ServiceError> {
        let changed = catalog.change_descriptions(ids, change)?;
        let count = changed.len();
        for (id, description) in changed {
            self.update(&[id], |image| image.description = description.clone());
        }
        Ok(count)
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
        let folders = self.with_subfolders(folder);
        catalog.remove_from_folders(&folders, ids)?;
        remove(&mut self.contents, &folders, ids);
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

    /// Create a smart folder at the top level. Adds a number if the name is taken.
    ///
    /// The place of the rule must not be a smart folder.
    pub fn create_smart_folder(
        &mut self,
        catalog: &Catalog,
        name: &str,
        rule: &SmartRule,
    ) -> Result<FolderId, ServiceError> {
        self.check_rule(rule)?;
        let id = catalog.create_smart_folder(None, name, rule)?;
        self.folders = catalog.folders()?;
        Ok(id)
    }

    /// Create a top-level project. Adds a number if the name is taken.
    pub fn create_project(
        &mut self,
        catalog: &Catalog,
        name: &str,
    ) -> Result<FolderId, ServiceError> {
        let id = catalog.create_project(name)?;
        self.folders = catalog.folders()?;
        Ok(id)
    }

    /// All top-level projects, sorted by name.
    pub fn projects(&self) -> Vec<&Folder> {
        self.folders
            .iter()
            .filter(|folder| folder.is_project)
            .collect()
    }

    /// Read the settings of a project.
    pub fn project_settings(
        &self,
        catalog: &Catalog,
        id: FolderId,
    ) -> Result<Option<ProjectSettings>, ServiceError> {
        Ok(catalog.project_settings(id)?)
    }

    /// Write the settings of a project.
    pub fn set_project_settings(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        settings: &ProjectSettings,
    ) -> Result<(), ServiceError> {
        catalog.set_project_settings(id, settings)?;
        Ok(())
    }

    /// The top-level project that contains a place: the project itself, or the
    /// project above a folder (or smart folder) inside it. Places that are not
    /// folders, and folders outside any project, have no project.
    pub fn project_for_place(&self, place: &Place) -> Option<&Folder> {
        let Place::Folder(mut id) = *place else {
            return None;
        };
        loop {
            let folder = self.folders.iter().find(|f| f.id == id)?;
            if folder.is_project {
                return Some(folder);
            }
            id = folder.parent?;
        }
    }

    /// The settings of the project that contains a place, if any.
    pub fn project_settings_for_place(
        &self,
        catalog: &Catalog,
        place: &Place,
    ) -> Result<Option<ProjectSettings>, ServiceError> {
        let Some(project) = self.project_for_place(place) else {
            return Ok(None);
        };
        Ok(catalog.project_settings(project.id)?)
    }

    pub fn set_rule(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        rule: &SmartRule,
    ) -> Result<(), ServiceError> {
        self.check_rule(rule)?;
        catalog.set_rule(id, rule)?;
        self.folders = catalog.folders()?;
        Ok(())
    }

    fn check_rule(&self, rule: &SmartRule) -> Result<(), ServiceError> {
        match self.rule_of(rule.place) {
            Some(_) => Err(ServiceError::NestedRule),
            None => Ok(()),
        }
    }

    /// Put a virtual folder into another one, or at the top level. No file is moved.
    pub fn move_folder(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        parent: Option<FolderId>,
    ) -> Result<(), ServiceError> {
        catalog.move_folder(id, parent)?;
        self.folders = catalog.folders()?;
        Ok(())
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

    /// Add a keyword to photos. `path` can contain several names separated by `/`,
    /// starting at the top level. Keywords that do not exist are created.
    pub fn add_keyword_path(
        &mut self,
        catalog: &Catalog,
        path: &str,
        ids: &[ImageId],
    ) -> Result<KeywordId, ServiceError> {
        let id = self.create_keyword(catalog, None, path)?;
        self.add_keyword(catalog, id, ids)?;
        Ok(id)
    }

    /// Get or create a keyword inside of another one.
    pub fn create_keyword(
        &mut self,
        catalog: &Catalog,
        parent: Option<KeywordId>,
        path: &str,
    ) -> Result<KeywordId, ServiceError> {
        let id = catalog.create_keyword(parent, path)?;
        self.keywords = catalog.keywords()?;
        Ok(id)
    }

    pub fn add_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        catalog.add_keyword(id, ids)?;
        self.keyword_contents.entry(id).or_default().extend(ids);
        Ok(())
    }

    /// Remove a keyword and all keywords inside of it from photos.
    pub fn remove_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        let keywords = self.with_inner_keywords(&[id]);
        catalog.remove_keywords(&keywords, ids)?;
        remove(&mut self.keyword_contents, &keywords, ids);
        Ok(())
    }

    pub fn rename_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        name: &str,
    ) -> Result<(), ServiceError> {
        catalog.rename_keyword(id, name)?;
        self.reload_keywords(catalog)
    }

    pub fn move_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        parent: Option<KeywordId>,
    ) -> Result<(), ServiceError> {
        catalog.move_keyword(id, parent)?;
        self.reload_keywords(catalog)
    }

    /// Replace a keyword by another one on all photos.
    pub fn merge_keyword(
        &mut self,
        catalog: &Catalog,
        from: KeywordId,
        into: KeywordId,
    ) -> Result<(), ServiceError> {
        catalog.merge_keyword(from, into)?;
        self.reload_keywords(catalog)
    }

    /// Delete a keyword and all keywords inside of it. The photos stay.
    pub fn delete_keyword(&mut self, catalog: &Catalog, id: KeywordId) -> Result<(), ServiceError> {
        catalog.delete_keyword(id)?;
        self.reload_keywords(catalog)
    }

    fn reload_keywords(&mut self, catalog: &Catalog) -> Result<(), ServiceError> {
        self.keywords = catalog.keywords()?;
        self.keyword_contents = catalog.keyword_contents()?;
        Ok(())
    }
}

/// A filter that is prepared to check many photos.
struct Condition<'a> {
    /// Photos in the place. `None` if all are.
    members: Option<HashSet<ImageId>>,
    /// Whether to show only photos that are not in `members`.
    is_inverted: bool,
    filter: &'a PhotoFilter,
    /// Each word in lower case, and the photos with a keyword that contains it.
    words: Vec<(String, HashSet<ImageId>)>,
    first_day: Option<NaiveDate>,
}

impl<'a> Condition<'a> {
    fn new(library: &Library, today: NaiveDate, place: Place, filter: &'a PhotoFilter) -> Self {
        let words = filter.text.split_whitespace().map(|word| {
            let word = word.to_lowercase();
            let keywords = library.keywords.iter();
            let found: Vec<_> = keywords
                .filter(|keyword| keyword.name.to_lowercase().contains(&word))
                .map(|keyword| keyword.id)
                .collect();
            (word, library.with_keyword(&found))
        });
        let last_days = filter
            .last_days
            .and_then(|days| today.checked_sub_days(Days::new(days.into())));
        Self {
            members: match place {
                Place::AllPhotos => None,
                Place::Unsorted => Some(library.in_any_folder()),
                Place::Folder(id) => Some(library.in_folder(id)),
                Place::Keyword(id) => Some(library.with_keyword(&[id])),
            },
            is_inverted: place == Place::Unsorted,
            filter,
            words: words.collect(),
            first_day: filter.from.max(last_days),
        }
    }

    fn matches(&self, image: &ImageRef) -> bool {
        let filter = self.filter;
        let day = image.captured_at.map(|time| time.date());

        // The place/membership check is always ANDed with the filter result.
        let in_place = self
            .members
            .as_ref()
            .is_none_or(|members| members.contains(&image.id) != self.is_inverted);
        if !in_place {
            return false;
        }

        // Collect each filter condition as (active, met).
        // Inactive conditions (default values) don't constrain the result.
        let has_words = || {
            if self.words.is_empty() {
                return true;
            }
            let texts = DescriptionText::ALL.map(|text| image.description.text(text));
            let texts = [&[&*image.filename], &texts[..]].concat();
            // On its own line, so that no word is found in two of them.
            let texts = texts.join("\n").to_lowercase();
            self.words
                .iter()
                .all(|(word, photos)| texts.contains(word) || photos.contains(&image.id))
        };
        let conditions: &[bool] = &[
            // Text search: active when non-empty.
            !filter.text.trim().is_empty(),
            // Rating: active when above zero.
            filter.min_rating > 0,
            // Labels: active when any are chosen.
            !filter.labels.is_empty(),
            // Flag: active when set.
            filter.flag.is_some(),
            // Date range: active when from or to is set.
            self.first_day.is_some() || filter.to.is_some(),
        ];
        let met: &[bool] = &[
            has_words(),
            image.rating >= filter.min_rating,
            image.label.is_some_and(|l| filter.labels.contains(&l)),
            filter.flag.is_none_or(|flag| image.flag == flag),
            self.first_day
                .is_none_or(|first| day.is_some_and(|d| d >= first))
                && filter.to.is_none_or(|to| day.is_some_and(|d| d <= to)),
        ];

        if filter.match_any {
            // OR mode: any active condition that is met is enough.
            // If no conditions are active, match everything.
            let any_active = conditions.iter().any(|&active| active);
            !any_active
                || conditions
                    .iter()
                    .zip(met.iter())
                    .any(|(&active, &met)| active && met)
        } else {
            // AND mode: all active conditions must be met.
            conditions
                .iter()
                .zip(met.iter())
                .all(|(&active, &met)| !active || met)
        }
    }
}

/// The nodes and everything inside of them.
fn with_descendants<Id: Copy + Eq + Hash>(
    ids: &[Id],
    nodes: impl Iterator<Item = (Id, Option<Id>)>,
) -> Vec<Id> {
    let mut children: HashMap<Id, Vec<Id>> = HashMap::new();
    for (id, parent) in nodes {
        if let Some(parent) = parent {
            children.entry(parent).or_default().push(id);
        }
    }
    let mut found = ids.to_vec();
    let mut next = 0;
    while let Some(id) = found.get(next) {
        found.extend(children.remove(id).unwrap_or_default());
        next += 1;
    }
    found
}

/// Number of photos in each node and everything inside of it, each photo once.
fn tree_counts<Id: Copy + Eq + Hash>(
    nodes: impl Iterator<Item = (Id, Option<Id>)>,
    contents: &HashMap<Id, HashSet<ImageId>>,
) -> HashMap<Id, usize> {
    let parents: HashMap<Id, Option<Id>> = nodes.collect();
    let mut photos: HashMap<Id, HashSet<ImageId>> = HashMap::new();
    for (&id, images) in contents {
        let mut next = Some(id);
        while let Some(node) = next {
            photos.entry(node).or_default().extend(images);
            next = parents.get(&node).copied().flatten();
        }
    }
    let count = |id| photos.get(id).map_or(0, HashSet::len);
    parents.keys().map(|id| (*id, count(id))).collect()
}

fn union<Id: Eq + Hash>(contents: &HashMap<Id, HashSet<ImageId>>, ids: &[Id]) -> HashSet<ImageId> {
    let contents = ids.iter().filter_map(|id| contents.get(id));
    contents.flatten().copied().collect()
}

fn count_in(contents: Option<&HashSet<ImageId>>, ids: &[ImageId]) -> usize {
    contents.map_or(0, |contents| {
        ids.iter().filter(|id| contents.contains(id)).count()
    })
}

fn remove<Id: Eq + Hash>(
    contents: &mut HashMap<Id, HashSet<ImageId>>,
    from: &[Id],
    images: &[ImageId],
) {
    for id in from {
        if let Some(contents) = contents.get_mut(id) {
            for image in images {
                contents.remove(image);
            }
        }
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
        let counts = library.folder_counts();
        assert_eq!((counts[&trips], counts[&italy]), (2, 2));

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
    fn test_projects() {
        let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);

        // Create a project and a regular folder.
        let project = library.create_project(&catalog, "Wedding").unwrap();
        let folder = library.create_folder(&catalog, None, "Trips").unwrap();

        // The project is marked as a project, the folder is not.
        let folders = library.folders();
        let project_folder = folders.iter().find(|f| f.id == project).unwrap();
        let regular_folder = folders.iter().find(|f| f.id == folder).unwrap();
        assert!(project_folder.is_project);
        assert!(!regular_folder.is_project);
        assert_eq!(project_folder.parent, None);

        // projects() returns only projects.
        let projects = library.projects();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].id, project);

        // A project can contain subfolders.
        let subfolder = library
            .create_folder(&catalog, Some(project), "Ceremony")
            .unwrap();
        library.add_to_folder(&catalog, project, &ids[..1]).unwrap();
        library
            .add_to_folder(&catalog, subfolder, &ids[1..2])
            .unwrap();

        // The project view shows photos in the project and its subfolders.
        let shown = library.photos(Place::Folder(project), &PhotoFilter::default());
        assert_eq!(shown, [ids[1], ids[0]]);

        // A regular folder can also contain subfolders (unchanged behavior).
        let trips_italy = library
            .create_folder(&catalog, Some(folder), "Italy")
            .unwrap();
        library
            .add_to_folder(&catalog, trips_italy, &ids[2..])
            .unwrap();
        let shown = library.photos(Place::Folder(folder), &PhotoFilter::default());
        assert_eq!(shown, [ids[2]]);

        // Projects persist across reloads.
        let reloaded = Library::load(&catalog).unwrap();
        let projects = reloaded.projects();
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].name, "Wedding");
        assert!(projects[0].is_project);

        // Creating a project with a duplicate name adds a number.
        let project2 = library.create_project(&catalog, "Wedding").unwrap();
        assert_ne!(project, project2);
        let folders = library.folders();
        let names: Vec<_> = folders
            .iter()
            .filter(|f| f.is_project)
            .map(|f| f.name.as_str())
            .collect();
        assert_eq!(names, ["Wedding", "Wedding 2"]);
    }

    #[test]
    fn test_project_for_place() {
        let (catalog, mut library, _ids) = library(&["a.jpg"]);
        let project = library.create_project(&catalog, "Wedding").unwrap();
        let subfolder = library
            .create_folder(&catalog, Some(project), "Ceremony")
            .unwrap();
        let nested = library
            .create_folder(&catalog, Some(subfolder), "Details")
            .unwrap();
        let folder = library.create_folder(&catalog, None, "Trips").unwrap();

        // The project itself, and folders at any depth inside it.
        for place in [project, subfolder, nested] {
            let found = library.project_for_place(&Place::Folder(place));
            assert_eq!(found.map(|f| f.id), Some(project), "place {place:?}");
        }
        // Folders outside a project, and non-folder places, have no project.
        assert!(library.project_for_place(&Place::Folder(folder)).is_none());
        assert!(library.project_for_place(&Place::AllPhotos).is_none());
        assert!(library.project_for_place(&Place::Unsorted).is_none());
        assert!(
            library
                .project_for_place(&Place::Keyword(KeywordId(1)))
                .is_none()
        );

        // Settings follow the same resolution.
        assert!(
            library
                .project_settings_for_place(&catalog, &Place::Folder(nested))
                .unwrap()
                .is_none(),
            "no settings row yet"
        );
        let settings = ProjectSettings {
            default_develop_preset: Some("Portrait".into()),
            ..ProjectSettings::default()
        };
        library
            .set_project_settings(&catalog, project, &settings)
            .unwrap();
        let found = library
            .project_settings_for_place(&catalog, &Place::Folder(nested))
            .unwrap();
        assert_eq!(found, Some(settings));
        assert!(
            library
                .project_settings_for_place(&catalog, &Place::AllPhotos)
                .unwrap()
                .is_none()
        );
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

    #[test]
    fn test_filter_match_any() {
        let (catalog, mut library, ids) = library(&["IMG_1.jpg", "IMG_2.jpg", "DSC_3.jpg"]);
        // ids[0]: rating 0, no label, flag Pick
        // ids[1]: rating 4, label Red, no flag
        // ids[2]: rating 4, label Red, no flag
        library.set_rating(&catalog, &ids[1..], 4).unwrap();
        library
            .set_label(&catalog, &ids[..2], Some(ColorLabel::Red))
            .unwrap();
        library.set_flag(&catalog, &ids[..1], Flag::Pick).unwrap();

        let default = PhotoFilter::default;

        // OR mode: rating 4 OR flag Pick.
        // ids[0] has Pick, ids[1] and ids[2] have rating 4. All three match.
        let rating_or_pick = PhotoFilter {
            min_rating: 4,
            flag: Some(Flag::Pick),
            match_any: true,
            ..default()
        };
        assert_eq!(
            library.photos(Place::AllPhotos, &rating_or_pick),
            [ids[2], ids[1], ids[0]]
        );

        // AND mode (default): rating 4 AND flag Pick. No photo has both.
        let rating_and_pick = PhotoFilter {
            min_rating: 4,
            flag: Some(Flag::Pick),
            ..default()
        };
        assert_eq!(library.photos(Place::AllPhotos, &rating_and_pick), []);

        // OR mode: label Red OR rating 4.
        // ids[0] has Red, ids[1] and ids[2] have both. All three match.
        let red_or_rated = PhotoFilter {
            labels: vec![ColorLabel::Red],
            min_rating: 4,
            match_any: true,
            ..default()
        };
        assert_eq!(
            library.photos(Place::AllPhotos, &red_or_rated),
            [ids[2], ids[1], ids[0]]
        );

        // OR mode with only one active condition behaves like AND mode.
        let only_rated = PhotoFilter {
            min_rating: 4,
            match_any: true,
            ..default()
        };
        assert_eq!(
            library.photos(Place::AllPhotos, &only_rated),
            [ids[2], ids[1]]
        );

        // OR mode with no active conditions matches everything.
        let empty_or = PhotoFilter {
            match_any: true,
            ..default()
        };
        assert!(!empty_or.is_active());
        assert_eq!(
            library.photos(Place::AllPhotos, &empty_or),
            [ids[2], ids[1], ids[0]]
        );

        // OR mode: text "img" OR flag Pick.
        // ids[0] and ids[1] have "img" in filename, ids[0] has Pick.
        // ids[2] has neither "img" nor Pick.
        let text_or_pick = PhotoFilter {
            text: "img".to_string(),
            flag: Some(Flag::Pick),
            match_any: true,
            ..default()
        };
        assert_eq!(
            library.photos(Place::AllPhotos, &text_or_pick),
            [ids[1], ids[0]]
        );

        // match_any alone doesn't make a filter active.
        let only_match_any = PhotoFilter {
            match_any: true,
            ..default()
        };
        assert!(!only_match_any.is_active());

        // AND mode is still the default.
        assert!(!default().match_any);
    }

    #[test]
    fn test_keywords_are_found_by_every_level() {
        let (catalog, mut library, ids) = library(&["paris.jpg", "b.jpg", "c.jpg"]);
        library
            .add_keyword_path(&catalog, "Places/France/Paris", &ids[1..2])
            .unwrap();
        let sunset = library
            .add_keyword_path(&catalog, "Sunset", &ids[1..])
            .unwrap();
        let shown = |library: &Library, text: &str| {
            let text = text.to_string();
            let filter = PhotoFilter {
                text,
                ..Default::default()
            };
            library.photos(Place::AllPhotos, &filter)
        };
        assert_eq!(shown(&library, "PARIS"), [ids[1], ids[0]]);
        assert_eq!(shown(&library, "fran"), [ids[1]]);
        assert_eq!(shown(&library, "sunset france"), [ids[1]]);
        assert_eq!(shown(&library, "sunset spain"), []);

        let places = library.keywords().iter().find(|k| k.name == "Places");
        let places = places.unwrap().id;
        assert_eq!(library.count(Place::Keyword(places)), 1);
        assert_eq!(library.count(Place::Keyword(sunset)), 2);
        library
            .remove_keyword(&catalog, places, &ids[1..2])
            .unwrap();
        assert_eq!(library.count(Place::Keyword(places)), 0);
        library.delete_keyword(&catalog, sunset).unwrap();
        assert!(!library.has_place(Place::Keyword(sunset)));
        assert_eq!(shown(&library, "sunset"), []);
    }

    #[test]
    fn test_smart_folder() {
        let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
        let keyword = library
            .add_keyword_path(&catalog, "Landscape", &ids[..2])
            .unwrap();
        let rule = SmartRule {
            place: Place::Keyword(keyword),
            filter: PhotoFilter {
                min_rating: 4,
                last_days: Some(30),
                ..Default::default()
            },
        };
        let smart = library
            .create_smart_folder(&catalog, "Good", &rule)
            .unwrap();
        let smart = Place::Folder(smart);
        // The photos were taken on 1, 2, and 3 March.
        let day = |month, day| NaiveDate::from_ymd_opt(2025, month, day).unwrap();
        let all = PhotoFilter::default();
        assert_eq!(library.photos_on(day(3, 31), smart, &all), []);
        library.set_rating(&catalog, &ids, 5).unwrap();
        assert_eq!(library.photos_on(day(3, 31), smart, &all), [ids[1], ids[0]]);
        assert_eq!(library.photos_on(day(4, 1), smart, &all), [ids[1]]);
        assert_eq!(library.count(smart), 0); // much later

        // The filter applies in addition to the rule.
        let text = "a.jpg".to_string();
        let only_a = PhotoFilter { text, ..all };
        assert_eq!(library.photos_on(day(3, 5), smart, &only_a), [ids[0]]);

        let nested = SmartRule {
            place: smart,
            ..Default::default()
        };
        let result = library.create_smart_folder(&catalog, "Nested", &nested);
        assert!(matches!(result, Err(ServiceError::NestedRule)));
    }

    #[test]
    fn test_removing_photos() {
        let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg"]);
        library.add_keyword_path(&catalog, "X", &ids).unwrap();
        library.remove_photos(&catalog, &ids[..1]).unwrap();
        assert!(library.image(ids[0]).is_none());
        assert_eq!(library.image(ids[1]).unwrap().filename, "b.jpg");
        assert_eq!(library.count(Place::Keyword(library.keywords()[0].id)), 1);
    }

    #[test]
    fn test_descriptions_are_changed_and_found() {
        let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg"]);
        let shown = |library: &Library, text: &str| {
            let filter = PhotoFilter {
                text: text.into(),
                ..PhotoFilter::default()
            };
            library.photos(Place::AllPhotos, &filter).len()
        };
        library
            .set_text(&catalog, &ids, DescriptionText::Creator, " Ana Silva ")
            .unwrap();
        library
            .set_text(&catalog, &ids[..1], DescriptionText::Title, "Évora")
            .unwrap();
        library
            .set_location(&catalog, &ids[..1], Some([38.57, -7.91]))
            .unwrap();
        assert_eq!(shown(&library, "SILVA"), 2);
        assert_eq!(shown(&library, "silva évora a.jpg"), 1);
        assert_eq!(shown(&library, "jpgévora"), 0);

        // Texts that were removed are not filled in again.
        library
            .set_text(&catalog, &ids[..1], DescriptionText::Creator, "")
            .unwrap();
        let template = DescriptionTemplate {
            creator: "Me".into(),
            copyright: "© Me".into(),
        };
        let count = library.apply_template(&catalog, &ids, &template).unwrap();
        assert_eq!(count, 2);
        assert_eq!(
            library.apply_template(&catalog, &ids, &template).unwrap(),
            0
        );
        assert_eq!(shown(&library, "ana"), 1);
        let again = Library::load(&catalog).unwrap();
        for id in ids {
            let description = |library: &Library| library.image(id).unwrap().description.clone();
            assert_eq!(description(&again), description(&library));
            assert_eq!(description(&library).copyright.as_deref(), Some("© Me"));
        }
    }
}
