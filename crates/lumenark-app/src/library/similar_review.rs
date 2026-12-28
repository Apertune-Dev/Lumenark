//! Deciding about similar photos of the Library, side by side. It replaces the grid while it is
//! open. Nothing changes before the user applies the decisions.

use std::collections::HashSet;

use eframe::egui::{self, Align2, Color32, Rect, Sense, Vec2, pos2, vec2};
use lumenark_catalog::KeptGroup;
use lumenark_core::{ImageId, ImageRef};
use lumenark_services::{
    FailedFile, FoundSimilar, ImageSession, Library, SimilarGroup, SystemTrash, can_use_file_of,
};

use crate::app::LumenarkApp;
use crate::background::Background;
use crate::import::duplicates::{
    Choice, FACTS_SPACING, Facts, GAP, LocalizedPlaceholder, STRIP_CELL, Side,
    edits_text_localized, facts_row, file_size, paint_cell, ui_choice, ui_compared_side_localized,
};
use crate::import::ui_files;
use crate::library::sidebar::{ui_confirm_localized, ui_confirm_with_localized};
use crate::library::similar_photos::SimilarSearch;
use crate::library::view::paint_badge;
use crate::localization::{Localizer, MessageArgs, MessageId};

/// A photo of a group.
struct Member {
    id: ImageId,
    has_same_content: bool,
    /// Whether the user kept it next to another photo of the group before.
    was_kept: bool,
    /// What happens to it. `None` before the user decides, and always for the photo that stays.
    choice: Option<Choice>,
}

impl Member {
    /// Whether nobody decided about it so far.
    fn is_open(&self) -> bool {
        self.choice.is_none() && !self.was_kept
    }

    fn badge(&self, localization: &Localizer) -> (String, Color32) {
        match self.choice {
            Some(choice) => {
                let args = MessageArgs::new().with("choice", choice_key(choice));
                (
                    localization.format(MessageId::LibrarySimilarChoiceName, &args),
                    choice.color(),
                )
            }
            None if self.was_kept => (
                localization.text(MessageId::LibrarySimilarKeptBefore),
                Color32::from_gray(190),
            ),
            None => (
                localization.text(MessageId::LibrarySimilarUndecided),
                Color32::from_gray(190),
            ),
        }
    }
}

struct Group {
    members: Vec<Member>,
    /// The photo that stays. The others are compared with it.
    kept: usize,
}

impl Group {
    /// The member after or before another one, without the one that stays.
    fn neighbor(&self, member: usize, is_next: bool) -> Option<usize> {
        let is_other = |index: &usize| *index != self.kept;
        if is_next {
            (member + 1..self.members.len()).find(is_other)
        } else {
            (0..member).rev().find(is_other)
        }
    }

    /// The first photo to decide about.
    fn first(&self) -> usize {
        let mut members = self.members.iter().enumerate();
        let open = members.find(|(index, member)| *index != self.kept && member.is_open());
        open.map_or(usize::from(self.kept == 0), |(index, _)| index)
    }

    fn last(&self) -> usize {
        self.members.len() - 1 - usize::from(self.kept + 1 == self.members.len())
    }

    /// Decide about a photo. The same choice again takes it back.
    fn choose(&mut self, member: usize, choice: Choice) {
        if self.members[member].choice == Some(choice) {
            self.members[member].choice = None;
            return;
        }
        if choice == Choice::Replace {
            // Only one file can take the place of a photo.
            for other in &mut self.members {
                if other.choice == Some(Choice::Replace) {
                    other.choice = None;
                }
            }
        }
        self.members[member].choice = Some(choice);
    }

    /// Whether [`Self::keep_all`] would change anything.
    fn has_open(&self) -> bool {
        let mut members = self.members.iter().enumerate();
        members.any(|(index, member)| index != self.kept && member.is_open())
    }

    /// Keep all photos that the user did not decide about yet.
    fn keep_all(&mut self) {
        for (index, member) in self.members.iter_mut().enumerate() {
            if index != self.kept && member.is_open() {
                member.choice = Some(Choice::KeepBoth);
            }
        }
    }

