//! Groups of new photos that look similar to each other, and what the user decides about them before they
//! are imported. [`crate::import::group_review`] compares them side by side, and
//! [`crate::import::duplicates`] compares new photos with those of the library.

use std::collections::HashSet;
use std::path::PathBuf;

use eframe::egui::Color32;
use lumenark_services::{PhotoHint, SharpPart, SimilarNewPhoto};

use crate::import::duplicates::Choice;
use crate::import::view::PhotoList;
use crate::library::face_views::hint_texts;
use crate::localization::{Localizer, MessageArgs, MessageId};

/// New photos that look similar. The numbers are positions in the list of photos.
pub(crate) struct NewGroup {
    pub photos: Vec<SimilarNewPhoto>,
    /// The photo that the others are compared with.
    pub kept: usize,
    /// Photos that the user wants to import next to it. It is never one of them.
    chosen: HashSet<usize>,
    /// What may help to decide about each of the photos. At first only their sharpness.
    hints: Vec<PhotoHint>,
    /// The same without what is known about faces.
    sharpness: Vec<PhotoHint>,
    /// Whether nothing better comes any more.
    pub has_all_hints: bool,
    /// Whether the user decided anything here.
    is_touched: bool,
}

/// A photo of a group, with the number of the group.
pub(crate) type Position = (usize, usize);

/// What the scan knows about a photo before it looks for faces.
fn sharpness_hint(photo: &SimilarNewPhoto) -> PhotoHint {
    PhotoHint {
        sharper: photo.is_sharpest.then_some(SharpPart::Photo),
        is_best: photo.is_sharpest,
        ..PhotoHint::default()
    }
}

impl PhotoList {
    pub fn set_groups(&mut self, groups: Vec<Vec<SimilarNewPhoto>>) {
        for item in &mut self.items {
            item.group = None;
        }
        for (number, group) in groups.iter().enumerate() {
            for photo in group {
                self.items[photo.index].group = Some(number);
            }
        }
        let groups = groups.into_iter().map(|photos| NewGroup {
            // Then others have to become the best one less often.
            kept: (photos.iter().find(|photo| photo.is_sharpest))
                .unwrap_or(&photos[0])
                .index,
            hints: photos.iter().map(sharpness_hint).collect(),
            sharpness: photos.iter().map(sharpness_hint).collect(),
            photos,
            chosen: HashSet::new(),
            has_all_hints: false,
            is_touched: false,
        });
        self.groups = groups.collect();
        self.arrange_new_groups();
    }

    /// More is known about the photos of a group now. If `may_change`, and the user decided nothing yet, the
    /// others are compared with the best one.
    pub fn set_hints(&mut self, group: usize, hints: Vec<PhotoHint>, may_change: bool) {
        let count = self.groups.get(group).map(|group| group.photos.len());
        if count != Some(hints.len()) {
            return;
        }
        let members = self.members(group);
        let of = &mut self.groups[group];
        (of.hints, of.has_all_hints) = (hints, true);
        let is_best = |index: usize| {
            let mut photos = of.photos.iter().zip(&of.hints);
            photos.any(|(photo, hint)| photo.index == index && hint.is_best)
        };
        let is_selected = |index: &usize| self.items[*index].is_selected;
        let is_untouched = !of.is_touched && members.iter().all(is_selected);
        if may_change && is_untouched && !is_best(of.kept) {
            let best = members.into_iter().find(|index| is_best(*index));
            of.kept = best.unwrap_or(of.kept);
        }
    }

    /// What may help to decide about a photo, if it has similar ones next to it.
    pub fn hint(&self, index: usize) -> Option<&PhotoHint> {
        let group = &self.groups[self.group_of(index)?];
        let position = group.photos.iter().position(|photo| photo.index == index)?;
        let hints = if self.hides_faces {
            &group.sharpness
        } else {
            &group.hints
        };
        hints.get(position)
    }

    /// The photos of a group that the user sees. Hidden ones are not imported.
    pub fn members(&self, group: usize) -> Vec<usize> {
        let photos = self.groups[group].photos.iter().map(|photo| photo.index);
        photos
            .filter(|index| self.is_visible(&self.items[*index]))
            .collect()
    }

    /// The group of a photo, if the user sees another photo of it as well.
    pub fn group_of(&self, index: usize) -> Option<usize> {
        let group = self.items[index].group?;
        (self.members(group).len() > 1).then_some(group)
    }

