//! Deciding about similar photos of the Library, side by side. It replaces the grid while it is
//! open. Each decision goes on to the next photo, and nothing changes before the user applies them.

use std::collections::HashSet;
use std::sync::Arc;

use eframe::egui::{self, Align2, Color32, Key, Modifiers, Rect, Sense, Vec2, pos2, vec2};
use lumenark_core::{ImageId, ImageRef};
use lumenark_services::{
    Candidate, FailedFile, FoundSimilar, ImageSession, ImportProgress, Library, PhotoHint,
    ServiceError, SimilarGroup, SystemTrash, can_use_file_of, photo_hints,
};

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::import::duplicates::{
    Choice, FACTS_SPACING, Facts, GAP, LocalizedPlaceholder, STRIP_CELL, Side,
    edits_text_localized, facts_row, file_size, paint_cell, ui_choice, ui_compared_side_localized,
};
use crate::import::group_review::with_key;
use crate::import::ui_files;
use crate::library::face_views::{
    ComparedFaces, FaceViews, hint_texts, paint_hints, title_with_hints,
};
use crate::library::sidebar::{ui_confirm_localized, ui_confirm_with_localized};
use crate::library::similar_photos::SimilarSearch;
use crate::library::view::paint_badge;
use crate::localization::{Localizer, MessageArgs, MessageId};

mod groups;

use groups::{Decisions, Group, Member};

/// The photos of this many groups are compared for hints in advance, with the shown one.
const MEASURED_AHEAD: usize = 4;

/// What the user decides.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Decision {
    Choose(Choice),
    /// The shown photo stays instead. The user still has to decide about the previous one.
    Better,
    /// The same for all photos of the group that the user did not decide about.
    ChooseRest(Choice),
}

/// What the user does in a frame.
#[derive(Default)]
struct Actions {
    decision: Option<Decision>,
    undoes: bool,
    next: Option<(usize, usize)>,
    applies: bool,
    closes: bool,
    /// Search again, with photos that were kept before.
    shows_kept: bool,
}

/// A question that must be answered first.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Question {
    Apply,
    /// Close without applying the decisions.
    Discard,
}

pub(crate) struct SimilarReview {
    groups: Vec<Group>,
    /// The group and the member that are shown.
    shown: (usize, usize),
    kept: Side,
    other: Side,
    /// Zoom and position of both photos.
    shared_view: (f32, Vec2),
    /// Whether the strip must show the photo.
    scrolls: bool,
    question: Option<Question>,
    /// Whether removed photos are moved to the trash as well.
    trashes_files: bool,
    missing: usize,
    failed: Vec<FailedFile>,
    /// How many photos the search left out, because the user kept them before.
    left_out: usize,
    /// The shown photo and its group before each decision, until the decisions are applied.
    earlier: Vec<((usize, usize), Group)>,
    /// Whether the hints are about faces, too.
    finds_faces: bool,
    /// Compares the photos of a group for hints.
    measuring: Option<Measuring>,
}

struct Measuring {
    photos: Vec<ImageId>,
    progress: Arc<ImportProgress>,
    hints: Background<Option<Vec<PhotoHint>>>,
}

impl Drop for Measuring {
    fn drop(&mut self) {
        self.progress.cancel();
    }
}

impl SimilarReview {
    /// `None` if nothing was found.
    pub fn new(found: SimilarSearch) -> Option<Self> {
        let FoundSimilar { groups, kept } = found.found?;
        let groups = groups.into_iter().map(|SimilarGroup { photos }| {
            let members = photos.into_iter().map(|photo| Member {
                id: photo.id,
                has_same_content: photo.has_same_content,
                was_kept: photo.was_kept,
                choice: None,
                hint: PhotoHint::default(),
            });
            Group {
                members: members.collect(),
                kept: 0,
                is_measured: false,
                is_touched: false,
            }
        });
        let mut groups: Vec<_> = groups.filter(|group| group.members.len() > 1).collect();
        if groups.is_empty() {
            return None;
        }
        if let Some(hints) = found.first_hints
            && hints.len() == groups[0].members.len()
        {
            groups[0].set_hints(hints, true);
        }
        let first = groups[0].first();
        Some(Self {
            groups,
            shown: (0, first),
            kept: Side::new(),
            other: Side::new(),
            shared_view: (1.0, Vec2::ZERO),
            scrolls: true,
            question: None,
            trashes_files: false,
            missing: found.hashes.missing,
            failed: found.hashes.failed,
            left_out: kept,
            earlier: Vec::new(),
            finds_faces: found.finds_faces,
            measuring: None,
        })
    }

    fn group(&self) -> &Group {
        &self.groups[self.shown.0]
    }

    fn kept_id(&self) -> ImageId {
        self.group().members[self.group().kept].id
    }

    fn other_id(&self) -> ImageId {
        self.group().members[self.shown.1].id
    }

