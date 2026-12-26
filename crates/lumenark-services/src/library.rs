//! The photo library: which photos are shown, and how they are organized.
//!
//! [`Library`] is here. The modules below work with many photos at once, such as [`pairs`] of RAW
//! and JPEG files, [`similar_photos`], and [`missing_files`]. Ratings and other metadata in files
//! are in [`crate::metadata`], and adding photos in [`crate::import`].

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use chrono::{Datelike, Days, Local, NaiveDate};
use lumenark_catalog::{
    Catalog, CatalogError, KeptGroup, LibraryChange, NodesChange, PhotoValue, TreeKind, TreeNode,
};
use lumenark_core::{
    ColorLabel, Description, DescriptionTemplate, DescriptionText, Flag, Folder, FolderId, ImageId,
    ImageRef, Keyword, KeywordId, MAX_RATING, PhotoFilter, Place, ProjectSettings, SmartRule,
};

use crate::error::ServiceError;
use crate::library::steps::{Steps, description_changes};

mod capture_time;
mod missing_files;
pub(crate) mod pairs;
mod perceptual_hashes;
mod query;
pub(crate) mod similar_photos;
mod steps;
mod trash;

pub use capture_time::{NewTime, TimeChange};
pub use missing_files::{FileSearch, FileSearchReport, find_missing_files, missing_photos};
pub use pairs::{
    Pair, PairChoice, Pairs, SeparateReport, combine_pairs, find_pairs, separate_pairs,
};
pub use perceptual_hashes::{PerceptualHashReport, calculate_perceptual_hashes};
pub use query::parse_library_query;
pub use similar_photos::{
    FoundSimilar, SimilarGroup, SimilarNewPhoto, SimilarPhoto, find_similar_photos,
};
pub use steps::UndoneStep;
pub use trash::{SystemTrash, TrashFailure, TrashMover, TrashReport};

/// Everything in the catalog except for edits, kept in memory to show it quickly.
///
/// Changes are written to the catalog first. If that fails, nothing changes.
/// The final keyword and any hierarchy levels created by one path operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeywordPathOutcome {
    pub id: KeywordId,
    pub created_ids: Vec<KeywordId>,
    pub catalog_changed: bool,
}

#[derive(Default)]
pub struct Library {
    /// The latest photos first.
    images: Vec<ImageRef>,
    positions: HashMap<ImageId, usize>,
    folders: Vec<Folder>,
    contents: HashMap<FolderId, HashSet<ImageId>>,
    keywords: Vec<Keyword>,
    keyword_contents: HashMap<KeywordId, HashSet<ImageId>>,
    steps: Steps,
}

impl Library {
    pub fn load(catalog: &Catalog) -> Result<Self, ServiceError> {
        // An import may add photos at the same time.
        catalog.read_consistently(Self::read)
    }

    fn read(catalog: &Catalog) -> Result<Self, ServiceError> {
        let mut library = Self {
            images: catalog.list_images()?,
            positions: HashMap::new(),
            folders: catalog.folders()?,
            contents: catalog.folder_contents()?,
            keywords: catalog.keywords()?,
            keyword_contents: catalog.keyword_contents()?,
            steps: Steps::default(),
        };
        library.sort();
        Ok(library)
    }

    /// Put the latest photos first.
    pub(crate) fn sort(&mut self) {
        self.images.sort_by(|a, b| {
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
        let positions = self.images.iter().enumerate();
        self.positions = positions.map(|(i, image)| (image.id, i)).collect();
    }

    /// All photos, the latest first.
    pub(crate) fn images(&self) -> &[ImageRef] {
        &self.images
    }

    /// Add a step that can be undone.
    pub(crate) fn record(
        &mut self,
        catalog: &Catalog,
        name: &'static str,
        changes: Vec<LibraryChange>,
    ) {
        self.steps.record(catalog, name, changes, false);
    }

    /// Read everything again. What can be undone stays, so this must be the same catalog.
    pub fn reload(&mut self, catalog: &Catalog) -> Result<(), ServiceError> {
        let library = Self::load(catalog)?;
        let steps = std::mem::take(&mut self.steps);
        *self = Self { steps, ..library };
        Ok(())
    }

    /// What [`Self::undo`] would undo, for example "Rating".
    pub fn name_of_undo(&self) -> Option<&'static str> {
        self.steps.name_of_undo()
    }

    /// What [`Self::redo`] would redo.
    pub fn name_of_redo(&self) -> Option<&'static str> {
        self.steps.name_of_redo()
    }

    /// Clear undo and redo after a filesystem operation that bypasses the catalog's
    /// removal journal.
    pub(crate) fn clear_undo(&mut self, catalog: &Catalog) {
        self.steps.clear(catalog);
    }

    /// Undo the last change of photos. Returns `None` if there is none.
    pub fn undo(&mut self, catalog: &Catalog) -> Result<Option<UndoneStep>, ServiceError> {
        let step = self.steps.undo(catalog)?;
        self.read_changes(catalog, step)
    }

    /// Redo the change that was undone last. Returns `None` if there is none.
    pub fn redo(&mut self, catalog: &Catalog) -> Result<Option<UndoneStep>, ServiceError> {
        let step = self.steps.redo(catalog)?;
        self.read_changes(catalog, step)
    }