    /// Groups with something to compare.
    pub fn shown_groups(&self) -> impl Iterator<Item = (usize, Vec<usize>)> {
        let groups = (0..self.groups.len()).map(|group| (group, self.members(group)));
        groups.filter(|(_, members)| members.len() > 1)
    }

    /// How many photos have a similar one next to them, and the first of them.
    pub fn similar_new(&self) -> Option<(usize, usize)> {
        let mut groups = self.shown_groups().peekable();
        let first = groups.peek()?.1[0];
        Some((groups.map(|(_, members)| members.len()).sum(), first))
    }

    /// What to show on top of a photo with similar ones. An open stack says that they are similar.
    pub fn new_badge(&self, index: usize, localization: &Localizer) -> Option<(String, Color32)> {
        let group = self.group_of(index)?;
        let is_chosen = self.groups[group].chosen.contains(&index);
        let (kind, color) = if is_chosen && self.items[index].is_selected {
            ("keep", Choice::KeepBoth.color())
        } else if let Some(hint) = self.hint(index).and_then(|hint| {
            // Closed eyes matter more than sharpness.
            hint_texts(hint, localization).pop()
        }) {
            return Some((hint.text, hint.color));
        } else if self.stacks.is_on() {
            return None;
        } else {
            ("similar-new", Color32::WHITE)
        };
        let args = MessageArgs::new().with("kind", kind);
        Some((localization.format(MessageId::ImportBadge, &args), color))
    }

    /// Everything to decide about, in its order.
    pub fn to_compare(&self) -> Vec<Position> {
        let groups = self.shown_groups();
        let photos = groups.flat_map(|(group, members)| {
            let kept = self.groups[group].kept;
            let others = members.into_iter().filter(move |index| *index != kept);
            others.map(move |index| (group, index))
        });
        photos.collect()
    }

    /// Never compare with a photo that is not imported if there is another one.
    pub fn choose_kept(&mut self, group: usize) {
        let members = self.members(group);
        let is_selected = |index: &usize| self.items[*index].is_selected;
        let kept = self.groups[group].kept;
        if members.contains(&kept) && is_selected(&kept) {
            return;
        }
        let next = members.iter().find(|index| is_selected(index));
        if let Some(next) = next.or(members.first()).copied() {
            self.groups[group].kept = next;
            self.groups[group].chosen.remove(&next);
        }
    }

    /// Compare the others with this photo instead. What the user decided about them stays.
    pub fn keep_new(&mut self, group: usize, index: usize) {
        self.items[index].is_selected = true;
        self.groups[group].is_touched = true;
        self.groups[group].kept = index;
        self.groups[group].chosen.remove(&index);
    }

    /// `None` if the user did not decide yet.
    pub fn new_choice(&self, (group, index): Position) -> Option<Choice> {
        if !self.items[index].is_selected {
            return Some(Choice::Skip);
        }
        let is_chosen = self.groups[group].chosen.contains(&index);
        is_chosen.then_some(Choice::KeepBoth)
    }

    /// Decide about a photo.
    pub fn choose_new(&mut self, (group, index): Position, choice: Choice) {
        // One of both must be imported.
        let kept = self.groups[group].kept;
        self.items[kept].is_selected = true;
        self.groups[group].is_touched = true;
        let chosen = &mut self.groups[group].chosen;
        if choice == Choice::KeepBoth {
            chosen.insert(index);
        } else {
            chosen.remove(&index);
        }
        self.items[index].is_selected = choice != Choice::Skip;
    }

    /// Import a new photo or not. Of identical new files, the import only adds those that the user wants.
    pub fn choose_single(&mut self, index: usize, is_wanted: bool) {
        let Some(group) = self.items[index].group else {
            self.items[index].is_selected = is_wanted;
            return;
        };
        let mut added = self.same_content(group, index);
        added.retain(|other| self.is_added(*other));
        self.items[index].is_selected = is_wanted;
        if !is_wanted {
            self.groups[group].chosen.remove(&index);
        } else if self.is_identical_to_other(group, index) {
            self.settle_identical(group, index, &added);
        }
    }

    /// Import a file next to those that are identical to it and already added. The others stay skipped,
    /// also if the user changes their mind about one of these later.
    fn settle_identical(&mut self, group: usize, index: usize, added: &[usize]) {
        for other in self.same_content(group, index) {
            let is_wanted = other == index || added.contains(&other);
            self.items[other].is_selected = is_wanted;
            if is_wanted && other != self.groups[group].kept {
                self.groups[group].chosen.insert(other);
            }
        }
    }

