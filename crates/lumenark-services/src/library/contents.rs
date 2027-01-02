//! Which photos a place has, and which of them the filter shows.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

use chrono::{Days, Local, NaiveDate};
use lumenark_core::{
    CameraInfo, DescriptionText, FolderId, ImageId, ImageRef, KeywordId, PhotoFilter, Place,
    SmartRule,
};

use super::Library;
use super::custom_fields::CustomFields;

impl Library {
    /// The models of all cameras in the library, by name.
    pub fn cameras(&self) -> Vec<String> {
        self.camera_names(|camera| camera.model.as_ref())
    }

    /// The names of all lenses in the library, by name.
    pub fn lenses(&self) -> Vec<String> {
        self.camera_names(|camera| camera.lens.as_ref())
    }

    fn camera_names(&self, name: fn(&CameraInfo) -> Option<&String>) -> Vec<String> {
        let cameras = self.images.iter().filter_map(|image| image.camera.as_ref());
        let names = cameras
            .filter_map(name)
            .filter(|name| !name.trim().is_empty());
        let names: HashSet<_> = names.collect();
        let mut names: Vec<_> = names.into_iter().cloned().collect();
        names.sort_by_cached_key(|name| (name.to_lowercase(), name.clone()));
        names
    }

    /// Photos in a place that match the filter, each once, the latest first.
    pub fn photos(&self, place: Place, filter: &PhotoFilter) -> Vec<ImageId> {
        self.photos_on(Local::now().date_naive(), place, filter)
    }

    pub(super) fn photos_on(
        &self,
        today: NaiveDate,
        place: Place,
        filter: &PhotoFilter,
    ) -> Vec<ImageId> {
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

    /// The photos of a virtual folder without its subfolders.
    pub(crate) fn photos_directly_in(&self, folder: FolderId) -> impl Iterator<Item = ImageId> {
        self.contents.get(&folder).into_iter().flatten().copied()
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

    pub(super) fn with_subfolders(&self, id: FolderId) -> Vec<FolderId> {
        let nodes = self.folders.iter().map(|folder| (folder.id, folder.parent));
        with_descendants(&[id], nodes)
    }

    pub(super) fn with_inner_keywords(&self, ids: &[KeywordId]) -> Vec<KeywordId> {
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
}

/// A filter that is prepared to check many photos.
struct Condition<'a> {
    /// Photos in the place. `None` if all are.
    members: Option<HashSet<ImageId>>,
    /// Whether to show only photos that are not in `members`.
    is_inverted: bool,
    filter: &'a PhotoFilter,
    custom_fields: &'a CustomFields,
    /// Each word in lower case, and the photos with a keyword or a custom field whose name contains
    /// it.
    words: Vec<(String, HashSet<ImageId>)>,
    camera: String,
    lens: String,
    first_day: Option<NaiveDate>,
}

impl<'a> Condition<'a> {
    fn new(library: &'a Library, today: NaiveDate, place: Place, filter: &'a PhotoFilter) -> Self {
        let words = filter.text.split_whitespace().map(|word| {
            let word = word.to_lowercase();
            let keywords = library.keywords.iter();
            let found: Vec<_> = keywords
                .filter(|keyword| keyword.name.to_lowercase().contains(&word))
                .map(|keyword| keyword.id)
                .collect();
            let mut photos = library.with_keyword(&found);
            photos.extend(library.custom_fields.photos_with_name(&word));
            (word, photos)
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
            custom_fields: &library.custom_fields,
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

        let is_any = |value: Option<&String>, names: &[String]| {
            value.is_some_and(|value| names.iter().any(|name| name == value))
        };
        let camera = image.camera.as_ref();
        let model = camera.and_then(|camera| camera.model.as_ref());
        let lens = camera.and_then(|camera| camera.lens.as_ref());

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
            let mut texts = [&[&*image.filename], &texts[..]].concat();
            texts.extend(self.custom_fields.texts(image.id));
            if let Some(camera) = &image.camera {
                let names = [&camera.maker, &camera.model, &camera.lens];
                texts.extend(names.into_iter().flatten().map(String::as_str));
            }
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
            // Chosen models and lenses: active when any are chosen.
            !filter.cameras.is_empty(),
            !filter.lenses.is_empty(),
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
            is_any(model, &filter.cameras),
            is_any(lens, &filter.lenses),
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