    /// The photos that all stay. `None` if the user did not say so about any.
    fn kept_group(&self) -> Option<KeptGroup> {
        let chosen = |choice| {
            let members = self.members.iter().enumerate();
            let members = members.filter(move |(index, member)| {
                *index != self.kept
                    && member.choice == choice
                    && (choice.is_some() || member.was_kept)
            });
            members.map(|(_, member)| member.id).collect::<Vec<_>>()
        };
        let mut photos = chosen(Some(Choice::KeepBoth));
        if photos.is_empty() {
            return None;
        }
        photos.insert(0, self.members[self.kept].id);
        Some(KeptGroup {
            photos,
            earlier: chosen(None),
        })
    }

    /// Compare with another photo from now on. The decisions were about the previous one.
    fn keep(&mut self, member: usize) {
        self.kept = member;
        for member in &mut self.members {
            member.choice = None;
        }
    }
}

/// What the user decided about all groups.
#[derive(Debug, Default, PartialEq, Eq)]
struct Decisions {
    /// Photos that stay, each with the one whose file it uses.
    replaced: Vec<(ImageId, ImageId)>,
    removed: Vec<ImageId>,
    /// Photos that are not suggested together again.
    kept: Vec<KeptGroup>,
}

impl Decisions {
    fn len(&self) -> usize {
        self.replaced.len() + self.removed.len() + self.kept_count()
    }

    /// How many photos the user decided to keep, without those that they were compared with.
    fn kept_count(&self) -> usize {
        self.kept.iter().map(|group| group.photos.len() - 1).sum()
    }