    /// Read what a step changed. Reading everything takes long if the library is large.
    fn read_changes(
        &mut self,
        catalog: &Catalog,
        step: Option<UndoneStep>,
    ) -> Result<Option<UndoneStep>, ServiceError> {
        let Some(step) = step else { return Ok(None) };
        if step.restored.is_empty() && step.removed.is_empty() {
            let mut is_sorted = true;
            for id in &step.changed {
                let image = catalog.image(*id)?;
                let known = self.image(*id);
                is_sorted &= known.is_none_or(|known| known.captured_at == image.captured_at);
                self.update(&[*id], |known| known.clone_from(&image));
            }
            if !is_sorted {
                self.sort();
            }
            if step.changes_nodes {
                self.folders = catalog.folders()?;
                self.keywords = catalog.keywords()?;
            }
            self.contents = catalog.folder_contents()?;
            self.keyword_contents = catalog.keyword_contents()?;
        } else {
            self.reload(catalog)?;
        }
        Ok(Some(step))
    }

    /// Change folders themselves, which is a step.
    fn change_folders<T>(
        &mut self,
        catalog: &Catalog,
        name: &'static str,
        change: impl FnOnce() -> Result<T, CatalogError>,
    ) -> Result<T, ServiceError> {
        let before = catalog.tree_nodes(TreeKind::Folders)?;
        let result = change()?;
        self.folders = catalog.folders()?;
        let changes = node_changes(catalog, TreeKind::Folders, before)?;
        self.steps.record(catalog, name, changes, false);
        Ok(result)
    }

    /// Change keywords themselves and which photos have them, which is a step.
    fn change_keywords(
        &mut self,
        catalog: &Catalog,
        name: &'static str,
        change: impl FnOnce() -> Result<(), CatalogError>,
    ) -> Result<(), ServiceError> {
        let before = catalog.tree_nodes(TreeKind::Keywords)?;
        let contents = catalog.keyword_contents()?;
        change()?;
        self.keywords = catalog.keywords()?;
        self.keyword_contents = catalog.keyword_contents()?;
        let (removed, added) = differences(&contents, &self.keyword_contents);
        // Undone from the last to the first: photos need their keywords.
        let mut changes = keyword_changes(removed, false);
        changes.extend(keyword_changes(added, true));
        changes.extend(node_changes(catalog, TreeKind::Keywords, before)?);
        self.steps.record(catalog, name, changes, false);
        Ok(())
    }