    /// The photos of a group with the same content as this one, which is one of them.
    fn same_content(&self, group: usize, index: usize) -> Vec<usize> {
        let photos = &self.groups[group].photos;
        let content = photos.iter().find(|photo| photo.index == index);
        let content = content.map(|photo| photo.content);
        let same = photos.iter().filter(|photo| Some(photo.content) == content);
        same.map(|photo| photo.index)
            .filter(|index| self.is_visible(&self.items[*index]))
            .collect()
    }

    fn is_identical_to_other(&self, group: usize, index: usize) -> bool {
        let mut photos = self.groups[group].photos.iter();
        photos.any(|photo| photo.index == index && photo.has_same_content)
    }

    /// Whether the import adds this photo, or replaces one of the library with it.
    pub fn is_added(&self, index: usize) -> bool {
        if self.items[index].is_skipped() {
            return false;
        }
        let Some(group) = self.group_of(index) else {
            return true;
        };
        if !self.is_identical_to_other(group, index) {
            return true;
        }
        let same = self.same_content(group, index);
        let kept = self.kept_of(group).into_iter().map(|photo| photo.index);
        let kept: Vec<_> = kept.filter(|other| same.contains(other)).collect();
        if !kept.is_empty() {
            return kept.contains(&index);
        }
        // Without a decision, the import adds the first of them.
        let selected = same
            .into_iter()
            .filter(|other| self.items[*other].is_selected);
        selected.min() == Some(index)
    }

    /// Photos of the group without a decision.
    pub fn undecided(&self, group: usize) -> Vec<Position> {
        let mut photos = self.to_compare();
        photos.retain(|photo| photo.0 == group && self.new_choice(*photo).is_none());
        photos
    }

    pub fn choose_undecided(&mut self, group: usize, choice: Choice) {
        for photo in self.undecided(group) {
            self.choose_new(photo, choice);
        }
    }

    /// Import all photos of a group, also those that the user skipped before.
    pub fn keep_all(&mut self, group: usize) {
        self.groups[group].is_touched = true;
        for index in self.members(group) {
            self.items[index].is_selected = true;
            if index != self.groups[group].kept {
                self.groups[group].chosen.insert(index);
            }
        }
        // The photo that the others are compared with can be hidden.
        self.choose_kept(group);
    }

    /// Whether the user decided about all photos of a group.
    pub fn is_decided(&self, group: usize) -> bool {
        let kept = self.groups[group].kept;
        let mut others = self
            .members(group)
            .into_iter()
            .filter(|index| *index != kept);
        others.all(|index| self.new_choice((group, index)).is_some())
    }

    /// Photos to import that the user wants to keep next to each other.
    pub fn kept_together(&self) -> Vec<Vec<PathBuf>> {
        let path = |photo: &SimilarNewPhoto| self.items[photo.index].candidate.path.clone();
        let groups = self.kept_groups();
        groups
            .map(|group| group.into_iter().map(path).collect())
            .collect()
    }

    /// Those of them that are identical to another file. The import would skip whichever comes last.
    pub fn kept_identical(&self) -> impl Iterator<Item = PathBuf> {
        let photos = self.kept_groups().flatten();
        let identical = photos.filter(|photo| photo.has_same_content);
        identical.map(|photo| self.items[photo.index].candidate.path.clone())
    }

    fn kept_groups(&self) -> impl Iterator<Item = Vec<&SimilarNewPhoto>> {
        let groups = (0..self.groups.len()).map(|group| self.kept_of(group));
        groups.filter(|group| !group.is_empty())
    }

    /// The photos of a group that the user keeps next to each other. Empty, or at least two.
    pub fn kept_of(&self, group: usize) -> Vec<&SimilarNewPhoto> {
        let group = &self.groups[group];
        let photos = group.photos.iter().filter(|photo| {
            let item = &self.items[photo.index];
            let is_kept = photo.index == group.kept || group.chosen.contains(&photo.index);
            is_kept && item.is_selected && self.is_visible(item)
        });
        let photos: Vec<_> = photos.collect();
        if photos.len() > 1 { photos } else { Vec::new() }
    }

    /// How many photos of a group are kept, skipped, and undecided.
    pub fn group_counts(&self, group: usize) -> [usize; 3] {
        let kept = self.groups[group].kept;
        let mut counts = [0; 3];
        for index in self.members(group) {
            let choice = self.new_choice((group, index));
            let is_kept = choice == Some(Choice::KeepBoth) || (index == kept && choice.is_none());
            let kind = match choice {
                _ if is_kept => 0,
                Some(_) => 1,
                None => 2,
            };
            counts[kind] += 1;
        }
        counts
    }