    /// Whether photos or their files change.
    fn has_changes(&self) -> bool {
        !self.replaced.is_empty() || !self.removed.is_empty()
    }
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
            });
            Group {
                members: members.collect(),
                kept: 0,
            }
        });
        let groups: Vec<_> = groups.filter(|group| group.members.len() > 1).collect();
        if groups.is_empty() {
            return None;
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
        (self.shown, self.scrolls) = (shown, true);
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

    fn can_replace(&self, library: &Library) -> bool {
        let photos = [self.kept_id(), self.other_id()].map(|id| library.image(id));
        matches!(photos, [Some(kept), Some(other)] if can_use_file_of(kept, other))
    }

    /// Decide about the shown photo.
    fn choose(&mut self, choice: Choice, library: &Library) {
        if choice != Choice::Replace || self.can_replace(library) {
            let (group, member) = self.shown;
            self.groups[group].choose(member, choice);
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
        let shown = self.shown.0;
        let mut next = 0;
        let mut index = 0;
        self.groups.retain_mut(|group| {
            let kept = group.members[group.kept].id;
            group.members.retain(|member| exists(member.id));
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
        true
    }

    /// Finish the decisions after they were applied. Returns the photos that nothing is left to decide
    /// about, because they stay.
    fn forget_kept(&mut self) -> HashSet<ImageId> {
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
        use egui::Key;

        let Some(review) = &mut self.similar.review else {
            return;
        };
        // The dialogs have their own keys.
        if review.question.is_some() || !self.library.trash_failures.is_empty() {
            return;
        }
        let pressed = |key| ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, key));
        if pressed(Key::Escape) {
            if review.may_close() {
                self.close_similar();
            }
            return;
        }
        for (key, choice) in [Key::Num1, Key::Num2, Key::Num3]
            .into_iter()
            .zip(Choice::ALL)
        {
            if pressed(key) {
                review.choose(choice, &self.library.library);
            }
        }
        if pressed(Key::Num4) {
            review.groups[review.shown.0].keep_all();
        }
        for (key, is_next) in [(Key::ArrowLeft, false), (Key::ArrowRight, true)] {
            if pressed(key)
                && let Some(next) = review.neighbor(is_next)
            {
                review.show(next);
            }
        }
    }

    fn close_similar(&mut self) {
        self.similar.review = None;
        self.preview_before.invalidate();
        self.compare_preview.invalidate();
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

        let mut closes = false;
        let mut shows_kept = false;
        let mut next = None;
        let localization = self.localization.clone();
        egui::Panel::top("similar_top").show(ui, |ui| {
            ui.add_space(4.0);
            (closes, next) = ui_top(ui, &review, &localization, &mut shows_kept);
            ui.add_space(4.0);
        });
        egui::Panel::bottom("similar_bottom").show(ui, |ui| {
            ui.add_space(6.0);
            self.ui_decisions(ui, &mut review);
            ui.add_space(6.0);
            next = self.ui_group(ui, &mut review).or(next);
            ui.add_space(4.0);
        });
        egui::CentralPanel::default().show(ui, |ui| self.ui_similar_photos(ui, &mut review));
        if let Some(next) = next {
            review.show(next);
        }

        let question = review.question;
        if closes && !review.may_close() {
            closes = false;
        }
        self.similar.review = Some(review);
        if shows_kept {
            self.close_similar();
            self.find_similar(ui.ctx(), true);
        } else if closes {
            self.close_similar();
        } else if let Some(question) = question {
            self.ui_similar_question(ui.ctx(), question);
        }
    }

    /// Render the choices for the shown photo, and the button to apply all.
    fn ui_decisions(&self, ui: &mut egui::Ui, review: &mut SimilarReview) {
        let localization = self.localization.clone();
        let library = &self.library.library;
        let can_replace = review.can_replace(library);
        let chosen = review.group().members[review.shown.1].choice;
        let width = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
        ui.horizontal(|ui| {
            for (number, choice) in (1..).zip(Choice::ALL) {
                let is_enabled = choice != Choice::Replace || can_replace;
                let key = choice_key(choice);
                let name = {
                    let args = MessageArgs::new().with("choice", key);
                    localization.format(MessageId::LibrarySimilarChoiceName, &args)
                };
                let description = {
                    let args = MessageArgs::new().with("choice", key);
                    localization.format(MessageId::LibrarySimilarChoiceDescription, &args)
                };
                let hint = {
                    let args = MessageArgs::new()
                        .with("choice", key)
                        .with("number", i64::from(number));
                    localization.format(MessageId::LibrarySimilarChoiceKeyHint, &args)
                };
                let response = ui_choice(
                    ui,
                    width,
                    [name.as_str(), description.as_str()],
                    Some(choice) == chosen,
                    is_enabled,
                )
                .on_hover_text(hint)
                .on_disabled_hover_text(
                    localization.text(MessageId::LibrarySimilarChoiceDisabledHint),
                );
                if response.clicked() {
                    review.choose(choice, library);
                }
            }
        });
        ui.horizontal(|ui| {
            let hint = localization.text(MessageId::LibrarySimilarSwapHint);
            let button = ui.button(localization.text(MessageId::LibrarySimilarSwap));
            if button.on_hover_text(hint).clicked() {
                let (group, member) = review.shown;
                let previous = review.groups[group].kept;
                review.groups[group].keep(member);
                review.show((group, previous));
            }
            let group = &mut review.groups[review.shown.0];
            let hint = localization.text(MessageId::LibrarySimilarKeepOthersHint);
            let button = ui.add_enabled(
                group.has_open(),
                egui::Button::new(localization.text(MessageId::LibrarySimilarKeepOthers)),
            );
            if button.on_hover_text(hint).clicked() {
                group.keep_all();
            }
            let decisions = review.decisions();
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Keeping photos needs no confirmation.
                let asks = decisions.has_changes();
                let text = if asks {
                    localization.text(MessageId::LibrarySimilarApplyConfirm)
                } else {
                    localization.text(MessageId::LibrarySimilarApply)
                };
                let button = egui::Button::new(text);
                let button = ui
                    .add_enabled(decisions.len() > 0, button)
                    .on_disabled_hover_text(
                        localization.text(MessageId::LibrarySimilarApplyDisabledHint),
                    );
                if button.clicked() {
                    review.question = Some(Question::Apply);
                }
                let args = MessageArgs::new()
                    .with("removed", decisions.removed.len())
                    .with("replaced", decisions.replaced.len())
                    .with("kept", decisions.kept_count());
                ui.weak(localization.format(MessageId::LibrarySimilarDecisionsSummary, &args));
            });
        });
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
                    if response.on_hover_text(file).clicked() && !is_kept {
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
                let start = |path| Background::start(ui.ctx(), self.loading_work(path));
                let source = (image.path.clone(), Some(image.id));
                side.load_localized(&source, self.catalog.as_ref(), start, &localization);
            }
        }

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
            let note = localization.text(MessageId::LibrarySimilarVideo);
            let placeholder = LocalizedPlaceholder {
                id: ["Stays", "Similar"][index],
                title,
                texture: self.library.thumbnails.get(image.id),
                note,
            };
            let photo = Rect::from_min_size(area.min, vec2(area.width(), height));
            ui_compared_side_localized(
                ui,
                photo,
                side,
                preview,
                &self.renderer,
                &placeholder,
                &localization,
            );
            let below = area.with_min_y(photo.bottom() + GAP);
            ui.scope_builder(egui::UiBuilder::new().max_rect(below), |ui| {
                let id = ["kept_facts", "similar_facts"][index];
                facts[index].ui_localized(ui, id, &facts[1 - index], &localization);
            });
        }
        review.synchronize();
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
        let is_reading = (self.similar.review.as_ref())
            .is_some_and(|review| review.kept.is_loading() || review.other.is_loading());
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