    /// The change of one value of each photo that has another one.
    fn value_changes(
        &self,
        ids: &[ImageId],
        value: impl Fn(&ImageRef) -> PhotoValue,
        after: &PhotoValue,
    ) -> Vec<LibraryChange> {
        let images = ids.iter().filter_map(|id| self.image(*id));
        images
            .map(|image| (image.id, value(image)))
            .filter(|(_, before)| before != after)
            .map(|(image, before)| LibraryChange::Value {
                image,
                before,
                after: after.clone(),
            })
            .collect()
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
    /// files stay on disk. This can be undone.
    pub fn remove_photos(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        catalog.remove_images(ids)?;
        let changes = vec![LibraryChange::Removed(ids.to_vec())];
        self.steps
            .record(catalog, "Removing from the library", changes, false);
        self.reload(catalog)
    }

    /// Do what the user decided about similar photos, as one step that can be undone. The files stay
    /// on disk.
    ///
    /// Each of `replaced` has the photo that stays, and the one whose file it uses from now on. That
    /// one is removed. `removed` are photos that are removed without replacing another one. Virtual
    /// copies share the file, so they are included. Photos in `kept` all stay, and are not found
    /// together again. Returns all removed entries.
    pub fn resolve_similar(
        &mut self,
        catalog: &Catalog,
        replaced: &[(ImageId, ImageId)],
        removed: &[ImageId],
        kept: &[KeptGroup],
    ) -> Result<Vec<ImageId>, ServiceError> {
        let mut files = Vec::new();
        for (photo, other) in replaced {
            let [photo, other] = [catalog.image(*photo)?, catalog.image(*other)?];
            if !can_use_file_of(&photo, &other) {
                return Err(ServiceError::DifferentKind(photo.path));
            }
            files.push((photo.path, other.path));
        }
        let removed = self.with_copies(removed);
        let changes = catalog.resolve_similar(&files, &removed, kept)?;
        let gone = changes.iter().filter_map(|change| match change {
            LibraryChange::Removed(ids) => Some(ids),
            _ => None,
        });
        let gone = gone.flatten().copied().collect();
        self.steps
            .record(catalog, "Deciding about similar photos", changes, false);
        self.reload(catalog)?;
        Ok(gone)
    }

    /// These photos and all others with the same files.
    pub fn with_copies(&self, ids: &[ImageId]) -> Vec<ImageId> {
        let images = ids.iter().filter_map(|id| self.image(*id));
        let paths: HashSet<_> = images.map(|image| &image.path).collect();
        let images = self.images.iter();
        let copies = images.filter(|image| paths.contains(&image.path));
        copies.map(|image| image.id).collect()
    }

    pub fn set_rating(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        rating: u8,
    ) -> Result<(), ServiceError> {
        self.set_rating_detailed(catalog, ids, rating).map(|_| ())
    }

    /// Set ratings and return whether the catalog actually changed.
    pub fn set_rating_detailed(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        rating: u8,
    ) -> Result<bool, ServiceError> {
        let rating = rating.min(MAX_RATING);
        let value = |image: &ImageRef| PhotoValue::Rating(image.rating);
        let changes = self.value_changes(ids, value, &PhotoValue::Rating(rating));
        if changes.is_empty() {
            return Ok(false);
        }
        catalog.set_rating(ids, rating)?;
        self.update(ids, |image| image.rating = rating);
        self.steps.record(catalog, "Rating", changes, false);
        Ok(true)
    }

    pub fn set_label(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        label: Option<ColorLabel>,
    ) -> Result<(), ServiceError> {
        self.set_label_detailed(catalog, ids, label).map(|_| ())
    }

    /// Set labels and return whether the catalog actually changed.
    pub fn set_label_detailed(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        label: Option<ColorLabel>,
    ) -> Result<bool, ServiceError> {
        let value = |image: &ImageRef| PhotoValue::Label(image.label);
        let changes = self.value_changes(ids, value, &PhotoValue::Label(label));
        if changes.is_empty() {
            return Ok(false);
        }
        catalog.set_label(ids, label)?;
        self.update(ids, |image| image.label = label);
        self.steps.record(catalog, "Label", changes, false);
        Ok(true)
    }

    pub fn set_flag(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        flag: Flag,
    ) -> Result<(), ServiceError> {
        self.set_flag_detailed(catalog, ids, flag).map(|_| ())
    }

    /// Set flags and return whether the catalog actually changed.
    pub fn set_flag_detailed(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        flag: Flag,
    ) -> Result<bool, ServiceError> {
        let value = |image: &ImageRef| PhotoValue::Flag(image.flag);
        let changes = self.value_changes(ids, value, &PhotoValue::Flag(flag));
        if changes.is_empty() {
            return Ok(false);
        }
        catalog.set_flag(ids, flag)?;
        self.update(ids, |image| image.flag = flag);
        self.steps.record(catalog, "Flag", changes, false);
        Ok(true)
    }

    /// Change a text of photos, or remove it if `value` is empty.
    pub fn set_text(
        &mut self,
        catalog: &Catalog,
        ids: &[ImageId],
        text: DescriptionText,
        value: &str,
    ) -> Result<(), ServiceError> {
        self.change_descriptions(catalog, text.name(), ids, |_, description| {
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
        self.change_descriptions(catalog, "Location", ids, |_, description| {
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
        let name = "Creator and copyright";
        self.change_descriptions(catalog, name, ids, |image, description| {
            let year = image.captured_at.map(|time| time.year());
            template.apply(description, year);
        })
    }

    fn change_descriptions(
        &mut self,
        catalog: &Catalog,
        name: &'static str,
        ids: &[ImageId],
        change: impl Fn(&ImageRef, &mut Description),
    ) -> Result<usize, ServiceError> {
        let changed = catalog.change_descriptions(ids, change)?;
        let count = changed.len();
        let mut changes = Vec::new();
        for (id, description) in changed {
            if let Some(image) = self.image(id) {
                changes.extend(description_changes(id, &image.description, &description));
            }
            self.update(&[id], |image| image.description = description.clone());
        }
        self.steps.record(catalog, name, changes, false);
        Ok(count)
    }

    pub(crate) fn update(&mut self, ids: &[ImageId], change: impl Fn(&mut ImageRef)) {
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
        self.link_folder(catalog, folder, ids, false)
    }

    fn link_folder(
        &mut self,
        catalog: &Catalog,
        folder: FolderId,
        ids: &[ImageId],
        joins_last: bool,
    ) -> Result<(), ServiceError> {
        let images = photos_without(self.contents.get(&folder), ids);
        catalog.add_to_folder(folder, ids)?;
        self.contents.entry(folder).or_default().extend(ids);
        let changes = folder_changes([(folder, images)], true);
        self.steps
            .record(catalog, "Adding to a folder", changes, joins_last);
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
        let images = photos_in(&self.contents, &folders, ids);
        catalog.remove_from_folders(&folders, ids)?;
        remove(&mut self.contents, &folders, ids);
        let changes = folder_changes(images, false);
        self.steps
            .record(catalog, "Removing from a folder", changes, false);
        Ok(())
    }

    /// Create a virtual folder. Adds a number if the name is taken.
    pub fn create_folder(
        &mut self,
        catalog: &Catalog,
        parent: Option<FolderId>,
        name: &str,
    ) -> Result<FolderId, ServiceError> {
        self.change_folders(catalog, "Creating a folder", || {
            catalog.create_folder(parent, name)
        })
    }

    /// Show photos in a new folder at the top level, which is undone together.
    pub fn add_to_new_folder(
        &mut self,
        catalog: &Catalog,
        name: &str,
        ids: &[ImageId],
    ) -> Result<FolderId, ServiceError> {
        let id = self.create_folder(catalog, None, name)?;
        self.link_folder(catalog, id, ids, true)?;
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
        self.change_folders(catalog, "Creating a smart folder", || {
            catalog.create_smart_folder(None, name, rule)
        })
    }

    /// Create a top-level project. Adds a number if the name is taken.
    pub fn create_project(
        &mut self,
        catalog: &Catalog,
        name: &str,
    ) -> Result<FolderId, ServiceError> {
        self.change_folders(catalog, "Creating a project", || {
            catalog.create_project(name)
        })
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
        self.change_folders(catalog, "Project settings", || {
            catalog.set_project_settings(id, settings)
        })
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
        self.change_folders(catalog, "Changing a smart folder", || {
            catalog.set_rule(id, rule)
        })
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
        self.change_folders(catalog, "Moving a folder", || {
            catalog.move_folder(id, parent)
        })
    }

    pub fn rename_folder(
        &mut self,
        catalog: &Catalog,
        id: FolderId,
        name: &str,
    ) -> Result<(), ServiceError> {
        self.change_folders(catalog, "Renaming a folder", || {
            catalog.rename_folder(id, name)
        })
    }

    /// Delete a virtual folder and its subfolders. The photos stay in the library.
    pub fn delete_folder(&mut self, catalog: &Catalog, id: FolderId) -> Result<(), ServiceError> {
        let before = catalog.tree_nodes(TreeKind::Folders)?;
        let contents = catalog.folder_contents()?;
        catalog.delete_folder(id)?;
        self.folders = catalog.folders()?;
        self.contents = catalog.folder_contents()?;
        let (removed, _) = differences(&contents, &self.contents);
        // Undone from the last to the first: photos need their folders.
        let mut changes = folder_changes(removed, false);
        changes.extend(node_changes(catalog, TreeKind::Folders, before)?);
        self.steps
            .record(catalog, "Deleting a folder", changes, false);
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
        self.link_keyword_path(catalog, path, ids, &mut false)
    }

    /// Add a keyword path and report any hierarchy levels created by it.
    /// The existing [`Self::add_keyword_path`] API keeps its original signature.
    pub fn add_keyword_path_detailed(
        &mut self,
        catalog: &Catalog,
        path: &str,
        ids: &[ImageId],
    ) -> Result<KeywordPathOutcome, ServiceError> {
        let before = self
            .keywords
            .iter()
            .map(|keyword| keyword.id)
            .collect::<HashSet<_>>();
        let before_links = self.keyword_link_counts(ids);
        let id = self.add_keyword_path(catalog, path, ids)?;
        let created_ids = self
            .keywords
            .iter()
            .filter(|keyword| !before.contains(&keyword.id))
            .map(|keyword| keyword.id)
            .collect::<Vec<_>>();
        let catalog_changed =
            !created_ids.is_empty() || before_links != self.keyword_link_counts(ids);
        Ok(KeywordPathOutcome {
            id,
            created_ids,
            catalog_changed,
        })
    }

    fn keyword_link_counts(&self, ids: &[ImageId]) -> Vec<usize> {
        ids.iter()
            .map(|id| {
                self.keyword_contents
                    .values()
                    .filter(|images| images.contains(id))
                    .count()
            })
            .collect()
    }

    /// Add several keywords to photos, which are undone together. See
    /// [`Self::add_keyword_path`]. Returns how many were added, without those that failed.
    pub fn add_keyword_paths(
        &mut self,
        catalog: &Catalog,
        paths: &[&str],
        ids: &[ImageId],
    ) -> usize {
        let mut count = 0;
        let mut has_step = false;
        for path in paths {
            match self.link_keyword_path(catalog, path, ids, &mut has_step) {
                Ok(_) => count += 1,
                Err(e) => tracing::warn!(error = %e, path, "Failed to add a keyword"),
            }
        }
        count
    }

    /// `has_step` is whether this joins the last step, and `true` once there is one to join.
    fn link_keyword_path(
        &mut self,
        catalog: &Catalog,
        path: &str,
        ids: &[ImageId],
        has_step: &mut bool,
    ) -> Result<KeywordId, ServiceError> {
        let name = "Adding a keyword";
        let (id, is_new) = self.find_or_create_keyword(catalog, (None, path), name, *has_step)?;
        *has_step |= is_new;
        *has_step |= self.link_keyword(catalog, id, ids, *has_step)?;
        Ok(id)
    }

    /// Get or create a keyword inside of another one.
    pub fn create_keyword(
        &mut self,
        catalog: &Catalog,
        parent: Option<KeywordId>,
        path: &str,
    ) -> Result<KeywordId, ServiceError> {
        let name = "Creating a keyword";
        let (id, _) = self.find_or_create_keyword(catalog, (parent, path), name, false)?;
        Ok(id)
    }

    /// Returns whether any keyword is new, too.
    fn find_or_create_keyword(
        &mut self,
        catalog: &Catalog,
        (parent, path): (Option<KeywordId>, &str),
        name: &'static str,
        joins_last: bool,
    ) -> Result<(KeywordId, bool), ServiceError> {
        let before = catalog.tree_nodes(TreeKind::Keywords)?;
        let id = catalog.create_keyword(parent, path)?;
        self.keywords = catalog.keywords()?;
        let changes = node_changes(catalog, TreeKind::Keywords, before)?;
        let is_new = self.steps.record(catalog, name, changes, joins_last);
        Ok((id, is_new))
    }

    pub fn add_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        self.link_keyword(catalog, id, ids, false)?;
        Ok(())
    }

    /// Returns whether any photo did not have the keyword.
    fn link_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        ids: &[ImageId],
        joins_last: bool,
    ) -> Result<bool, ServiceError> {
        let images = photos_without(self.keyword_contents.get(&id), ids);
        catalog.add_keyword(id, ids)?;
        self.keyword_contents.entry(id).or_default().extend(ids);
        let changes = keyword_changes([(id, images)], true);
        let is_step = self
            .steps
            .record(catalog, "Adding a keyword", changes, joins_last);
        Ok(is_step)
    }

    /// Remove a keyword and all keywords inside of it from photos.
    pub fn remove_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        ids: &[ImageId],
    ) -> Result<(), ServiceError> {
        let keywords = self.with_inner_keywords(&[id]);
        let images = photos_in(&self.keyword_contents, &keywords, ids);
        catalog.remove_keywords(&keywords, ids)?;
        remove(&mut self.keyword_contents, &keywords, ids);
        let changes = keyword_changes(images, false);
        self.steps
            .record(catalog, "Removing a keyword", changes, false);
        Ok(())
    }

    pub fn rename_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        name: &str,
    ) -> Result<(), ServiceError> {
        self.change_keywords(catalog, "Renaming a keyword", || {
            catalog.rename_keyword(id, name)
        })
    }

    pub fn move_keyword(
        &mut self,
        catalog: &Catalog,
        id: KeywordId,
        parent: Option<KeywordId>,
    ) -> Result<(), ServiceError> {
        self.change_keywords(catalog, "Moving a keyword", || {
            catalog.move_keyword(id, parent)
        })
    }

    /// Replace a keyword by another one on all photos.
    pub fn merge_keyword(
        &mut self,
        catalog: &Catalog,
        from: KeywordId,
        into: KeywordId,
    ) -> Result<(), ServiceError> {
        self.change_keywords(catalog, "Merging keywords", || {
            catalog.merge_keyword(from, into)
        })
    }

    /// Delete a keyword and all keywords inside of it. The photos stay.
    pub fn delete_keyword(&mut self, catalog: &Catalog, id: KeywordId) -> Result<(), ServiceError> {
        self.change_keywords(catalog, "Deleting a keyword", || catalog.delete_keyword(id))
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
    camera: String,
    lens: String,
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
            camera: filter.camera.trim().to_lowercase(),
            lens: filter.lens.trim().to_lowercase(),
            first_day: filter.from.max(last_days),
        }
    }