    fn show(&mut self, shown: (usize, usize)) {
        let is_other_group = self.shown.0 != shown.0;
        (self.shown, self.scrolls) = (shown, true);
        // The same part of all photos of a group is interesting, like a face.
        if is_other_group {
            self.reset_view();
        }
    }

    fn reset_view(&mut self) {
        self.shared_view = (1.0, Vec2::ZERO);
        self.kept.canvas.reset_view();
        self.other.canvas.reset_view();
    }

    /// The photo after or before the shown one, which can be in another group.
    fn neighbor(&self, is_next: bool) -> Option<(usize, usize)> {
        let (group, member) = self.shown;
        if let Some(member) = self.groups[group].neighbor(member, is_next) {
            return Some((group, member));
        }
        if is_next {
            let next = self.groups.get(group + 1)?;
            Some((group + 1, next.first()))
        } else {
            let previous = group.checked_sub(1)?;
            Some((previous, self.groups[previous].last()))
        }
    }

    /// Those of the photo that stays, and of the other one.
    fn shown_hints(&self) -> [PhotoHint; 2] {
        let members = [self.group().kept, self.shown.1];
        members.map(|member| self.group().members[member].hint.clone())
    }

    fn can_replace(&self, library: &Library) -> bool {
        let photos = [self.kept_id(), self.other_id()].map(|id| library.image(id));
        matches!(photos, [Some(kept), Some(other)] if can_use_file_of(kept, other))
    }

    /// The next photo to decide about, first in the same group, and then in the following ones.
    fn next_open(&self, (group, member): (usize, usize)) -> Option<(usize, usize)> {
        let open: Vec<_> = self.groups[group].open().collect();
        let following = open.iter().find(|other| **other > member);
        let before = open.iter().find(|other| **other < member);
        if let Some(next) = following.or(before) {
            return Some((group, *next));
        }
        let count = self.groups.len();
        let mut others = (1..count).map(|step| (group + step) % count);
        others.find_map(|group| Some((group, self.groups[group].open().next()?)))
    }

    /// The previous and the next group.
    fn groups_around(&self) -> [Option<(usize, usize)>; 2] {
        let start = |group: usize| Some((group, self.groups.get(group)?.first()));
        let group = self.shown.0;
        [group.checked_sub(1).and_then(start), start(group + 1)]
    }

    /// Follow a decision, and go on to the next photo without one.
    fn decide(&mut self, decision: Decision) {
        let shown = self.shown;
        let group = &mut self.groups[shown.0];
        self.earlier.push((shown, group.clone()));
        group.is_touched = true;
        let mut stays = shown;
        match decision {
            Decision::Choose(choice) => {
                if !group.choose(shown.1, choice) {
                    // The user took it back, and decides again.
                    return;
                }
            }
            Decision::ChooseRest(choice) => group.choose_rest(choice),
            Decision::Better => {
                stays.1 = group.kept;
                group.replace_kept(shown.1);
                // It is loaded already.
                std::mem::swap(&mut self.kept, &mut self.other);
            }
        }
        self.show(self.next_open(shown).unwrap_or(stays));
    }

    fn undo(&mut self) {
        if let Some((shown, mut group)) = self.earlier.pop() {
            let current = &self.groups[shown.0];
            if group.kept != current.kept {
                std::mem::swap(&mut self.kept, &mut self.other);
            }
            // It can be known only since the decision.
            group.is_measured = current.is_measured;
            for (member, current) in group.members.iter_mut().zip(&current.members) {
                member.hint.clone_from(&current.hint);
            }
            self.groups[shown.0] = group;
            self.show(shown);
        }
    }

    fn decisions(&self) -> Decisions {
        let mut decisions = Decisions::default();
        for group in &self.groups {
            let kept = group.members[group.kept].id;
            for member in &group.members {
                match member.choice {
                    Some(Choice::Skip) => decisions.removed.push(member.id),
                    Some(Choice::Replace) => decisions.replaced.push((kept, member.id)),
                    Some(Choice::KeepBoth) | None => {}
                }
            }
            decisions.kept.extend(group.kept_group());
        }
        decisions
    }

    /// Leave out photos that are not in the library any more. Returns whether there is anything
    /// left to decide.
    fn forget_removed(&mut self, exists: impl Fn(ImageId) -> bool) -> bool {
        // Groups have other numbers now.
        self.earlier.clear();
        let shown = self.shown.0;
        let mut next = 0;
        let mut index = 0;
        self.groups.retain_mut(|group| {
            let kept = group.members[group.kept].id;
            let count = group.members.len();
            group.members.retain(|member| exists(member.id));
            if group.members.len() < count {
                group.forget_hints();
            }
            let position = group.members.iter().position(|member| member.id == kept);
            match position {
                Some(position) => group.kept = position,
                None => group.keep(0),
            }
            let stays = group.members.len() > 1;
            next += usize::from(stays && index < shown);
            index += 1;
            stays
        });
        if self.groups.is_empty() {
            return false;
        }
        let group = next.min(self.groups.len() - 1);
        self.show((group, self.groups[group].first()));
        self.reset_view();
        true
    }

