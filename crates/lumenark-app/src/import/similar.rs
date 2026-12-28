//! Deciding about new photos that look similar to each other, before they are imported. It replaces the
//! grid of the import view while it is open. [`crate::import::duplicates`] compares new photos with those
//! of the library.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use eframe::egui::{self, Color32, Rect, Vec2, pos2, vec2};
use lumenark_services::SimilarNewPhoto;

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::import::duplicates::{
    Choice, FACTS_SPACING, Facts, GAP, LocalizedPlaceholder, Side, StripCell, facts_row, file_size,
    ui_choice, ui_compared_side_localized, ui_strip,
};
use crate::import::view::{ImportView, Item, PhotoList, import_presence};
use crate::localization::{Localizer, MessageArgs, MessageId};

const UNDECIDED: Color32 = Color32::from_gray(190);

/// New photos that look similar. The numbers are positions in the list of photos.
pub(crate) struct NewGroup {
    pub photos: Vec<SimilarNewPhoto>,
    /// The photo that the others are compared with.
    kept: usize,
    /// Photos that the user wants to import next to it. It is never one of them.
    chosen: HashSet<usize>,
}

/// A photo of a group, with the number of the group.
type Position = (usize, usize);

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
            kept: photos[0].index,
            photos,
            chosen: HashSet::new(),
        });
        self.groups = groups.collect();
        self.arrange_new_groups();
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
            ("keep-both", Choice::KeepBoth.color())
        } else if self.stacks.is_on() {
            return None;
        } else {
            ("similar-new", Color32::WHITE)
        };
        let args = MessageArgs::new().with("kind", kind);
        Some((localization.format(MessageId::ImportBadge, &args), color))
    }

    /// Everything to decide about, in its order.
    fn to_compare(&self) -> Vec<Position> {
        let groups = self.shown_groups();
        let photos = groups.flat_map(|(group, members)| {
            let kept = self.groups[group].kept;
            let others = members.into_iter().filter(move |index| *index != kept);
            others.map(move |index| (group, index))
        });
        photos.collect()
    }

    /// Never compare with a photo that is not imported if there is another one.
    fn choose_kept(&mut self, group: usize) {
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
    fn keep_new(&mut self, group: usize, index: usize) {
        self.items[index].is_selected = true;
        self.groups[group].kept = index;
        self.groups[group].chosen.remove(&index);
    }

    /// `None` if the user did not decide yet.
    fn new_choice(&self, (group, index): Position) -> Option<Choice> {
        if !self.items[index].is_selected {
            return Some(Choice::Skip);
        }
        let is_chosen = self.groups[group].chosen.contains(&index);
        is_chosen.then_some(Choice::KeepBoth)
    }

    fn has_same_content(&self, (group, index): Position) -> bool {
        let mut photos = self.groups[group].photos.iter();
        photos.any(|photo| photo.index == index && photo.has_same_content)
    }

    /// Decide about a photo. The same choice again takes it back.
    fn choose_new(&mut self, position: Position, choice: Choice) {
        let (group, index) = position;
        let choice = Some(choice).filter(|choice| self.new_choice(position) != Some(*choice));
        // One of both must be imported.
        let kept = self.groups[group].kept;
        self.items[kept].is_selected = true;
        let chosen = &mut self.groups[group].chosen;
        if choice == Some(Choice::KeepBoth) {
            chosen.insert(index);
        } else {
            chosen.remove(&index);
        }
        self.items[index].is_selected = choice != Some(Choice::Skip);
    }

    /// Photos of the group without a decision.
    fn undecided(&self, group: usize) -> Vec<Position> {
        let mut photos = self.to_compare();
        photos.retain(|photo| photo.0 == group && self.new_choice(*photo).is_none());
        photos
    }

    fn keep_undecided(&mut self, group: usize) {
        for photo in self.undecided(group) {
            self.choose_new(photo, Choice::KeepBoth);
        }
    }

    /// Import all photos of a group, also those that the user skipped before.
    pub fn keep_all(&mut self, group: usize) {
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

    /// How many photos of all groups have which choice.
    fn new_counts_text(&self, localization: &Localizer) -> String {
        let mut counts = HashMap::new();
        for photo in self.to_compare() {
            *counts.entry(self.new_choice(photo)).or_insert(0) += 1;
        }
        let count = |choice| counts.get(&choice).copied().unwrap_or(0);
        let (skip, keep_both, undecided) = (
            count(Some(Choice::Skip)),
            count(Some(Choice::KeepBoth)),
            count(None),
        );
        let args = MessageArgs::new()
            .with("skip", skip)
            .with("keep-both", keep_both)
            .with("undecided", undecided)
            .with("skip-kind", import_presence(skip))
            .with("keep-both-kind", import_presence(keep_both))
            .with("undecided-kind", import_presence(undecided));
        localization.format(MessageId::ImportNewCounts, &args)
    }
}

fn choice_name(choice: Option<Choice>, localization: &Localizer) -> String {
    let key = choice.map_or("undecided", Choice::key);
    let args = MessageArgs::new().with("choice", key);
    localization.format(MessageId::ImportChoiceName, &args)
}

/// The photos that the user compares.
pub(crate) struct NewReview {
    shown: Position,
    kept: Side,
    other: Side,
    /// Zoom and position of both photos.
    shared_view: (f32, Vec2),
    /// Whether the strip must show the photo.
    scrolls: bool,
}

impl NewReview {
    /// Start with the group of a photo. `None` if there is nothing to compare with it.
    pub fn new(photos: &mut PhotoList, index: usize) -> Option<Self> {
        let group = photos.group_of(index)?;
        for group in 0..photos.groups.len() {
            photos.choose_kept(group);
        }
        let all = photos.to_compare();
        let mut members = all.iter().filter(|photo| photo.0 == group);
        let first = members.clone().next()?;
        // The photo that the user clicked, or the first one to decide about.
        let clicked = members.clone().find(|photo| photo.1 == index);
        let open = members.find(|photo| photos.new_choice(**photo).is_none());
        Some(Self {
            shown: *clicked.or(open).unwrap_or(first),
            kept: Side::new(),
            other: Side::new(),
            shared_view: (1.0, Vec2::ZERO),
            scrolls: true,
        })
    }

    fn show(&mut self, shown: Position) {
        (self.shown, self.scrolls) = (shown, true);
        self.shared_view = (1.0, Vec2::ZERO);
        self.kept.canvas.reset_view();
        self.other.canvas.reset_view();
    }

    /// Move one photo like the user moved the other one.
    fn synchronize(&mut self) {
        let sides = [&self.kept, &self.other].map(|side| side.canvas.view());
        let changed = sides.into_iter().find(|view| *view != self.shared_view);
        if let Some(view) = changed {
            self.shared_view = view;
            self.kept.canvas.set_view(view);
            self.other.canvas.set_view(view);
        }
    }
}

impl LumenarkApp {
    /// Render the comparison instead of the grid of the import view.
    pub(crate) fn ui_new_review(&mut self, ui: &mut egui::Ui) {
        let Some(mut view) = self.import.view.take() else {
            return;
        };
        if let Some(mut review) = view.new_review.take()
            && self.ui_new_photos(ui, &mut view, &mut review)
        {
            view.new_review = Some(review);
        } else {
            self.preview_before.invalidate();
            self.compare_preview.invalidate();
        }
        self.import.view = Some(view);
    }

    /// Returns whether the comparison stays open.
    fn ui_new_photos(
        &mut self,
        ui: &mut egui::Ui,
        view: &mut ImportView,
        review: &mut NewReview,
    ) -> bool {
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let all = view.photos.to_compare();
        let Some(position) = all.iter().position(|photo| *photo == review.shown) else {
            return false;
        };
        let neighbors = [position.checked_sub(1), Some(position + 1)];
        let [previous, following] =
            neighbors.map(|position| position.and_then(|position| all.get(position)).copied());
        let before = review.shown;
        let (mut next, mut stays) = (None, true);
        egui::Panel::top("new_review_top").show(ui, |ui| {
            ui.add_space(4.0);
            ui.horizontal(|ui| {
                let help = localization.text(MessageId::ImportBackToAllPhotosHint);
                stays = !ui
                    .button(localization.text(MessageId::ImportAllPhotos))
                    .on_hover_text(help)
                    .clicked();
                ui.separator();
                for (name, help, target) in [
                    ("⏴", MessageId::ImportPreviousPhotoHint, previous),
                    ("⏵", MessageId::ImportNextPhotoHint, following),
                ] {
                    let button = ui.add_enabled(target.is_some(), egui::Button::new(name));
                    if button.on_hover_text(localization.text(help)).clicked() {
                        next = target;
                    }
                }
                ui.label(group_text(&all, before.0, localization));
                ui.separator();
                let photos = &view.photos;
                let kept = (before.0, photos.groups[before.0].kept);
                let is_same = [before, kept].map(|photo| photos.has_same_content(photo));
                // Files with the same content could be of two kinds in one group.
                let is_same = is_same == [true; 2] && photos.groups[before.0].photos.len() == 2;
                ui.strong(localization.text(if is_same {
                    MessageId::ImportNewReviewIdentical
                } else {
                    MessageId::ImportNewReviewSimilar
                }));
            });
            ui.add_space(4.0);
        });
        egui::Panel::bottom("new_review_bottom").show(ui, |ui| {
            ui.add_space(6.0);
            let swapped = ui_new_choices(ui, &mut view.photos, before, localization);
            ui.add_space(6.0);
            let photos = &view.photos;
            let (group, kept) = (before.0, photos.groups[before.0].kept);
            let members = photos.members(group);
            let badge = |index| {
                if index == kept {
                    let args = MessageArgs::new().with("kind", "stays");
                    return StripCell::new(
                        localization.format(MessageId::ImportBadge, &args),
                        Color32::WHITE,
                        true,
                    );
                }
                let choice = photos.new_choice((group, index));
                let color = choice.map_or(UNDECIDED, Choice::color);
                StripCell::new(
                    choice_name(choice, localization),
                    color,
                    choice != Some(Choice::Skip),
                )
            };
            let scrolls = std::mem::take(&mut review.scrolls);
            let id = "new_review_photos";
            let (clicked, mut shown) = ui_strip(ui, id, photos, &members, before.1, scrolls, badge);
            shown.push(kept);
            view.request_thumbnails(&shown);
            let clicked = clicked.filter(|index| *index != kept);
            let clicked = clicked.map(|index| (group, index));
            next = swapped.or(clicked).or(next);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().show(ui, |ui| self.ui_new_sides(ui, view, review));

        if !ui.ctx().egui_wants_keyboard_input() {
            let pressed = |key| {
                ui.ctx()
                    .input_mut(|i| i.consume_key(egui::Modifiers::NONE, key))
            };
            for (key, choice) in [
                (egui::Key::Num1, Choice::Skip),
                (egui::Key::Num3, Choice::KeepBoth),
            ] {
                if pressed(key) {
                    view.photos.choose_new(before, choice);
                }
            }
            if pressed(egui::Key::Num4) {
                view.photos.keep_undecided(before.0);
            }
            if pressed(egui::Key::ArrowLeft) {
                next = previous.or(next);
            }
            if pressed(egui::Key::ArrowRight) {
                next = following.or(next);
            }
        }
        if let Some(next) = next.filter(|next| *next != before) {
            review.show(next);
        }
        stays
    }

    /// Render the photo that stays next to another one of the group.
    fn ui_new_sides(&mut self, ui: &mut egui::Ui, view: &ImportView, review: &mut NewReview) {
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let (group, other) = review.shown;
        let kept = &view.photos.items[view.photos.groups[group].kept];
        let other = &view.photos.items[other];
        for (side, item) in [(&mut review.kept, kept), (&mut review.other, other)] {
            let start = |path| Background::start(ui.ctx(), self.loading_work(path));
            side.load_localized(
                &(item.candidate.path.clone(), None),
                None,
                start,
                localization,
            );
        }

        let area = ui.available_rect_before_wrap();
        let middle = area.center().x;
        let left = Rect::from_min_max(area.min, pos2(middle - GAP, area.bottom()));
        let right = Rect::from_min_max(pos2(middle + GAP, area.top()), area.max);
        let facts_height = 6.0 * (facts_row(ui) + FACTS_SPACING) + GAP;
        let height = (area.height() - facts_height).max(80.0);
        let facts = [
            facts(kept, &review.kept, localization),
            facts(other, &review.other, localization),
        ];
        // Permanent legacy scope salts, independent of the localized titles.
        let sides = [
            (
                left,
                "Stays",
                "stays",
                kept,
                &mut review.kept,
                &mut self.preview_before,
            ),
            (
                right,
                "Similar",
                "similar",
                other,
                &mut review.other,
                &mut self.compare_preview,
            ),
        ];
        for (index, (area, legacy_id, side_key, item, side, preview)) in
            sides.into_iter().enumerate()
        {
            let args = MessageArgs::new().with("side", side_key);
            let placeholder = LocalizedPlaceholder {
                id: legacy_id,
                title: localization.format(MessageId::ImportReviewTitle, &args),
                texture: item.texture.as_ref(),
                note: String::new(),
            };
            let photo = Rect::from_min_size(area.min, vec2(area.width(), height));
            ui_compared_side_localized(
                ui,
                photo,
                side,
                preview,
                &self.renderer,
                &placeholder,
                localization,
            );
            let below = area.with_min_y(photo.bottom() + GAP);
            ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| {
                let id = ["new_kept_facts", "new_similar_facts"][index];
                facts[index].ui_localized(ui, id, &facts[1 - index], localization);
            });
        }
        review.synchronize();
    }
}

fn facts(item: &Item, side: &Side, localization: &Localizer) -> Facts {
    let path = &item.candidate.path;
    let session = side
        .session()
        .map(lumenark_services::ImageSession::image_ref);
    // The previous photo is still there while the next one loads.
    let image = session.filter(|image| image.path == *path);
    Facts::new(
        image,
        path,
        file_size(path),
        localization.text(MessageId::ImportEditsAsImported),
    )
}

/// Which of the groups this is, for example "Group 2 of 3, 4 photos".
fn group_text(all: &[Position], group: usize, localization: &Localizer) -> String {
    let mut groups: Vec<_> = all.iter().map(|photo| photo.0).collect();
    let count = groups.iter().filter(|other| **other == group).count() + 1;
    groups.dedup();
    let number = groups.iter().position(|other| *other == group);
    let args = MessageArgs::new()
        .with("number", number.unwrap_or(0) + 1)
        .with("total", groups.len())
        .with("count", count);
    localization.format(MessageId::ImportGroupText, &args)
}

/// Render the choices for a photo. Returns the photo to show if the user swapped them.
fn ui_new_choices(
    ui: &mut egui::Ui,
    photos: &mut PhotoList,
    shown: Position,
    localization: &Localizer,
) -> Option<Position> {
    let chosen = photos.new_choice(shown);
    let width = (ui.available_width() - ui.spacing().item_spacing.x) / 2.0;
    ui.horizontal(|ui| {
        for (choice, description, hint) in [
            (
                Choice::Skip,
                MessageId::ImportNewSkipDescription,
                MessageId::ImportNewSkipHint,
            ),
            (
                Choice::KeepBoth,
                MessageId::ImportNewKeepBothDescription,
                MessageId::ImportNewKeepBothHint,
            ),
        ] {
            let texts = [choice.name(localization), localization.text(description)];
            let response = ui_choice(ui, width, texts, chosen == Some(choice), true);
            if response.on_hover_text(localization.text(hint)).clicked() {
                photos.choose_new(shown, choice);
            }
        }
    });
    let mut swapped = None;
    ui.horizontal(|ui| {
        let (group, index) = shown;
        let button = ui.button(localization.text(MessageId::ImportSwapButton));
        if button
            .on_hover_text(localization.text(MessageId::ImportSwapHint))
            .clicked()
        {
            let previous = photos.groups[group].kept;
            photos.keep_new(group, index);
            swapped = Some((group, previous));
        }
        let has_undecided = !photos.undecided(group).is_empty();
        let button = ui.add_enabled(
            has_undecided,
            egui::Button::new(localization.text(MessageId::ImportKeepOthersButton)),
        );
        if button
            .on_hover_text(localization.text(MessageId::ImportKeepOthersHint))
            .clicked()
        {
            photos.keep_undecided(group);
        }
        ui.weak(photos.new_counts_text(localization));
    });
    swapped
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageFormat;
    use lumenark_services::ImportCandidate;

    use super::*;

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
        list.keep_undecided(0);
        assert_eq!(selected(&list), ["0", "2", "3", "4", "5"]);
        let together: Vec<Vec<PathBuf>> = vec![vec!["0".into(), "5".into()]];
        assert_eq!(list.kept_together(), together);
        assert_eq!(
            list.new_counts_text(&Localizer::bootstrap()),
            "Skip: 1 · Keep both: 1 · Undecided: 1"
        );

        // The same choice again takes it back.
        list.choose_new((0, 5), Choice::KeepBoth);
        list.choose_new((0, 1), Choice::Skip);
        assert_eq!(selected(&list).len(), 6);
        assert!(list.kept_together().is_empty());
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
        assert_eq!((list.groups[0].kept, review.shown), (1, (0, 0)));
        // Hidden photos are not imported, so they are not compared either.
        list.choose_new((0, 5), Choice::KeepBoth);
        list.show_format(Some(ImageFormat::Png));
        assert!(NewReview::new(&mut list, 5).is_none());
        assert!(list.kept_together().is_empty() && list.similar_new().is_none());
        list.show_format(Some(ImageFormat::Jpeg));
        assert_eq!(list.to_compare(), [(0, 0), (1, 4)]);
        assert!(list.kept_together().is_empty());
        assert_eq!(
            group_text(&list.to_compare(), 1, &Localizer::bootstrap()),
            "Group 2 of 2, 2 photos"
        );
        let localization = Localizer::bootstrap();
        let args = MessageArgs::new()
            .with("number", 1_usize)
            .with("total", 1_usize)
            .with("count", 1_usize);
        assert_eq!(
            localization.format(MessageId::ImportGroupText, &args),
            "Group 1 of 1, 1 photo"
        );
    }
}