    /// The next photo to decide about, first in the same group, and then in the following ones.
    pub fn next_undecided(&self, (group, index): Position) -> Option<Position> {
        let find = |group: usize, after: usize| {
            let members = self.members(group);
            let (before, following) = members.split_at(after.min(members.len()));
            let kept = self.groups[group].kept;
            let mut photos = following.iter().chain(before).map(|index| (group, *index));
            photos.find(|photo| photo.1 != kept && self.new_choice(*photo).is_none())
        };
        let position = (self.members(group).iter()).position(|other| *other == index);
        find(group, position.map_or(0, |position| position + 1)).or_else(|| {
            let count = self.groups.len();
            let mut others = (1..count).map(|step| (group + step) % count);
            others.find_map(|group| find(group, 0))
        })
    }

    /// What the user decided about a group so far.
    pub fn decisions(&self, group: usize) -> Decisions {
        let of = &self.groups[group];
        let photos = of.photos.iter().map(|photo| photo.index);
        Decisions {
            group,
            kept: of.kept,
            chosen: of.chosen.clone(),
            selected: photos
                .map(|index| (index, self.items[index].is_selected))
                .collect(),
        }
    }

    /// Go back to earlier decisions.
    pub fn restore(&mut self, decisions: Decisions) {
        let group = &mut self.groups[decisions.group];
        (group.kept, group.chosen) = (decisions.kept, decisions.chosen);
        for (index, is_selected) in decisions.selected {
            self.items[index].is_selected = is_selected;
        }
    }
}

/// What the user decided about a group, to take back what comes later.
pub(crate) struct Decisions {
    group: usize,
    kept: usize,
    chosen: HashSet<usize>,
    selected: Vec<(usize, bool)>,
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageFormat;
    use lumenark_services::ImportCandidate;

    use super::*;
    use crate::import::group_review::NewReview;

    /// Photos named by their position. The first group has three of them, the second one two identical
    /// ones.
    fn list() -> PhotoList {
        let candidates = (0..6).map(|index| ImportCandidate {
            path: index.to_string().into(),
            companion: None,
            format: if index == 5 {
                ImageFormat::Png
            } else {
                ImageFormat::Jpeg
            },
            is_imported: Some(false),
            matches: Vec::new(),
        });
        let mut list = PhotoList::new(candidates.collect(), true);
        let group = |photos: &[usize], has_same_content| {
            let photos = photos.iter().map(|&index| SimilarNewPhoto {
                index,
                // Files of a group are either all identical, or all different.
                content: if has_same_content { photos[0] } else { index },
                has_same_content,
                captured_at: None,
                is_sharpest: false,
            });
            photos.collect()
        };
        list.set_groups(vec![group(&[0, 1, 5], false), group(&[2, 4], true)]);
        list
    }

    fn selected(list: &PhotoList) -> Vec<String> {
        list.selected().map(ImportCandidate::name).collect()
    }

    #[test]
    fn test_decide_about_new_photos() {
        let mut list = list();
        assert_eq!(list.similar_new(), Some((5, 0)));
        assert_eq!(list.to_compare(), [(0, 1), (0, 5), (1, 4)]);
        // Everything is imported without a decision, and nothing is remembered.
        assert_eq!(selected(&list).len(), 6);
        assert!(list.kept_together().is_empty());

        list.choose_new((0, 1), Choice::Skip);
        list.choose_undecided(0, Choice::KeepBoth);
        assert_eq!(selected(&list), ["0", "2", "3", "4", "5"]);
        let together: Vec<Vec<PathBuf>> = vec![vec!["0".into(), "5".into()]];
        assert_eq!(list.kept_together(), together);
        assert_eq!(list.group_counts(0), [2, 1, 0]);
        assert_eq!(list.group_counts(1), [1, 0, 1]);

        // The same choice again changes nothing.
        list.choose_new((0, 1), Choice::Skip);
        assert_eq!(selected(&list), ["0", "2", "3", "4", "5"]);
    }

    #[test]
    fn test_identical_files_are_only_imported_if_the_user_wants_it() {
        let mut list = list();
        list.choose_new((0, 1), Choice::KeepBoth);
        assert_eq!(list.kept_identical().count(), 0);
        // Both, because the order of the import decides which one it would skip.
        list.choose_new((1, 4), Choice::KeepBoth);
        let identical: Vec<PathBuf> = vec!["2".into(), "4".into()];
        assert_eq!(list.kept_identical().collect::<Vec<_>>(), identical);
        list.choose_new((1, 4), Choice::Skip);
        assert_eq!(list.kept_identical().count(), 0);
    }