    /// Finish the decisions after they were applied. Returns the photos that nothing is left to decide
    /// about, because they stay.
    fn forget_kept(&mut self) -> HashSet<ImageId> {
        self.earlier.clear();
        let mut done = HashSet::new();
        for group in &mut self.groups {
            if let Some(kept) = group.kept_group() {
                done.extend(kept.photos.into_iter().skip(1).chain(kept.earlier));
            }
            for member in &mut group.members {
                // The photo that stays has the other file now.
                if member.choice == Some(Choice::Replace) {
                    member.choice = None;
                }
            }
        }
        done
    }

    /// Start again with the hints if the user wants others.
    fn set_finds_faces(&mut self, finds_faces: bool) {
        if self.finds_faces != finds_faces {
            self.finds_faces = finds_faces;
            self.measuring = None;
            self.groups.iter_mut().for_each(Group::forget_hints);
        }
    }

    /// The next group without hints, near the shown one.
    fn next_unmeasured(&self) -> Option<&Group> {
        let groups = self.groups.iter().skip(self.shown.0).take(MEASURED_AHEAD);
        groups.into_iter().find(|group| !group.is_measured)
    }

    /// Use the result for a group. The shown one keeps the photo that stays, because the next key of the
    /// user is about what they see.
    fn set_hints(&mut self, photos: &[ImageId], hints: Vec<PhotoHint>) {
        let shown = self.shown.0;
        let mut groups = self.groups.iter_mut().enumerate();
        // Photos can be gone meanwhile.
        let found = groups.find(|(_, group)| group.members.iter().map(|m| &m.id).eq(photos));
        if let Some((index, group)) = found {
            group.set_hints(hints, index != shown);
        }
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

    /// Ask to close it, or do that if no decision is lost. Returns whether it can be closed.
    fn may_close(&mut self) -> bool {
        let has_decisions = self.decisions().len() > 0;
        if has_decisions {
            self.question = Some(Question::Discard);
        }
        !has_decisions
    }
}

/// The choices in the order of their buttons and number keys, with their letters.
const CHOICES: [(Choice, Key); 3] = [
    (Choice::Skip, Key::X),
    (Choice::Replace, Key::R),
    (Choice::KeepBoth, Key::P),
];

/// The stable app-side key of a choice for the select messages.
const fn choice_key(choice: Choice) -> &'static str {
    match choice {
        Choice::Skip => "skip",
        Choice::Replace => "replace",
        Choice::KeepBoth => "keep-both",
    }
}

/// The arguments of the applied and question texts of the decisions. The sep-*
/// arguments say whether a previous part exists, so the message adds the
/// separator only then.
fn decision_args(decisions: &Decisions) -> MessageArgs<'static> {
    let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
    let yes_no = |yes: bool| if yes { "yes" } else { "no" };
    let replaced = decisions.replaced.len();
    let removed = decisions.removed.len();
    let kept = decisions.kept_count();
    MessageArgs::new()
        .with("replaced-kind", kind(replaced))
        .with("replaced", replaced)
        .with("removed-kind", kind(removed))
        .with("removed", removed)
        .with("sep-removed", yes_no(replaced > 0))
        .with("kept-kind", kind(kept))
        .with("kept", kept)
        .with("sep-kept", yes_no(replaced > 0 || removed > 0))
}

impl LumenarkApp {
    pub(crate) fn handle_similar_shortcuts(&mut self, ctx: &egui::Context) {
        let Some(review) = &mut self.similar.review else {
            return;
        };
        // The dialogs have their own keys.
        if review.question.is_some() || !self.library.trash_failures.is_empty() {
            return;
        }
        self.face_views
            .read_keys(ctx, review.shown_hints().each_ref());
        let actions = read_keys(ctx, review);
        self.follow_similar(ctx, actions);
    }

    /// Do what the user wants.
    fn follow_similar(&mut self, ctx: &egui::Context, actions: Actions) {
        let Some(review) = &mut self.similar.review else {
            return;
        };
        if actions.closes {
            if review.may_close() {
                self.close_similar();
            }
        } else if actions.shows_kept {
            self.close_similar();
            self.find_similar(ctx, true);
        } else if actions.undoes {
            review.undo();
        } else if let Some(decision) = actions.decision {
            let is_possible = decision != Decision::Choose(Choice::Replace)
                || review.can_replace(&self.library.library);
            if is_possible {
                review.decide(decision);
            }
        } else if actions.applies {
            review.question = Some(Question::Apply);
        } else if let Some(next) = actions.next.filter(|next| *next != review.shown) {
            review.show(next);
        }
    }

    fn close_similar(&mut self) {
        self.similar.review = None;
        self.preview_before.invalidate();
        self.compare_preview.invalidate();
        self.face_views.invalidate();
        self.next_photos.clear();
    }