    fn matches(&self, image: &ImageRef) -> bool {
        let filter = self.filter;
        let day = image.captured_at.map(|time| time.date());
        let contains = |value: &Option<String>, needle: &str| {
            value
                .as_ref()
                .is_some_and(|value| value.to_lowercase().contains(needle))
        };
        let camera_met = self.camera.is_empty()
            || image.camera.as_ref().is_some_and(|camera| {
                contains(&camera.maker, &self.camera) || contains(&camera.model, &self.camera)
            });
        let lens_met = self.lens.is_empty()
            || image
                .camera
                .as_ref()
                .is_some_and(|camera| contains(&camera.lens, &self.lens));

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
            // Camera and lens: active when their trimmed values are nonempty.
            !self.camera.is_empty(),
            !self.lens.is_empty(),
            // Date range: active when from or to is set.
            self.first_day.is_some() || filter.to.is_some(),
        ];
        let met: &[bool] = &[
            has_words(),
            image.rating >= filter.min_rating,
            image.label.is_some_and(|l| filter.labels.contains(&l)),
            filter.flag.is_none_or(|flag| image.flag == flag),
            camera_met,
            lens_met,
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

/// What is different since `before`, if anything.
fn node_changes(
    catalog: &Catalog,
    kind: TreeKind,
    before: Vec<TreeNode>,
) -> Result<Vec<LibraryChange>, ServiceError> {
    let change = NodesChange::between(kind, before, catalog.tree_nodes(kind)?);
    Ok(change.map(LibraryChange::Nodes).into_iter().collect())
}

type Contents<Id> = HashMap<Id, HashSet<ImageId>>;
type PhotosByNode<Id> = Vec<(Id, Vec<ImageId>)>;

/// The photos that each node lost, and those it got.
fn differences<Id: Copy + Eq + Hash>(
    before: &Contents<Id>,
    after: &Contents<Id>,
) -> (PhotosByNode<Id>, PhotosByNode<Id>) {
    let missing = |from: &Contents<Id>, other: &Contents<Id>| {
        let nodes = from.iter().map(|(id, images)| {
            let images: Vec<_> = images.iter().copied().collect();
            (*id, photos_without(other.get(id), &images))
        });
        nodes.collect()
    };
    (missing(before, after), missing(after, before))
}

/// Those of the photos that a node does not contain.
fn photos_without(contents: Option<&HashSet<ImageId>>, ids: &[ImageId]) -> Vec<ImageId> {
    let is_new = |id: &&ImageId| contents.is_none_or(|contents| !contents.contains(id));
    ids.iter().filter(is_new).copied().collect()
}

/// Which of the photos each node contains.
fn photos_in<Id: Copy + Eq + Hash>(
    contents: &HashMap<Id, HashSet<ImageId>>,
    nodes: &[Id],
    ids: &[ImageId],
) -> Vec<(Id, Vec<ImageId>)> {
    let nodes = nodes.iter().filter_map(|id| Some((*id, contents.get(id)?)));
    nodes
        .map(|(id, contents)| {
            let images = ids.iter().filter(|image| contents.contains(image));
            (id, images.copied().collect())
        })
        .collect()
}

fn folder_changes(
    images: impl IntoIterator<Item = (FolderId, Vec<ImageId>)>,
    is_added: bool,
) -> Vec<LibraryChange> {
    let images = images.into_iter().filter(|(_, images)| !images.is_empty());
    images
        .map(|(folder, images)| LibraryChange::Folder {
            folder,
            images,
            is_added,
        })
        .collect()
}

fn keyword_changes(
    images: impl IntoIterator<Item = (KeywordId, Vec<ImageId>)>,
    is_added: bool,
) -> Vec<LibraryChange> {
    let images = images.into_iter().filter(|(_, images)| !images.is_empty());
    images
        .map(|(keyword, images)| LibraryChange::Keyword {
            keyword,
            images,
            is_added,
        })
        .collect()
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

/// Whether a photo can use the file of a similar one, with the edits that it has.
///
/// The same edits look completely different for RAW files. The JPEG of a RAW photo belongs to its
/// file, so it would not fit any more.
pub fn can_use_file_of(photo: &ImageRef, other: &ImageRef) -> bool {
    photo.format.is_same_kind(other.format)
        && photo.path != other.path
        && photo.companion.is_none()
        && other.companion.is_none()
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use lumenark_core::{CameraInfo, ImageFormat};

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
    fn test_camera_and_lens_filters() {
        let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
        let set_camera = |library: &mut Library, id: ImageId, camera: Option<CameraInfo>| {
            let image = library
                .images
                .iter_mut()
                .find(|image| image.id == id)
                .unwrap();
            image.camera = camera;
        };
        set_camera(
            &mut library,
            ids[0],
            Some(CameraInfo {
                maker: Some("Canon".into()),
                model: Some("EOS R5".into()),
                lens: Some("RF 50mm f/1.2L".into()),
            }),
        );
        set_camera(
            &mut library,
            ids[1],
            Some(CameraInfo {
                maker: Some("Nikon".into()),
                model: Some("Z6".into()),
                lens: None,
            }),
        );
        // ids[2] remains unread (None), unlike ids[1]'s read but missing lens.
        library.set_rating(&catalog, &ids[1..], 4).unwrap();

        let shown = |filter: PhotoFilter| library.photos(Place::AllPhotos, &filter);
        let default = PhotoFilter::default;
        assert_eq!(
            shown(PhotoFilter {
                camera: "canon".into(),
                ..default()
            }),
            [ids[0]]
        );
        assert_eq!(
            shown(PhotoFilter {
                camera: "eos r5".into(),
                ..default()
            }),
            [ids[0]]
        );
        assert_eq!(
            shown(PhotoFilter {
                camera: "Z6".into(),
                ..default()
            }),
            [ids[1]]
        );
        assert_eq!(
            shown(PhotoFilter {
                lens: "50MM".into(),
                ..default()
            }),
            [ids[0]]
        );
        assert!(
            shown(PhotoFilter {
                lens: "24mm".into(),
                ..default()
            })
            .is_empty()
        );
        assert!(
            shown(PhotoFilter {
                camera: "Canon".into(),
                lens: "24mm".into(),
                ..default()
            })
            .is_empty()
        );

        // OR still lets an unread legacy photo match through another condition.
        let either = PhotoFilter {
            camera: "Canon".into(),
            min_rating: 4,
            match_any: true,
            ..default()
        };
        assert_eq!(shown(either.clone()), [ids[2], ids[1], ids[0]]);
        assert!(
            shown(PhotoFilter {
                match_any: false,
                ..either
            })
            .is_empty()
        );

        let whitespace = PhotoFilter {
            camera: " ".into(),
            lens: "\t".into(),
            ..default()
        };
        assert!(!whitespace.is_active());
        assert_eq!(shown(whitespace), [ids[2], ids[1], ids[0]]);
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

    /// Everything that a step can change, as text.
    fn state(library: &Library, catalog: &Catalog) -> String {
        fn nodes<Id: std::fmt::Debug>(contents: &HashMap<Id, HashSet<ImageId>>) -> Vec<String> {
            let contents = contents.iter().filter(|(_, images)| !images.is_empty());
            let mut nodes: Vec<_> = contents
                .map(|(id, images)| {
                    let mut images: Vec<_> = images.iter().map(ToString::to_string).collect();
                    images.sort();
                    format!("{id:?} {images:?}")
                })
                .collect();
            nodes.sort();
            nodes
        }
        let read = |library: &Library| {
            let contents = nodes(&library.contents);
            let keywords = nodes(&library.keyword_contents);
            format!("{:?} {contents:?} {keywords:?}", library.images)
        };
        let state = read(library);
        assert_eq!(read(&Library::load(catalog).unwrap()), state);
        state
    }

    #[test]
    fn test_decide_about_similar_photos() {
        let catalog = Catalog::in_memory().unwrap();
        let mut insert = |name: &str| {
            let format = ImageFormat::from_extension(name.rsplit_once('.').unwrap().1).unwrap();
            let image = ImageRef::new(name.into(), 60, 40, format, name.into());
            catalog.insert_image(&image).unwrap();
            image.id
        };
        let [small, large, sent, raw, other] = [
            "/small.jpg",
            "/large.png",
            "/sent.jpg",
            "/raw.nef",
            "/other.jpg",
        ]
        .map(&mut insert);
        let copy = catalog.create_variant(sent).unwrap().id;
        let mut library = Library::load(&catalog).unwrap();
        library.set_rating(&catalog, &[small], 5).unwrap();

        // A RAW file needs other edits, and nothing else happens then.
        let result = library.resolve_similar(&catalog, &[(small, raw)], &[sent], &[]);
        assert!(matches!(result, Err(ServiceError::DifferentKind(_))));
        assert_eq!(library.images().len(), 6);

        let removed = library
            .resolve_similar(&catalog, &[(small, large)], &[sent], &[])
            .unwrap();
        assert_eq!(
            HashSet::from_iter(removed),
            HashSet::from([large, sent, copy])
        );
        let image = library.image(small).unwrap();
        assert_eq!(
            (image.path.as_path(), image.rating),
            (Path::new("/large.png"), 5)
        );
        let ids: HashSet<_> = library.images().iter().map(|image| image.id).collect();
        assert_eq!(ids, HashSet::from([small, raw, other]));

        let step = library.undo(&catalog).unwrap().unwrap();
        assert_eq!(
            HashSet::from_iter(step.restored),
            HashSet::from([large, sent, copy])
        );
        assert_eq!(library.image(small).unwrap().path, Path::new("/small.jpg"));
        assert_eq!(library.images().len(), 6);
        let step = library.redo(&catalog).unwrap().unwrap();
        assert_eq!((step.removed.len(), step.changed.len()), (3, 4));
        assert_eq!(library.image(small).unwrap().path, Path::new("/large.png"));
        assert_eq!(
            library.name_of_undo(),
            Some("Deciding about similar photos")
        );
    }

    #[test]
    fn test_undo_and_redo_every_change() {
        let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
        let folder = library.create_folder(&catalog, None, "Trips").unwrap();
        let inner = library
            .create_folder(&catalog, Some(folder), "Rome")
            .unwrap();
        let italy = library.create_keyword(&catalog, None, "Italy").unwrap();
        let rome = library
            .create_keyword(&catalog, Some(italy), "Rome")
            .unwrap();
        // Without the steps so far.
        library = Library::load(&catalog).unwrap();
        let template = DescriptionTemplate {
            creator: "Ana".into(),
            copyright: "© Ana".into(),
        };

        type Change = Box<dyn Fn(&mut Library, &Catalog, &[ImageId])>;
        let changes: Vec<(&str, Change)> = vec![
            (
                "Rating",
                Box::new(|l, c, ids| l.set_rating(c, &ids[1..], 4).unwrap()),
            ),
            (
                "Rating",
                Box::new(|l, c, ids| l.set_rating(c, ids, 2).unwrap()),
            ),
            (
                "Label",
                Box::new(|l, c, ids| l.set_label(c, ids, Some(ColorLabel::Red)).unwrap()),
            ),
            (
                "Flag",
                Box::new(|l, c, ids| l.set_flag(c, &ids[..1], Flag::Reject).unwrap()),
            ),
            (
                "Title",
                Box::new(|l, c, ids| {
                    let text = DescriptionText::Title;
                    l.set_text(c, &ids[..2], text, "Rome").unwrap();
                }),
            ),
            (
                "Location",
                Box::new(|l, c, ids| l.set_location(c, ids, Some([41.9, 12.5])).unwrap()),
            ),
            (
                "Location",
                Box::new(|l, c, ids| l.set_location(c, &ids[..1], None).unwrap()),
            ),
            (
                "Creator and copyright",
                Box::new(move |l, c, ids| {
                    l.apply_template(c, ids, &template).unwrap();
                }),
            ),
            (
                "Adding to a folder",
                Box::new(move |l, c, ids| l.add_to_folder(c, folder, &ids[..2]).unwrap()),
            ),
            (
                "Adding to a folder",
                Box::new(move |l, c, ids| l.add_to_folder(c, inner, &ids[1..]).unwrap()),
            ),
            (
                "Removing from a folder",
                Box::new(move |l, c, ids| l.remove_from_folder(c, folder, &ids[1..]).unwrap()),
            ),
            (
                "Adding a keyword",
                Box::new(move |l, c, ids| l.add_keyword(c, rome, ids).unwrap()),
            ),
            (
                "Adding a keyword",
                Box::new(|l, c, ids| {
                    assert_eq!(l.add_keyword_paths(c, &["Sea", "Italy", "Boat"], ids), 3);
                }),
            ),
            (
                "Removing a keyword",
                Box::new(move |l, c, ids| l.remove_keyword(c, italy, &ids[..2]).unwrap()),
            ),
            (
                "Removing from the library",
                Box::new(|l, c, ids| l.remove_photos(c, &ids[1..]).unwrap()),
            ),
        ];

        let mut states = vec![state(&library, &catalog)];
        for (name, change) in &changes {
            change(&mut library, &catalog, &ids);
            assert_eq!(library.name_of_undo(), Some(*name));
            states.push(state(&library, &catalog));
        }
        for _ in 0..2 {
            for (index, (name, _)) in changes.iter().enumerate().rev() {
                let step = library.undo(&catalog).unwrap().unwrap();
                assert_eq!(step.name, *name);
                assert!(!step.changed.is_empty());
                assert!(state(&library, &catalog) == states[index], "undo {name}");
            }
            assert_eq!(library.undo(&catalog).unwrap(), None);
            for (index, (name, _)) in changes.iter().enumerate() {
                let step = library.redo(&catalog).unwrap().unwrap();
                assert_eq!(step.name, *name);
                assert!(
                    state(&library, &catalog) == states[index + 1],
                    "redo {name}"
                );
            }
            assert_eq!(library.redo(&catalog).unwrap(), None);
        }
        let step = library.undo(&catalog).unwrap().unwrap();
        assert_eq!(step.restored, ids[1..]);
        let step = library.redo(&catalog).unwrap().unwrap();
        assert_eq!(step.removed, ids[1..]);
    }

    #[test]
    fn test_steps() {
        let (catalog, mut library, ids) = library(&["a.jpg"]);
        // This changes nothing.
        library.set_rating(&catalog, &ids, 0).unwrap();
        assert_eq!(library.name_of_undo(), None);

        library.set_rating(&catalog, &ids, 1).unwrap();
        library.undo(&catalog).unwrap();
        library.set_flag(&catalog, &ids, Flag::Pick).unwrap();
        // A new change clears what could be redone.
        assert_eq!(library.name_of_redo(), None);

        for step in 0..150 {
            library.set_rating(&catalog, &ids, step % 5).unwrap();
        }
        let mut count = 0;
        while library.undo(&catalog).unwrap().is_some() {
            count += 1;
        }
        assert_eq!(count, 100);
    }

    #[test]
    // Comprehensive undo/redo state-machine test; the inline `step!` macro and
    // long assert sequence are clearer kept together than split into helpers.
    #[allow(clippy::cognitive_complexity)]
    fn test_undo_and_redo_changes_of_folders_and_keywords() {
        let (catalog, mut library, ids) = library(&["a.jpg", "b.jpg", "c.jpg"]);
        let mut states = vec![(None, tree_state(&library, &catalog))];
        macro_rules! step {
            ($name:literal, $change:expr) => {{
                let result = $change.unwrap();
                assert_eq!(library.name_of_undo(), Some($name));
                let state = tree_state(&library, &catalog);
                assert!(states.last().unwrap().1 != state, "{}", $name);
                states.push((Some($name), state));
                result
            }};
        }
        let c = &catalog;
        let work = step!("Creating a project", library.create_project(c, "Work"));
        let settings = ProjectSettings {
            watermark: Some("mark".into()),
            ..Default::default()
        };
        step!(
            "Project settings",
            library.set_project_settings(c, work, &settings)
        );
        let trips = step!(
            "Creating a folder",
            library.create_folder(c, None, "New folder")
        );
        step!(
            "Renaming a folder",
            library.rename_folder(c, trips, "Trips")
        );
        step!(
            "Adding to a folder",
            library.add_to_folder(c, trips, &ids[..2])
        );
        let rome = step!(
            "Creating a folder",
            library.create_folder(c, Some(trips), "Rome")
        );
        step!(
            "Adding to a folder",
            library.add_to_folder(c, rome, &ids[1..])
        );
        let mut rule = SmartRule {
            place: Place::Folder(rome),
            filter: PhotoFilter::default(),
        };
        let smart = step!(
            "Creating a smart folder",
            library.create_smart_folder(c, "Good", &rule)
        );
        rule.filter.min_rating = 3;
        step!("Changing a smart folder", library.set_rule(c, smart, &rule));
        step!("Moving a folder", library.move_folder(c, trips, Some(work)));
        step!("Deleting a folder", library.delete_folder(c, work));

        step!(
            "Adding a keyword",
            library.add_keyword_path(c, "Italy/Rome", &ids[..2])
        );
        let italy = library.create_keyword(c, None, "Italy").unwrap();
        let roma = step!(
            "Adding a keyword",
            library.add_keyword_path(c, "Italia/Rome", &ids[1..])
        );
        step!(
            "Renaming a keyword",
            library.rename_keyword(c, roma, "Roma")
        );
        step!(
            "Renaming a keyword",
            library.rename_keyword(c, roma, "rome")
        );
        let italia = library.create_keyword(c, None, "Italia").unwrap();
        step!("Merging keywords", library.merge_keyword(c, italia, italy));
        let sea = step!("Creating a keyword", library.create_keyword(c, None, "Sea"));
        step!(
            "Moving a keyword",
            library.move_keyword(c, sea, Some(italy))
        );
        // Restoring photos needs folders and keywords that are deleted later.
        step!(
            "Creating a folder",
            library.add_to_new_folder(c, "Best", &ids)
        );
        step!(
            "Removing from the library",
            library.remove_photos(c, &ids[..1])
        );
        step!("Deleting a keyword", library.delete_keyword(c, italy));

        for _ in 0..2 {
            for index in (1..states.len()).rev() {
                let step = library.undo(c).unwrap().unwrap();
                assert_eq!(Some(step.name), states[index].0);
                let state = tree_state(&library, c);
                assert_eq!(state, states[index - 1].1, "undo {}", step.name);
            }
            assert_eq!(library.undo(c).unwrap(), None);
            for (name, expected) in &states[1..] {
                let step = library.redo(c).unwrap().unwrap();
                assert_eq!(Some(step.name), *name);
                assert_eq!(tree_state(&library, c), *expected, "redo {}", step.name);
            }
            assert_eq!(library.redo(c).unwrap(), None);
        }
    }

    /// Everything that a step can change, including folders and keywords.
    fn tree_state(library: &Library, catalog: &Catalog) -> String {
        let nodes = [TreeKind::Folders, TreeKind::Keywords].map(|kind| {
            let nodes = catalog.tree_nodes(kind).unwrap().into_iter();
            let mut nodes: Vec<_> = nodes.map(|node| format!("{node:?}")).collect();
            nodes.sort();
            nodes
        });
        let loaded = Library::load(catalog).unwrap();
        assert_eq!(
            format!("{:?}", library.folders),
            format!("{:?}", loaded.folders)
        );
        assert_eq!(
            format!("{:?}", library.keywords),
            format!("{:?}", loaded.keywords)
        );
        format!("{} {nodes:?}", state(library, catalog))
    }
}