/// Render where the user is. Returns whether to close it, and the photo to go to.
fn ui_top(
    ui: &mut egui::Ui,
    review: &SimilarReview,
    localization: &Localizer,
    shows_kept: &mut bool,
) -> (bool, Option<(usize, usize)>) {
    let (mut closes, mut next) = (false, None);
    ui.horizontal(|ui| {
        let help = localization.text(MessageId::LibrarySimilarAllPhotosHint);
        closes = ui
            .button(localization.text(MessageId::LibrarySimilarAllPhotos))
            .on_hover_text(help)
            .clicked();
        ui.separator();
        for (name, help, is_next) in [
            ("⏴", MessageId::LibraryPreviousPhoto, false),
            ("⏵", MessageId::LibraryNextPhoto, true),
        ] {
            let target = review.neighbor(is_next);
            let button = ui.add_enabled(target.is_some(), egui::Button::new(name));
            if button.on_hover_text(localization.text(help)).clicked() {
                next = target;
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
        if review.left_out > 0 {
            let args = MessageArgs::new().with("count", review.left_out);
            let text = localization.format(MessageId::LibrarySimilarShowKeptButton, &args);
            let hint = localization.text(MessageId::LibrarySimilarShowKeptHint);
            let has_choices = review.decisions().len() > 0;
            *shows_kept = ui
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
    (closes, next)
}

#[cfg(test)]
mod tests {
    use lumenark_services::{PerceptualHashReport, SimilarPhoto};

    use super::*;

    fn review(sizes: &[usize]) -> SimilarReview {
        let groups = sizes.iter().map(|size| SimilarGroup {
            photos: (0..*size)
                .map(|_| SimilarPhoto {
                    id: ImageId::new(),
                    has_same_content: false,
                    was_kept: false,
                })
                .collect(),
        });
        let found = SimilarSearch {
            found: Some(FoundSimilar {
                groups: groups.collect(),
                kept: 0,
            }),
            hashes: PerceptualHashReport::default(),
            count: 10,
        };
        SimilarReview::new(found).unwrap()
    }

    fn id(review: &SimilarReview, group: usize, member: usize) -> ImageId {
        review.groups[group].members[member].id
    }

    fn applied_text(decisions: &Decisions) -> String {
        let localization = Localizer::bootstrap();
        let args = decision_args(decisions);
        localization.format(MessageId::StatusSimilarApplied, &args)
    }

    #[test]
    fn test_going_through_all_groups() {
        let mut review = review(&[3, 2, 3]);
        review.groups[1].keep(1);
        review.groups[2].keep(1);
        let mut all = vec![review.shown];
        while let Some(next) = review.neighbor(true) {
            review.show(next);
            all.push(next);
        }
        assert_eq!(all, [(0, 1), (0, 2), (1, 0), (2, 0), (2, 2)]);
        while let Some(previous) = review.neighbor(false) {
            assert_eq!(all.pop(), Some(review.shown));
            review.show(previous);
        }
        assert_eq!(all, [(0, 1)]);
    }

    #[test]
    fn test_decisions() {
        let mut review = review(&[4, 2]);
        // Nothing happens without a decision.
        assert_eq!(review.decisions(), Decisions::default());
        assert!(review.may_close());

        review.groups[0].choose(1, Choice::Replace);
        review.groups[0].choose(2, Choice::Replace);
        review.groups[0].choose(3, Choice::Skip);
        review.groups[1].choose(1, Choice::Skip);
        let ids = |group, member| id(&review, group, member);
        let expected = Decisions {
            replaced: vec![(ids(0, 0), ids(0, 2))],
            removed: vec![ids(0, 3), ids(1, 1)],
            kept: Vec::new(),
        };
        assert_eq!(review.decisions(), expected);
        assert_eq!(
            applied_text(&expected),
            "Similar photos: 1 replaced, 2 removed"
        );
        assert!(!review.may_close());

        // The photo that stays is never removed.
        review.groups[0].keep(3);
        let removed = vec![id(&review, 1, 1)];
        assert_eq!(review.decisions().removed, removed);
        assert!(review.decisions().replaced.is_empty());
    }

    #[test]
    fn test_kept_photos() {
        let mut review = review(&[5, 2]);
        review.groups[0].members[4].was_kept = true;
        review.groups[0].choose(1, Choice::Skip);
        review.groups[0].choose(2, Choice::KeepBoth);
        // The same choice again takes it back.
        review.groups[1].choose(1, Choice::KeepBoth);
        review.groups[1].choose(1, Choice::KeepBoth);
        let ids = |group, member| id(&review, group, member);
        let kept = |photos| KeptGroup {
            photos,
            earlier: vec![ids(0, 4)],
        };
        let decisions = review.decisions();
        assert_eq!(decisions.kept, [kept(vec![ids(0, 0), ids(0, 2)])]);
        assert_eq!(
            applied_text(&decisions),
            "Similar photos: 1 removed, 1 kept"
        );
        let all = kept(vec![ids(0, 0), ids(0, 2), ids(0, 3)]);

        review.groups[0].keep_all();
        assert!(!review.groups[0].has_open());
        assert_eq!(review.decisions().kept, [all]);
        assert_eq!(review.decisions().len(), 3);

        // The photo that could not be removed is the only one left of the group.
        let done = review.forget_kept();
        assert_eq!(done.len(), 3);
        assert!(review.forget_removed(|id| !done.contains(&id)));
        assert_eq!(review.groups[0].members.len(), 2);
        assert_eq!(review.decisions().len(), 1);
    }

    /// New photos of a burst come first, and earlier decisions alone are nothing to apply.
    #[test]
    fn test_photos_that_were_kept_before() {
        let mut review = review(&[4]);
        for member in [0, 1, 2] {
            review.groups[0].members[member].was_kept = true;
        }
        assert_eq!(review.groups[0].first(), 3);
        assert_eq!(review.decisions(), Decisions::default());
        review.groups[0].members[3].was_kept = true;
        assert_eq!(review.groups[0].first(), 1);
        assert!(!review.groups[0].has_open());
    }

    #[test]
    fn test_removed_photos_are_left_out() {
        let mut review = review(&[2, 3, 2]);
        review.groups[1].keep(2);
        review.groups[1].choose(1, Choice::Skip);
        let kept = id(&review, 1, 2);
        review.show((2, 1));
        let gone = [id(&review, 0, 1), id(&review, 1, 1)];
        assert!(review.forget_removed(|id| !gone.contains(&id)));
        assert_eq!(review.groups.len(), 2);
        assert_eq!(review.groups[0].members[review.groups[0].kept].id, kept);
        assert_eq!(review.shown, (1, 1));

        // If the photo that stays is gone, no decision about it is left.
        review.groups[0].choose(0, Choice::Skip);
        assert!(review.forget_removed(|id| id != kept));
        assert_eq!(review.groups.len(), 1);
        assert_eq!(review.decisions(), Decisions::default());
        assert!(!review.forget_removed(|_| false));
    }
}