    /// Render the comparison instead of the Library.
    pub(crate) fn ui_similar_review(&mut self, ui: &mut egui::Ui) {
        let Some(mut review) = self.similar.review.take() else {
            return;
        };
        // Photos can be removed while another module is open.
        let library = &self.library.library;
        let is_known = |id| library.image(id).is_some();
        let is_complete = is_known(review.kept_id()) && is_known(review.other_id());
        if !is_complete && !review.forget_removed(is_known) {
            return self.close_similar();
        }

        self.measure_similar(ui.ctx(), &mut review);

        let mut actions = Actions::default();
        let localization = self.localization.clone();
        egui::Panel::top("similar_top").show(ui, |ui| {
            ui.add_space(4.0);
            ui_top(
                ui,
                &review,
                &mut self.face_views,
                &localization,
                &mut actions,
            );
            ui.add_space(4.0);
        });
        egui::Panel::bottom("similar_bottom").show(ui, |ui| {
            ui.add_space(6.0);
            let can_replace = review.can_replace(&self.library.library);
            ui_choices(ui, &review, can_replace, &localization, &mut actions);
            ui_actions(ui, &review, &localization, &mut actions);
            ui.add_space(6.0);
            let clicked = self.ui_group(ui, &mut review);
            actions.next = clicked.or(actions.next);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().show(ui, |ui| self.ui_similar_photos(ui, &mut review));

        let question = review.question;
        self.similar.review = Some(review);
        if let Some(question) = question {
            self.ui_similar_question(ui.ctx(), question);
        } else {
            self.follow_similar(ui.ctx(), actions);
        }
    }

    /// Render all photos of the group in a row. Returns the one that was clicked.
    fn ui_group(
        &mut self,
        ui: &mut egui::Ui,
        review: &mut SimilarReview,
    ) -> Option<(usize, usize)> {
        let localization = self.localization.clone();
        let step = STRIP_CELL.x + GAP;
        let (shown_group, shown_member) = review.shown;
        let scrolls = std::mem::take(&mut review.scrolls);
        let group = review.group();
        let mut visible = vec![review.kept_id(), review.other_id()];
        let mut clicked = None;
        egui::ScrollArea::horizontal()
            .id_salt("similar_group")
            .auto_shrink([false, true])
            .show_viewport(ui, |ui, viewport| {
                ui.set_width(group.members.len() as f32 * step);
                ui.set_height(STRIP_CELL.y);
                let origin = ui.max_rect().min;
                let first = (viewport.left() / step).max(0.0) as usize;
                let last = ((viewport.right() / step).ceil() as usize).min(group.members.len());
                let cell = |position: usize| {
                    let start = origin + vec2(position as f32 * step, 0.0);
                    Rect::from_min_size(start, STRIP_CELL)
                };
                if scrolls {
                    ui.scroll_to_rect(cell(shown_member), Some(egui::Align::Center));
                }
                for (position, member) in group.members.iter().enumerate().take(last).skip(first) {
                    visible.push(member.id);
                    let rect = cell(position);
                    let (is_kept, is_shown) = (position == group.kept, position == shown_member);
                    let response = ui.interact(rect, ui.scope_id().with(position), Sense::click());
                    let image = self.library.library.image(member.id);
                    let file = image.map_or("", |image| image.filename.as_str());
                    response.widget_info(|| {
                        let kind = egui::Role::RadioButton;
                        egui::WidgetInfo::selected(kind, true, is_shown, file)
                    });
                    let texture = self.library.thumbnails.get(member.id);
                    let is_bright = member.choice != Some(Choice::Skip);
                    paint_cell(ui, rect, texture, is_shown, is_bright);
                    let (text, color) = if is_kept {
                        (
                            localization.text(MessageId::LibrarySimilarStays),
                            Color32::WHITE,
                        )
                    } else {
                        member.badge(&localization)
                    };
                    let corner = rect.left_bottom() + vec2(4.0, -4.0);
                    let painter = ui.painter_at(rect);
                    paint_badge(&painter, corner, Align2::LEFT_BOTTOM, &text, color);
                    let mut response = response.on_hover_text(file);
                    let hints = hint_texts(&member.hint, &localization);
                    paint_hints(&painter, rect, &hints);
                    for hint in hints {
                        response = response.on_hover_text(hint.help);
                    }
                    if response.clicked() && !is_kept {
                        clicked = Some((shown_group, position));
                    }
                }
            });
        self.request_thumbnails(ui.ctx(), &visible);
        clicked
    }

    /// Render the photo that stays next to another one of the group.
    fn ui_similar_photos(&mut self, ui: &mut egui::Ui, review: &mut SimilarReview) {
        let localization = self.localization.clone();
        let ids = [review.kept_id(), review.other_id()];
        let images = ids.map(|id| self.library.library.image(id).cloned());
        let [Some(kept), Some(other)] = images else {
            return;
        };
        for (side, image) in [(&mut review.kept, &kept), (&mut review.other, &other)] {
            // Another program plays videos.
            if !image.format.is_video() {
                let source = (image.path.clone(), Some(image.id));
                // Reading it twice would take longer.
                if self.next_photos.is_reading(&source.0) {
                    side.forget_others(&source);
                    continue;
                }
                let start = |path| Background::start(ui.ctx(), self.loading_work(path));
                side.load_localized(&source, self.catalog.as_ref(), start, &localization);
            }
        }
        self.read_similar_ahead(ui.ctx(), review);
        let hints = review.shown_hints();
        let hints = hints.each_ref();

        let area = ui.available_rect_before_wrap();
        let middle = area.center().x;
        let left = Rect::from_min_max(area.min, pos2(middle - GAP, area.bottom()));
        let right = Rect::from_min_max(pos2(middle + GAP, area.top()), area.max);
        let facts_height = 6.0 * (facts_row(ui) + FACTS_SPACING) + GAP;
        let height = (area.height() - facts_height).max(80.0);
        let facts = [
            similar_facts(&kept, &review.kept, &localization),
            similar_facts(&other, &review.other, &localization),
        ];
        let sides = [
            (left, &kept, &mut review.kept, &mut self.preview_before),
            (right, &other, &mut review.other, &mut self.compare_preview),
        ];
        for (index, (area, image, side, preview)) in sides.into_iter().enumerate() {
            let title = localization.text(if index == 0 {
                MessageId::LibrarySimilarStays
            } else {
                MessageId::LibrarySimilarSimilar
            });
            let title = title_with_hints(title, hints[index], &localization);
            let note = localization.text(MessageId::LibrarySimilarVideo);
            let placeholder = LocalizedPlaceholder {
                id: ["Stays", "Similar"][index],
                title,
                texture: self.library.thumbnails.get(image.id),
                note,
            };
            let photo = Rect::from_min_size(area.min, vec2(area.width(), height));
            let compared = ComparedFaces {
                side,
                path: &image.path,
                hint: hints[index],
                title: &placeholder.title,
            };
            let can_show_faces = compared.session().is_some();
            let [whole, faces] = self.face_views.divide(photo, hints, can_show_faces);
            if let Some(faces) = faces {
                let renderer = &self.renderer;
                (self.face_views).ui(ui, faces, index, &compared, hints, renderer, &localization);
            }
            if let Some(whole) = whole {
                ui_compared_side_localized(
                    ui,
                    whole,
                    side,
                    preview,
                    &self.renderer,
                    &placeholder,
                    &localization,
                );
            }
            let below = area.with_min_y(photo.bottom() + GAP);
            ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| {
                let id = ["kept_facts", "similar_facts"][index];
                facts[index].ui_localized(ui, id, &facts[1 - index], &localization);
            });
        }
        review.synchronize();
    }

    /// Compare the photos for hints in the background, one group after the other.
    fn measure_similar(&self, ctx: &egui::Context, review: &mut SimilarReview) {
        review.set_finds_faces(self.settings.import.finds_faces);
        if let Some(measuring) = &review.measuring {
            // Files that are read cannot be moved to the trash.
            if review.question.is_some() {
                measuring.progress.cancel();
            }
            let Some(result) = measuring.hints.result() else {
                return;
            };
            let photos = measuring.photos.clone();
            let is_cancelled = measuring.progress.is_cancelled();
            review.measuring = None;
            if is_cancelled {
                return;
            }
            let hints = result.unwrap_or_else(|e| {
                tracing::warn!(error = %e, "Failed to compare similar photos");
                None
            });
            // It is not tried again if it failed.
            review.set_hints(&photos, hints.unwrap_or_default());
        }
        if review.question.is_some() {
            return;
        }
        let Some(group) = review.next_unmeasured() else {
            return;
        };
        let ids: Vec<_> = group.members.iter().map(|member| member.id).collect();
        let library = &self.library.library;
        let photos = ids.iter().filter_map(|id| library.image(*id)).cloned();
        let photos: Vec<_> = photos.collect();
        if photos.len() < ids.len() {
            // They are left out when the user gets there.
            return;
        }
        let progress = Arc::new(ImportProgress::default());
        let of = Arc::clone(&progress);
        let finds_faces = review.finds_faces;
        let work = move || Ok::<_, ServiceError>(photo_hints(&photos, finds_faces, &of));
        review.measuring = Some(Measuring {
            photos: ids,
            progress,
            hints: Background::start(ctx, work),
        });
    }

    /// Read the photos that come next while the user looks at these ones.
    fn read_similar_ahead(&mut self, ctx: &egui::Context, review: &SimilarReview) {
        // Files that are read cannot be moved to the trash.
        if review.question.is_some() {
            return;
        }
        let library = &self.library.library;
        let is_ready = |id, side: &Side| {
            side.session().is_some()
                || library
                    .image(id)
                    .is_some_and(|image| image.format.is_video())
        };
        // The shown photos are more important.
        if !is_ready(review.kept_id(), &review.kept) || !is_ready(review.other_id(), &review.other)
        {
            return;
        }
        let Some(shown) = library.image(review.other_id()) else {
            return;
        };
        let next = review.next_open(review.shown);
        let after = next.and_then(|next| review.next_open(next));
        let candidates = [next, after].into_iter().flatten();
        let candidates = candidates
            .filter(|next| *next != review.shown)
            .filter_map(|(group, member)| library.image(review.groups[group].members[member].id))
            .filter(|image| !image.format.is_video())
            .map(|image| Candidate {
                path: image.path.clone(),
                size: [image.width, image.height],
            });
        let candidates: Vec<_> = candidates.collect();
        let open = shown.path.clone();
        self.read_ahead_of(ctx, &open, &candidates);
    }

    fn ui_similar_question(&mut self, ctx: &egui::Context, question: Question) {
        let localization = self.localization.clone();
        let Some(review) = &mut self.similar.review else {
            return;
        };
        let decisions = review.decisions();
        let args = MessageArgs::new().with("count", decisions.len());
        if question == Question::Discard {
            let title = localization.format(MessageId::LibrarySimilarCloseQuestion, &args);
            let text = localization.text(MessageId::LibrarySimilarCloseText);
            let accept = localization.text(MessageId::ActionClose);
            let Some(is_confirmed) =
                ui_confirm_localized(ctx, &localization, &title, &text, &accept)
            else {
                return;
            };
            review.question = None;
            if is_confirmed {
                self.close_similar();
            }
            return;
        }

        if !decisions.has_changes() {
            review.question = None;
            return self.apply_similar(&decisions, false);
        }
        let title = localization.format(MessageId::LibrarySimilarApplyQuestion, &args);
        let text = {
            let args = decision_args(&decisions);
            localization.format(MessageId::LibrarySimilarQuestionText, &args)
        };
        let accept = localization.text(MessageId::ActionApply);
        let trashes_files = &mut review.trashes_files;
        let answer = ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
            if decisions.removed.is_empty() {
                ui.label(localization.text(MessageId::LibrarySimilarUndoHint));
                return;
            }
            ui.add_space(4.0);
            ui.radio_value(
                trashes_files,
                false,
                localization.text(MessageId::LibrarySimilarKeepFiles),
            )
            .on_hover_text(localization.text(MessageId::LibrarySimilarUndoHoverHint));
            ui.radio_value(
                trashes_files,
                true,
                localization.text(MessageId::LibrarySimilarTrashFiles),
            );
            if *trashes_files {
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    localization.text(MessageId::LibrarySimilarTrashWarning),
                );
            } else {
                ui.weak(localization.text(MessageId::LibrarySimilarUndoHint));
            }
        });
        let Some(is_confirmed) = answer else {
            return;
        };
        review.question = None;
        let trashes_files = review.trashes_files && !decisions.removed.is_empty();
        if is_confirmed {
            self.apply_similar(&decisions, trashes_files);
        }
    }

    fn apply_similar(&mut self, decisions: &Decisions, trashes_files: bool) {
        let is_reading = (self.similar.review.as_ref()).is_some_and(|review| {
            review.kept.is_loading() || review.other.is_loading() || review.measuring.is_some()
        });
        if trashes_files && is_reading {
            return self.show_message(MessageId::StatusSimilarWaitLoaded, &MessageArgs::new());
        }
        if trashes_files && !self.may_trash_files() {
            return;
        }
        if let Err(e) = self.save_edits() {
            return self.show_service_error(MessageId::ErrorSimilarSaveEdits, &e);
        }

        let Decisions {
            replaced,
            removed,
            kept: kept_groups,
        } = decisions;
        let kept: Vec<_> = replaced.iter().map(|(kept, _)| *kept).collect();
        let kept = self.library.library.with_copies(&kept);
        let only_removed: &[ImageId] = if trashes_files { &[] } else { removed };
        if !replaced.is_empty() || !only_removed.is_empty() || !kept_groups.is_empty() {
            let result = self.change_library(|library, catalog| {
                library.resolve_similar(catalog, replaced, only_removed, kept_groups)
            });
            // An error is visible already, and nothing changed.
            let Some(gone) = result else { return };
            self.forget_removed_photos(&gone);
            self.reload_changed_files(&kept);
            let args = decision_args(decisions);
            self.show_message(MessageId::StatusSimilarApplied, &args);
        }
        if trashes_files {
            let ids = self.library.library.with_copies(removed);
            let result = self.change_library(|library, catalog| {
                library.move_photos_to_trash(catalog, &ids, &SystemTrash)
            });
            if let Some(report) = result {
                self.finish_trash(report);
            }
        }

        let library = &self.library.library;
        if let Some(review) = &mut self.similar.review {
            // Failed removals can be tried again.
            let done = review.forget_kept();
            if !review.forget_removed(|id| library.image(id).is_some() && !done.contains(&id)) {
                self.close_similar();
            }
        }
    }
}

