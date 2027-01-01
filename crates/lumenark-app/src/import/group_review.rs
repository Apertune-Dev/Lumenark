//! Comparing the photos of a group before their import, one after the other with the best one so far. It
//! replaces the grid of the import view while it is open. Each decision goes on to the next photo.
//! [`crate::import::similar`] has the groups and the decisions.

use std::sync::Arc;

use eframe::egui::{self, Color32, Key, Modifiers, Rect, Vec2, pos2, vec2};
use lumenark_services::{Candidate, PhotoHint};

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::import::duplicates::{
    Choice, FACTS_SPACING, Facts, GAP, LocalizedPlaceholder, Side, StripCell, facts_row, ui_choice,
    ui_compared_side_localized, ui_strip,
};
use crate::import::large_view::LargeFile;
use crate::import::similar::{Decisions, Position};
use crate::import::view::{ImportView, Item, PhotoList};
use crate::library::face_views::{ComparedFaces, hint_texts, title_with_hints};
use crate::localization::{Localizer, MessageArgs, MessageId};

const UNDECIDED: Color32 = Color32::from_gray(190);

/// What the user decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Skip,
    Keep,
    /// The photo is better than the best one so far. The user still has to decide about that one.
    Best,
    /// Skip all photos of the group that the user did not decide about.
    SkipRest,
    KeepRest,
}

/// What the user does in a frame.
#[derive(Default)]
struct Actions {
    decision: Option<Decision>,
    undoes: bool,
    next: Option<Position>,
    closes: bool,
}