    #[test]
    fn test_compare_with_another_photo() {
        let mut list = list();
        list.choose_new((0, 1), Choice::Skip);
        list.choose_new((0, 5), Choice::KeepBoth);
        list.keep_new(0, 1);
        assert_eq!(list.to_compare()[..2], [(0, 0), (0, 5)]);
        list.choose_new((0, 0), Choice::Skip);
        assert_eq!(selected(&list), ["1", "2", "3", "4", "5"]);
        let together: Vec<Vec<PathBuf>> = vec![vec!["1".into(), "5".into()]];
        assert_eq!(list.kept_together(), together);

        // Skipping never leaves out both photos, even if the grid changed in the meantime.
        list.select_visible(false);
        list.choose_new((0, 0), Choice::Skip);
        list.choose_new((0, 0), Choice::Skip);
        assert_eq!(selected(&list), ["1"]);
    }

    #[test]
    fn test_photos_that_are_not_imported() {
        let mut list = list();
        list.items[0].is_selected = false;
        let review = NewReview::new(&mut list, 0).unwrap();
        assert_eq!((list.groups[0].kept, review.shown()), (1, (0, 0)));
        // Hidden photos are not imported, so they are not compared either.
        list.choose_new((0, 5), Choice::KeepBoth);
        list.show_format(Some(ImageFormat::Png));
        assert!(NewReview::new(&mut list, 5).is_none());
        assert!(list.kept_together().is_empty() && list.similar_new().is_none());
        list.show_format(Some(ImageFormat::Jpeg));
        assert_eq!(list.to_compare(), [(0, 0), (1, 4)]);
        assert!(list.kept_together().is_empty());
    }

    #[test]
    fn test_the_sharpest_photo_is_only_a_hint() {
        let mut list = list();
        let photos = |sharpest: &[usize]| {
            let photos = (0..3).map(|index| SimilarNewPhoto {
                index,
                content: index,
                has_same_content: false,
                captured_at: None,
                is_sharpest: sharpest.contains(&index),
            });
            vec![photos.collect::<Vec<_>>()]
        };
        list.set_groups(photos(&[1, 2]));
        // The first one of them is on the left, but all photos are still imported.
        assert_eq!(list.groups[0].kept, 1);
        assert_eq!(list.selected().count(), 6);
        assert!(!list.is_decided(0) && list.kept_together().is_empty());
        assert_eq!(
            [0, 1, 2].map(|index| list.hint(index).unwrap().is_best),
            [false, true, true]
        );
        list.use_stacks(true);
        let badge = |index| list.new_badge(index, &Localizer::bootstrap());
        assert_eq!(badge(2).map(|(text, _)| text).as_deref(), Some("Sharper"));
        assert!(badge(0).is_none());
        list.set_groups(photos(&[]));
        assert_eq!(list.groups[0].kept, 0);
    }

    #[test]
    fn test_faces_are_known_later() {
        let hints = |closed: &[usize]| {
            let hints = (0..3).map(|index| PhotoHint {
                closed_eyes: usize::from(closed.contains(&index)),
                is_best: !closed.contains(&index),
                ..PhotoHint::default()
            });
            hints.collect::<Vec<_>>()
        };
        let localization = Localizer::bootstrap();
        let mut list = list();
        assert!(!list.groups[0].has_all_hints);
        list.set_hints(0, hints(&[0]), true);
        assert_eq!(
            (list.groups[0].kept, list.groups[0].has_all_hints),
            (1, true)
        );
        assert_eq!(
            list.new_badge(0, &localization).unwrap().0,
            "Closed eyes: 1"
        );
        assert_eq!(list.selected().count(), 6, "all photos are still imported");
        // Turned off and on again.
        list.hides_faces = true;
        assert_eq!(list.hint(0), Some(&PhotoHint::default()));
        list.hides_faces = false;
        assert_eq!(list.hint(0).unwrap().closed_eyes, 1);
        // The user looks at the photos.
        list.set_hints(0, hints(&[1]), false);
        assert_eq!(list.groups[0].kept, 1);
        // The user decided already.
        list.choose_new((0, 5), Choice::KeepBoth);
        list.set_hints(0, hints(&[0, 1]), true);
        assert_eq!(list.groups[0].kept, 1);
        // Hints of an earlier scan.
        list.set_hints(1, hints(&[0]), true);
        list.set_hints(7, hints(&[0]), true);
        assert!(!list.groups[1].has_all_hints);
    }
}