fn similar_facts(image: &ImageRef, side: &Side, localization: &Localizer) -> Facts {
    let session = side.session().filter(|s| s.image_ref().id == image.id);
    let edits = session.map(|session| {
        let is_edited = !ImageSession::graph(session).is_unedited();
        edits_text_localized(image, is_edited, localization)
    });
    let size = file_size(&image.path);
    Facts::new(Some(image), &image.path, size, edits.unwrap_or_default())
}

/// Render the choices for the shown photo.
fn ui_choices(
    ui: &mut egui::Ui,
    review: &SimilarReview,
    can_replace: bool,
    localization: &Localizer,
    actions: &mut Actions,
) {
    let chosen = review.group().members[review.shown.1].choice;
    let width = (ui.available_width() - 3.0 * ui.spacing().item_spacing.x) / 4.0;
    ui.horizontal(|ui| {
        for (number, (choice, key)) in (1..).zip(CHOICES) {
            let args = MessageArgs::new().with("choice", choice_key(choice));
            let text = |id| localization.format(id, &args);
            let hint_args = MessageArgs::new()
                .with("choice", choice_key(choice))
                .with("number", i64::from(number));
            let hint = localization.format(MessageId::LibrarySimilarChoiceKeyHint, &hint_args);
            let is_enabled = choice != Choice::Replace || can_replace;
            let name = with_key(
                &text(MessageId::LibrarySimilarChoiceName),
                key.name(),
                localization,
            );
            let texts = [name, text(MessageId::LibrarySimilarChoiceDescription)];
            let response = ui_choice(ui, width, texts, Some(choice) == chosen, is_enabled)
                .on_hover_text(hint)
                .on_disabled_hover_text(
                    localization.text(MessageId::LibrarySimilarChoiceDisabledHint),
                );
            if response.clicked() {
                actions.decision = Some(Decision::Choose(choice));
            }
        }
        let name = localization.text(MessageId::ImportGroupBetter);
        let texts = [
            with_key(&name, "B", localization),
            localization.text(MessageId::ImportGroupBetterText),
        ];
        let response = ui_choice(ui, width, texts, false, true);
        let hint = localization.text(MessageId::LibrarySimilarBetterHint);
        if response.on_hover_text(hint).clicked() {
            actions.decision = Some(Decision::Better);
        }
    });
}