/// The photos that the user compares.
pub(crate) struct NewReview {
    /// The photo next to the best one. It is never the best one itself.
    shown: Position,
    best: Side,
    other: Side,
    /// Zoom and position of both photos.
    shared_view: (f32, Vec2),
    /// Whether the strip must show the photo.
    scrolls: bool,
    /// What the groups were like before each decision, and which photo was shown.
    earlier: Vec<(Decisions, Position)>,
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
            best: Side::new(),
            other: Side::new(),
            shared_view: (1.0, Vec2::ZERO),
            scrolls: true,
            earlier: Vec::new(),
        })
    }

    pub fn shown(&self) -> Position {
        self.shown
    }

    fn show(&mut self, shown: Position) {
        let is_other_group = self.shown.0 != shown.0;
        (self.shown, self.scrolls) = (shown, true);
        // The same part of all photos of a group is interesting, like a face.
        if is_other_group {
            self.shared_view = (1.0, Vec2::ZERO);
            self.best.canvas.reset_view();
            self.other.canvas.reset_view();
        }
    }

    /// Move one photo like the user moved the other one.
    fn synchronize(&mut self) {
        let sides = [&self.best, &self.other].map(|side| side.canvas.view());
        let changed = sides.into_iter().find(|view| *view != self.shared_view);
        if let Some(view) = changed {
            self.shared_view = view;
            self.best.canvas.set_view(view);
            self.other.canvas.set_view(view);
        }
    }

    /// Follow a decision, and go on to the next photo without one.
    fn decide(&mut self, photos: &mut PhotoList, decision: Decision) {
        let (group, index) = self.shown;
        self.earlier.push((photos.decisions(group), self.shown));
        let mut stays = self.shown;
        match decision {
            Decision::Skip => photos.choose_new(self.shown, Choice::Skip),
            Decision::Keep => photos.choose_new(self.shown, Choice::KeepBoth),
            Decision::SkipRest => photos.choose_undecided(group, Choice::Skip),
            Decision::KeepRest => photos.choose_undecided(group, Choice::KeepBoth),
            Decision::Best => {
                stays = (group, photos.groups[group].kept);
                photos.keep_new(group, index);
                // It is loaded already.
                std::mem::swap(&mut self.best, &mut self.other);
            }
        }
        self.show(photos.next_undecided((group, index)).unwrap_or(stays));
    }

    fn undo(&mut self, photos: &mut PhotoList) {
        if let Some((decisions, shown)) = self.earlier.pop() {
            photos.restore(decisions);
            self.show(shown);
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
            self.face_views.invalidate();
            self.next_photos.clear();
            // The button goes to all photos, also if the user came from a large one.
            view.large = None;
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
        if !all.contains(&review.shown) {
            return false;
        }
        let mut actions = Actions::default();
        let (group, other) = review.shown;
        let hints = [view.photos.groups[group].kept, other]
            .map(|index| view.photos.hint(index).cloned().unwrap_or_default());
        let hints = hints.each_ref();
        let is_measuring = view.waits_for_hints(group, self.settings.import.finds_faces);
        egui::Panel::top("new_review_top").show(ui, |ui| {
            ui.add_space(4.0);
            ui_top(
                ui,
                &view.photos,
                &all,
                review.shown,
                localization,
                &mut actions,
                |ui| {
                    self.face_views.ui_button(ui, hints, localization);
                    if is_measuring {
                        ui.weak(localization.text(MessageId::FacesMeasuring));
                    }
                },
            );
            ui.add_space(4.0);
        });
        egui::Panel::bottom("new_review_bottom").show(ui, |ui| {
            ui.add_space(6.0);
            ui_decisions(ui, &view.photos, review, localization, &mut actions);
            ui.add_space(6.0);
            let clicked = ui_group(ui, view, review, localization);
            actions.next = clicked.or(actions.next);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().show(ui, |ui| self.ui_new_sides(ui, view, review, hints));
        if !ui.ctx().egui_wants_keyboard_input() {
            self.face_views.read_keys(ui.ctx(), hints);
            read_keys(ui.ctx(), &view.photos, &all, review.shown, &mut actions);
        }

        if actions.undoes {
            review.undo(&mut view.photos);
        } else if let Some(decision) = actions.decision {
            review.decide(&mut view.photos, decision);
        } else if let Some(next) = actions.next.filter(|next| *next != review.shown) {
            review.show(next);
        }
        !actions.closes
    }

    /// Render the best photo so far next to another one of the group.
    fn ui_new_sides(
        &mut self,
        ui: &mut egui::Ui,
        view: &mut ImportView,
        review: &mut NewReview,
        hints: [&PhotoHint; 2],
    ) {
        let localization = Arc::clone(&self.localization);
        let localization = localization.as_ref();
        let (group, other) = review.shown;
        let best = view.photos.groups[group].kept;
        let next = view.photos.next_undecided(review.shown);
        let next = next.map(|(_, index)| index).filter(|next| *next != other);
        view.request_large(
            [Some(best), Some(other), next]
                .into_iter()
                .flatten()
                .collect(),
        );
        let files = [best, other].map(|index| view.large_file(index));
        let sizes = [best, other].map(|index| view.large_size(ui.ctx(), index));
        let notes = [best, other].map(|index| view.large_note(index, localization));
        let best = &view.photos.items[best];
        let other = &view.photos.items[other];
        for (side, file) in [&mut review.best, &mut review.other]
            .into_iter()
            .zip(&files)
        {
            // A photo on a camera has to be copied first.
            let LargeFile::Ready(path) = file else {
                side.forget_all();
                continue;
            };
            let source = (path.clone(), None);
            // Reading it twice would take longer.
            if self.next_photos.is_reading(&source.0) {
                side.forget_others(&source);
                continue;
            }
            let start = |path| Background::start(ui.ctx(), self.loading_work(path));
            side.load_localized(&source, None, start, localization);
        }
        self.read_group_ahead(ui.ctx(), view, review);

        let area = ui.available_rect_before_wrap();
        let middle = area.center().x;
        let left = Rect::from_min_max(area.min, pos2(middle - GAP, area.bottom()));
        let right = Rect::from_min_max(pos2(middle + GAP, area.top()), area.max);
        let facts_height = 6.0 * (facts_row(ui) + FACTS_SPACING) + GAP;
        let height = (area.height() - facts_height).max(80.0);
        let facts = [
            facts(best, &files[0], sizes[0], &review.best, localization),
            facts(other, &files[1], sizes[1], &review.other, localization),
        ];
        // Permanent legacy scope salts, independent of the localized titles.
        let sides = [
            (
                left,
                "Stays",
                localization.text(MessageId::ImportGroupBest),
                best,
                &mut review.best,
                &mut self.preview_before,
            ),
            (
                right,
                "Similar",
                other.candidate.name(),
                other,
                &mut review.other,
                &mut self.compare_preview,
            ),
        ];
        for (index, (area, id, title, item, side, preview)) in sides.into_iter().enumerate() {
            let title = title_with_hints(title, hints[index], localization);
            let placeholder = LocalizedPlaceholder {
                id,
                title,
                texture: item.texture.as_ref(),
                note: notes[index].clone(),
            };
            let photo = Rect::from_min_size(area.min, vec2(area.width(), height));
            let compared = ComparedFaces {
                side,
                path: &item.candidate.path,
                hint: hints[index],
                title: &placeholder.title,
            };
            let can_show_faces = compared.session().is_some();
            let [whole, faces] = self.face_views.divide(photo, hints, can_show_faces);
            if let Some(faces) = faces {
                let renderer = &self.renderer;
                (self.face_views).ui(ui, faces, index, &compared, hints, renderer, localization);
            }
            if let Some(whole) = whole {
                ui_compared_side_localized(
                    ui,
                    whole,
                    side,
                    preview,
                    &self.renderer,
                    &placeholder,
                    localization,
                );
            }
            let below = area.with_min_y(photo.bottom() + GAP);
            ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| {
                let id = ["new_kept_facts", "new_similar_facts"][index];
                facts[index].ui_localized(ui, id, &facts[1 - index], localization);
            });
        }
        review.synchronize();
    }

    /// Read the photos that come next while the user looks at these ones.
    fn read_group_ahead(&mut self, ctx: &egui::Context, view: &ImportView, review: &NewReview) {
        // The shown photos are more important.
        let (Some(_), Some(shown)) = (review.best.session(), review.other.session()) else {
            return;
        };
        let image = shown.image_ref();
        // Photos of a group mostly come from the same camera.
        let size = [image.width, image.height];
        let next = view.photos.next_undecided(review.shown);
        let next = next.filter(|next| *next != review.shown);
        let after = next.and_then(|next| view.photos.next_undecided(next));
        let after = after.filter(|after| *after != review.shown);
        let candidates = [next, after]
            .into_iter()
            .flatten()
            .filter_map(|(_, index)| match view.large_file(index) {
                LargeFile::Ready(path) => Some(Candidate { path, size }),
                _ => None,
            });
        let candidates: Vec<_> = candidates.collect();
        self.read_ahead_of(ctx, &image.path, &candidates);
    }
}

fn facts(
    item: &Item,
    file: &LargeFile,
    size: Option<u64>,
    side: &Side,
    localization: &Localizer,
) -> Facts {
    let file = match file {
        LargeFile::Ready(path) => Some(path),
        _ => None,
    };
    let session = side
        .session()
        .map(lumenark_services::ImageSession::image_ref);
    // The previous photo is still there while the next one loads.
    let image = session.filter(|image| Some(&image.path) == file);
    Facts::new(
        image,
        &item.candidate.path,
        size,
        localization.text(MessageId::ImportEditsAsImported),
    )
}

/// The first photos to compare of the previous and of the next group.
fn groups_around(all: &[Position], group: usize) -> [Option<Position>; 2] {
    let previous = all.iter().rev().find(|photo| photo.0 < group);
    let previous = previous.and_then(|last| all.iter().find(|photo| photo.0 == last.0));
    let next = all.iter().find(|photo| photo.0 > group);
    [previous.copied(), next.copied()]
}

/// The photos before and after this one, also in other groups.
fn photos_around(all: &[Position], shown: Position) -> [Option<Position>; 2] {
    let position = all.iter().position(|photo| *photo == shown);
    let previous = position.and_then(|position| all.get(position.checked_sub(1)?));
    let next = position.and_then(|position| all.get(position + 1));
    [previous.copied(), next.copied()]
}

/// Render which group it is, and buttons to go to others.
fn ui_top(
    ui: &mut egui::Ui,
    photos: &PhotoList,
    all: &[Position],
    shown: Position,
    localization: &Localizer,
    actions: &mut Actions,
    ui_more: impl FnOnce(&mut egui::Ui),
) {
    ui.horizontal_wrapped(|ui| {
        let button = ui.button(localization.text(MessageId::ImportAllPhotos));
        let help = localization.text(MessageId::ImportBackToAllPhotosHint);
        actions.closes = button.on_hover_text(help).clicked();
        ui.separator();
        let [previous, next] = groups_around(all, shown.0);
        for (name, help, target) in [
            ("⏴", MessageId::ImportGroupPreviousHint, previous),
            ("⏵", MessageId::ImportGroupNextHint, next),
        ] {
            let button = ui.add_enabled(target.is_some(), egui::Button::new(name));
            if button.on_hover_text(localization.text(help)).clicked() {
                actions.next = target;
            }
        }
        let mut groups: Vec<_> = all.iter().map(|photo| photo.0).collect();
        groups.dedup();
        let number = groups.iter().position(|group| *group == shown.0);
        let args = MessageArgs::new()
            .with("number", number.unwrap_or(0) + 1)
            .with("total", groups.len());
        ui.label(localization.format(MessageId::ImportGroupNumber, &args));
        ui.separator();
        let title = ui.strong(photos.group_title(shown.0, localization));
        if photos.is_identical(shown.0) {
            title.on_hover_text(localization.text(MessageId::ImportGroupIdenticalHint));
        }
        ui.separator();
        if groups.iter().all(|group| photos.is_decided(*group)) {
            ui.label(localization.text(MessageId::ImportGroupsAllDecided));
        } else {
            let [kept, skipped, undecided] = photos.group_counts(shown.0);
            let args = MessageArgs::new()
                .with("kept", kept)
                .with("skipped", skipped)
                .with("undecided", undecided);
            ui.weak(localization.format(MessageId::ImportGroupCounts, &args));
        }
        ui.separator();
        ui_more(ui);
    });
}

/// What a button does, and its key.
pub(crate) fn with_key(action: &str, key: &str, localization: &Localizer) -> String {
    let args = MessageArgs::new().with("action", action).with("key", key);
    localization.format(MessageId::ImportGroupWithKey, &args)
}

/// Render what the user can decide.
fn ui_decisions(
    ui: &mut egui::Ui,
    photos: &PhotoList,
    review: &NewReview,
    localization: &Localizer,
    actions: &mut Actions,
) {
    let chosen = photos.new_choice(review.shown);
    let width = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
    ui.horizontal(|ui| {
        for (decision, choice, [name, text], hint, key) in [
            (
                Decision::Skip,
                Some(Choice::Skip),
                [MessageId::ImportGroupSkip, MessageId::ImportGroupSkipText],
                MessageId::ImportGroupSkipHint,
                "X",
            ),
            (
                Decision::Keep,
                Some(Choice::KeepBoth),
                [MessageId::ImportGroupKeep, MessageId::ImportGroupKeepText],
                MessageId::ImportGroupKeepHint,
                "P",
            ),
            (
                Decision::Best,
                None,
                [
                    MessageId::ImportGroupBetter,
                    MessageId::ImportGroupBetterText,
                ],
                MessageId::ImportGroupBetterHint,
                "B",
            ),
        ] {
            let is_chosen = choice.is_some() && chosen == choice;
            let texts = [
                with_key(&localization.text(name), key, localization),
                localization.text(text),
            ];
            let response = ui_choice(ui, width, texts, is_chosen, true);
            if response.on_hover_text(localization.text(hint)).clicked() {
                actions.decision = Some(decision);
            }
        }
    });
    let has_undecided = !photos.undecided(review.shown.0).is_empty();
    ui.horizontal_wrapped(|ui| {
        for (decision, text, hint, key) in [
            (
                Decision::SkipRest,
                MessageId::ImportGroupSkipRest,
                MessageId::ImportGroupSkipRestHint,
                "Enter",
            ),
            (
                Decision::KeepRest,
                MessageId::ImportGroupKeepRest,
                MessageId::ImportGroupKeepRestHint,
                "A",
            ),
        ] {
            let button = egui::Button::new(with_key(&localization.text(text), key, localization));
            let button = ui.add_enabled(has_undecided, button);
            if button.on_hover_text(localization.text(hint)).clicked() {
                actions.decision = Some(decision);
            }
        }
        let button = egui::Button::new(localization.text(MessageId::ImportGroupUndo));
        let button = ui.add_enabled(!review.earlier.is_empty(), button);
        let hint = localization.text(MessageId::ImportGroupUndoHint);
        actions.undoes = button.on_hover_text(hint).clicked();
    });
}

/// Render all photos of the group in a row. Returns the one that the user wants to see.
fn ui_group(
    ui: &mut egui::Ui,
    view: &mut ImportView,
    review: &mut NewReview,
    localization: &Localizer,
) -> Option<Position> {
    let photos = &view.photos;
    let (group, index) = review.shown;
    let best = photos.groups[group].kept;
    let members = photos.members(group);
    let notes = |index| {
        let hint = photos.hint(index);
        hint.map_or_else(Vec::new, |hint| hint_texts(hint, localization))
    };
    let badge = |index| {
        if index == best {
            let text = localization.text(MessageId::ImportGroupBest);
            let cell = StripCell::new(text, Choice::KeepBoth.color(), true);
            return cell.with_notes(notes(index));
        }
        let choice = photos.new_choice((group, index));
        let text = match choice {
            Some(Choice::Skip) => MessageId::ImportGroupSkip,
            Some(_) => MessageId::ImportGroupKeep,
            None => MessageId::ImportGroupUndecided,
        };
        StripCell::new(
            localization.text(text),
            choice.map_or(UNDECIDED, Choice::color),
            choice != Some(Choice::Skip),
        )
        .with_notes(notes(index))
    };
    let scrolls = std::mem::take(&mut review.scrolls);
    let id = "new_review_photos";
    let (clicked, mut shown) = ui_strip(ui, id, photos, &members, index, scrolls, badge);
    shown.push(best);
    view.request_thumbnails(&shown);
    let clicked = clicked.filter(|index| *index != best);
    clicked.map(|index| (group, index))
}

fn read_keys(
    ctx: &egui::Context,
    photos: &PhotoList,
    all: &[Position],
    shown: Position,
    actions: &mut Actions,
) {
    let pressed = |modifiers, key| ctx.input_mut(|i| i.consume_key(modifiers, key));
    if pressed(Modifiers::COMMAND, Key::Z) {
        actions.undoes = true;
        return;
    }
    // The numbers are those of the comparison with the library.
    for (keys, decision) in [
        ([Key::X, Key::Num1], Decision::Skip),
        ([Key::P, Key::Num3], Decision::Keep),
        ([Key::B, Key::B], Decision::Best),
        ([Key::A, Key::Num4], Decision::KeepRest),
        ([Key::Enter, Key::Enter], Decision::SkipRest),
    ] {
        if !keys.into_iter().any(|key| pressed(Modifiers::NONE, key)) {
            continue;
        }
        let is_about_rest = matches!(decision, Decision::KeepRest | Decision::SkipRest);
        if !is_about_rest || !photos.undecided(shown.0).is_empty() {
            actions.decision = Some(decision);
        } else if let Some(next) = photos.next_undecided(shown) {
            actions.next = Some(next);
        } else {
            // Nothing is left to decide.
            actions.closes = decision == Decision::SkipRest;
        }
    }
    let [previous, next] = photos_around(all, shown);
    let [previous_group, next_group] = groups_around(all, shown.0);
    for (key, target) in [
        (Key::ArrowLeft, previous),
        (Key::ArrowRight, next),
        (Key::ArrowUp, previous_group),
        (Key::ArrowDown, next_group),
    ] {
        if pressed(Modifiers::NONE, key) {
            actions.next = target.or(actions.next);
        }
    }
}

#[cfg(test)]
mod tests;