/// Render the buttons for the rest of the group, and the one to apply all choices.
fn ui_actions(
    ui: &mut egui::Ui,
    review: &SimilarReview,
    localization: &Localizer,
    actions: &mut Actions,
) {
    let has_open = review.group().open().next().is_some();
    ui.horizontal(|ui| {
        for (choice, text, hint, key) in [
            (
                Choice::Skip,
                MessageId::LibrarySimilarRemoveRest,
                MessageId::LibrarySimilarRemoveRestHint,
                "Enter",
            ),
            (
                Choice::KeepBoth,
                MessageId::ImportGroupKeepRest,
                MessageId::ImportGroupKeepRestHint,
                "A",
            ),
        ] {
            let text = with_key(&localization.text(text), key, localization);
            let button = ui.add_enabled(has_open, egui::Button::new(text));
            if button.on_hover_text(localization.text(hint)).clicked() {
                actions.decision = Some(Decision::ChooseRest(choice));
            }
        }
        let button = egui::Button::new(localization.text(MessageId::ImportGroupUndo));
        let button = ui.add_enabled(!review.earlier.is_empty(), button);
        let hint = localization.text(MessageId::ImportGroupUndoHint);
        actions.undoes = button.on_hover_text(hint).clicked();

        let decisions = review.decisions();
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            // Keeping photos needs no confirmation.
            let text = if decisions.has_changes() {
                MessageId::LibrarySimilarApplyConfirm
            } else {
                MessageId::LibrarySimilarApply
            };
            let button = egui::Button::new(localization.text(text));
            let button = ui.add_enabled(decisions.len() > 0, button);
            let hint = localization.text(MessageId::LibrarySimilarApplyDisabledHint);
            actions.applies = button.on_disabled_hover_text(hint).clicked();
            let args = MessageArgs::new()
                .with("removed", decisions.removed.len())
                .with("replaced", decisions.replaced.len())
                .with("kept", decisions.kept_count());
            ui.weak(localization.format(MessageId::LibrarySimilarDecisionsSummary, &args));
        });
    });
}

fn read_keys(ctx: &egui::Context, review: &SimilarReview) -> Actions {
    let mut actions = Actions::default();
    let pressed = |modifiers, key| ctx.input_mut(|i| i.consume_key(modifiers, key));
    if pressed(Modifiers::NONE, Key::Escape) {
        actions.closes = true;
        return actions;
    }
    if pressed(Modifiers::COMMAND, Key::Z) {
        actions.undoes = true;
        return actions;
    }
    let numbers = [Key::Num1, Key::Num2, Key::Num3];
    for ((choice, key), number) in CHOICES.into_iter().zip(numbers) {
        if pressed(Modifiers::NONE, key) || pressed(Modifiers::NONE, number) {
            actions.decision = Some(Decision::Choose(choice));
        }
    }
    if pressed(Modifiers::NONE, Key::B) {
        actions.decision = Some(Decision::Better);
    }
    // Enter also presses a button that was chosen with the Tab key.
    let is_enter = !ctx.egui_wants_keyboard_input() && pressed(Modifiers::NONE, Key::Enter);
    let is_kept = pressed(Modifiers::NONE, Key::A) || pressed(Modifiers::NONE, Key::Num4);
    if is_enter || is_kept {
        let choice = if is_enter {
            Choice::Skip
        } else {
            Choice::KeepBoth
        };
        if review.group().open().next().is_some() {
            actions.decision = Some(Decision::ChooseRest(choice));
        } else {
            actions.next = review.next_open(review.shown);
            // Nothing is left to decide. Changes are only made after a question.
            actions.applies = is_enter && actions.next.is_none() && review.decisions().len() > 0;
        }
    }
    let [previous_group, next_group] = review.groups_around();
    for (key, target) in [
        (Key::ArrowLeft, review.neighbor(false)),
        (Key::ArrowRight, review.neighbor(true)),
        (Key::ArrowUp, previous_group),
        (Key::ArrowDown, next_group),
    ] {
        if pressed(Modifiers::NONE, key) {
            actions.next = target.or(actions.next);
        }
    }
    actions
}

/// Render where the user is, and buttons to go to other groups.
fn ui_top(
    ui: &mut egui::Ui,
    review: &SimilarReview,
    faces: &mut FaceViews,
    localization: &Localizer,
    actions: &mut Actions,
) {
    ui.horizontal_wrapped(|ui| {
        let help = localization.text(MessageId::LibrarySimilarAllPhotosHint);
        actions.closes = ui
            .button(localization.text(MessageId::LibrarySimilarAllPhotos))
            .on_hover_text(help)
            .clicked();
        ui.separator();
        let [previous, next] = review.groups_around();
        for (name, help, target) in [
            ("⏴", MessageId::ImportGroupPreviousHint, previous),
            ("⏵", MessageId::ImportGroupNextHint, next),
        ] {
            let button = ui.add_enabled(target.is_some(), egui::Button::new(name));
            if button.on_hover_text(localization.text(help)).clicked() {
                actions.next = target;
            }
        }
        let (group, member) = review.shown;
        let members = &review.group().members;
        let args = MessageArgs::new()
            .with("group", group + 1)
            .with("groups", review.groups.len())
            .with("count", members.len());
        ui.label(localization.format(MessageId::LibrarySimilarGroupOf, &args));
        ui.separator();
        // Files with the same content are next to each other, but there can be several contents.
        let is_same =
            members[member].has_same_content && members.iter().all(|m| m.has_same_content);
        let text = if is_same && members.len() == 2 {
            localization.text(MessageId::LibrarySimilarIdentical)
        } else {
            localization.text(MessageId::LibrarySimilarLookAlike)
        };
        ui.strong(text);
        ui.separator();
        if review.next_open(review.shown).is_none() {
            ui.label(localization.text(MessageId::ImportGroupsAllDecided));
        } else {
            let args = MessageArgs::new().with("count", review.group().open().count());
            ui.weak(localization.format(MessageId::LibrarySimilarUndecidedCount, &args));
        }
        ui.separator();
        faces.ui_button(ui, review.shown_hints().each_ref(), localization);
        if !review.group().is_measured {
            ui.weak(localization.text(if review.finds_faces {
                MessageId::FacesMeasuring
            } else {
                MessageId::LibrarySimilarMeasuring
            }));
        }
        if review.left_out > 0 {
            let args = MessageArgs::new().with("count", review.left_out);
            let text = localization.format(MessageId::LibrarySimilarShowKeptButton, &args);
            let hint = localization.text(MessageId::LibrarySimilarShowKeptHint);
            let has_choices = review.decisions().len() > 0;
            actions.shows_kept = ui
                .add_enabled(!has_choices, egui::Button::new(text))
                .on_hover_text(hint)
                .on_disabled_hover_text(localization.text(MessageId::LibrarySimilarApplyFirst))
                .clicked();
        }
        let left_out = review.missing + review.failed.len();
        if left_out > 0 {
            let args = MessageArgs::new().with("count", left_out);
            let text = localization.format(MessageId::LibrarySimilarNotCompared, &args);
            ui.colored_label(ui.visuals().warn_fg_color, text)
                .on_hover_ui(|ui| {
                    if review.missing > 0 {
                        let args = MessageArgs::new().with("count", review.missing);
                        ui.label(localization.format(MessageId::LibrarySimilarMissingFiles, &args));
                    }
                    let title = localization.text(MessageId::LibrarySimilarNotRead);
                    ui_files(ui, &title, &review.failed, localization);
                });
        }
    });
}

#[cfg(test)]
mod tests;
