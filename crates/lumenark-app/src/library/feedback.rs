//! What visitors of galleries say about photos, next to the user's own values (ADR-056).
//!
//! Only "Use" changes the user's own ratings and labels, and that can be undone.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::time::{Duration, Instant};

use chrono::Utc;
use eframe::egui::{self, RichText, Sense, Vec2};
use lumenark_core::{
    ColorLabel, Feedback, FeedbackValue, Gallery, GalleryState, ImageId, MAX_RATING, PhotoFilter,
    Place,
};
use lumenark_services::{FeedbackNews, HubError, ReceivedFeedback};
use uuid::Uuid;

use crate::app::LumenarkApp;
use crate::library::view::{LibraryView, label_color};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::settings::hub_settings::{hub_error_message, to_hub_error};
use crate::tasks::{TaskError, TaskResult};

/// How often to ask without a reason. Older Hubs do not tell when there is something new.
const INTERVAL: Duration = Duration::from_secs(10 * 60);
/// Between two requests about the same gallery. Visitors often do several things in a row.
const PAUSE: Duration = Duration::from_secs(10);
/// After the Hub could not be reached.
const RETRY: Duration = Duration::from_secs(5 * 60);

/// What the Hub answered.
pub enum FeedbackResult {
    Received(Result<ReceivedFeedback, TaskError>),
    Hidden {
        id: Uuid,
        is_hidden: bool,
        result: Result<(), TaskError>,
    },
}

/// Feedback as it is shown.
pub(crate) struct VisitorEntry {
    pub feedback: Feedback,
    /// Name of the gallery.
    gallery: String,
    /// Nobody sees the gallery any more after its end.
    can_hide: bool,
}

/// What the user chose for an entry.
pub(crate) enum FeedbackAction {
    SetHidden(Uuid, bool),
    UseRating(u8),
    UseColor(ColorLabel),
}

struct Shown {
    photo: ImageId,
    entries: Rc<[VisitorEntry]>,
    /// Marked as new in the catalog. The entries keep the mark while the photo is selected.
    unseen: HashSet<Uuid>,
}

#[derive(Default)]
pub(crate) struct GalleryFeedback {
    /// Photos with feedback that the user has not seen, and how much.
    new: HashMap<ImageId, usize>,
    is_loaded: bool,
    shown: Option<Shown>,
    /// Show only these photos. They stay when the user has seen their feedback.
    filter: Option<HashSet<ImageId>>,
    /// When the Hub was asked about each gallery.
    asked: HashMap<Uuid, Instant>,
    /// Galleries of which the Hub said that there is something new.
    told: HashSet<Uuid>,
    wait_until: Option<Instant>,
    /// A request runs. All have a time limit.
    is_busy: bool,
}

impl GalleryFeedback {
    /// Ask the Hub again as soon as possible, also after a problem.
    pub fn check(&mut self) {
        self.asked.clear();
        self.wait_until = None;
    }

    /// Ask about the galleries that have something new. Returns whether there are any.
    pub fn tell<'a>(
        &mut self,
        news: &FeedbackNews,
        galleries: impl Iterator<Item = &'a Gallery>,
    ) -> bool {
        let now = Utc::now();
        let has_news = |gallery: &&Gallery| {
            let share = gallery.share.as_ref();
            gallery.can_have_feedback(now)
                && share.is_some_and(|share| news.is_unknown || news.shares.contains(share))
        };
        self.told
            .extend(galleries.filter(has_news).map(|gallery| gallery.id));
        !self.told.is_empty()
    }

    pub fn new_count(&self, photo: ImageId) -> usize {
        self.new.get(&photo).copied().unwrap_or_default()
    }

    pub fn retain_filtered(&self, photos: &mut Vec<ImageId>) {
        if let Some(filter) = &self.filter {
            photos.retain(|id| filter.contains(id));
        }
    }
}

/// Whether to ask the Hub about a gallery. `asked` is how long ago that was done.
fn is_due(is_told: bool, asked: Option<Duration>, is_in_front: bool) -> bool {
    let interval = if is_told { PAUSE } else { INTERVAL };
    (is_told || is_in_front) && asked.is_none_or(|asked| asked >= interval)
}

impl LibraryView {
    /// Render a line about photos with new feedback, if there are any.
    pub(crate) fn ui_feedback_filter(&mut self, ui: &mut egui::Ui, localization: &Localizer) {
        let library = &self.library;
        let new = self.feedback.new.keys().copied();
        let new: HashSet<_> = new.filter(|id| library.image(*id).is_some()).collect();
        let is_on = self.feedback.filter.is_some();
        if new.is_empty() && !is_on {
            return;
        }
        ui.horizontal_wrapped(|ui| {
            let args = MessageArgs::new().with("count", new.len());
            ui.label(localization.format(MessageId::LibraryFeedbackNew, &args));
            if ui
                .selectable_label(is_on, localization.text(MessageId::LibraryShowOnlyThese))
                .clicked()
            {
                self.feedback.filter = (!is_on).then_some(new);
                if !is_on {
                    // They can be anywhere.
                    self.place = Place::AllPhotos;
                    self.filter = PhotoFilter::default();
                    self.dates = Default::default();
                }
                self.refresh();
            }
        });
    }
}

impl LumenarkApp {
    /// Ask the Hub if it said that there is something new, and from time to time while the app is in
    /// front. Called for every frame.
    pub(crate) fn update_feedback(&mut self, ctx: &egui::Context) {
        if !self.library.feedback.is_loaded {
            self.library.feedback.is_loaded = true;
            self.load_new_feedback();
        }
        // Publishing needs the requests more, because the Hub limits them.
        if self.library.feedback.is_busy || self.galleries.is_publishing() {
            return;
        }
        let now = Utc::now();
        let mut galleries: Vec<_> = self
            .galleries
            .list()
            .filter(|gallery| gallery.can_have_feedback(now))
            .collect();
        if galleries.is_empty() {
            return;
        }
        // Without this, nothing would happen until the user moves the pointer.
        ctx.request_repaint_after(Duration::from_secs(60));
        let state = &self.library.feedback;
        if state.wait_until.is_some_and(|until| until > Instant::now()) {
            return;
        }
        let is_in_front = ctx.input(|input| input.focused);
        if !state.told.is_empty() {
            ctx.request_repaint_after(PAUSE);
        }
        galleries.retain(|gallery| {
            let asked = state.asked.get(&gallery.id).map(Instant::elapsed);
            is_due(state.told.contains(&gallery.id), asked, is_in_front)
        });
        if galleries.is_empty() {
            return;
        }
        let Some(Ok(hub)) = self.hub_connection() else {
            return;
        };
        let galleries = galleries.into_iter();
        let galleries = galleries.filter(|gallery| gallery.server == hub.server());
        let galleries: Vec<Gallery> = galleries.cloned().collect();
        if galleries.is_empty() {
            return;
        }
        let state = &mut self.library.feedback;
        for gallery in &galleries {
            // The Hub can say it again during the request.
            state.told.remove(&gallery.id);
            // Without an answer, it is asked again.
            state.asked.remove(&gallery.id);
        }
        state.is_busy = true;
        self.tasks.run_async(
            ctx,
            async move { Ok::<_, TaskError>(hub.feedback(galleries).await) },
            |result| TaskResult::Feedback(FeedbackResult::Received(result)),
        );
    }

    pub(crate) fn finish_feedback_request(&mut self, result: FeedbackResult) {
        self.library.feedback.is_busy = false;
        match result {
            FeedbackResult::Received(Ok(received)) => self.receive_feedback(received),
            FeedbackResult::Received(Err(e)) => {
                self.library.feedback.wait_until = Some(Instant::now() + RETRY);
                self.show_task_error(MessageId::ErrorFeedbackAsk, e.as_ref());
            }
            FeedbackResult::Hidden {
                id,
                is_hidden,
                result: Ok(()),
            } => {
                let catalog = self.catalog.as_ref();
                let stored = catalog.map(|catalog| catalog.set_feedback_hidden(id, is_hidden));
                if let Some(Err(e)) = stored {
                    self.show_message_error(MessageId::ErrorFeedbackStore, &e);
                }
                self.reload_shown_feedback();
                self.galleries.check();
                let id = if is_hidden {
                    MessageId::StatusFeedbackHidden
                } else {
                    MessageId::StatusFeedbackShown
                };
                self.show_message(id, &MessageArgs::new());
            }
            FeedbackResult::Hidden { result: Err(e), .. } => {
                let e = to_hub_error(e);
                if e == HubError::NotFound {
                    self.show_message(
                        MessageId::ErrorFeedbackChangeVisibleNotFound,
                        &MessageArgs::new(),
                    );
                } else {
                    let (id, args) = hub_error_message(&e);
                    self.show_message_error_with_args(id, &args.as_args(), &e);
                }
                self.follow_lost_access(&e);
            }
        }
    }

    fn receive_feedback(&mut self, received: ReceivedFeedback) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let state = &mut self.library.feedback;
        let now = Instant::now();
        state
            .asked
            .extend(received.asked.iter().map(|id| (*id, now)));
        state.wait_until = match &received.problem {
            None => None,
            Some(HubError::Busy(delay)) => Some(now + *delay),
            Some(_) => Some(now + RETRY),
        };
        match received.store(catalog) {
            Ok(0) => {}
            Ok(1) => self.show_message(MessageId::StatusFeedbackOneNew, &MessageArgs::new()),
            Ok(new) => {
                let args = MessageArgs::new().with("count", new);
                self.show_message(MessageId::StatusFeedbackNew, &args);
            }
            Err(e) => self.show_message_error(MessageId::ErrorFeedbackStoreGallery, &e),
        }
        self.load_new_feedback();
        self.reload_shown_feedback();
        // Whether all of it is here, and how much.
        self.galleries.check();
        // Problems are not shown, because the user did not ask for anything.
        if let Some(e) = received.problem {
            self.follow_lost_access(&e);
        }
    }

    fn follow_lost_access(&mut self, e: &HubError) {
        if *e == HubError::KeyRefused && self.settings.collaboration.hub.is_connected {
            self.lose_hub_access();
        }
    }

    fn load_new_feedback(&mut self) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        match catalog.photos_with_new_feedback() {
            Ok(new) => self.library.feedback.new = new,
            Err(e) => self.show_message_error(MessageId::ErrorFeedbackRead, &e),
        }
    }

    /// Read the feedback of the shown photo again. New entries stay marked.
    fn reload_shown_feedback(&mut self) {
        if let Some(shown) = self.library.feedback.shown.take() {
            let was_new = |id| {
                let mut entries = shown.entries.iter();
                entries.any(|entry| entry.feedback.id == id && entry.feedback.is_new)
            };
            self.load_feedback(shown.photo, was_new);
        }
    }

    fn load_feedback(&mut self, photo: ImageId, was_new: impl Fn(Uuid) -> bool) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let feedback = catalog.feedback(photo).unwrap_or_else(|e| {
            self.show_message_error(MessageId::ErrorFeedbackRead, &e);
            Vec::new()
        });
        let unseen = feedback.iter().filter(|one| one.is_new);
        let unseen = unseen.map(|one| one.id).collect();
        let server = self.hub_server();
        let entries = feedback.into_iter().map(|mut feedback| {
            let gallery = self.galleries.find(feedback.gallery);
            let gallery = gallery.map(|shown| &shown.gallery);
            feedback.is_new |= was_new(feedback.id) && !feedback.is_hidden;
            VisitorEntry {
                can_hide: gallery.is_some_and(|gallery| {
                    gallery.state != GalleryState::Ended && Some(&gallery.server) == server.as_ref()
                }),
                gallery: gallery.map_or_else(String::new, |gallery| gallery.name.clone()),
                feedback,
            }
        });
        let entries = entries.collect();
        self.library.feedback.shown = Some(Shown {
            photo,
            entries,
            unseen,
        });
    }

    /// What visitors said about a photo, the oldest first.
    pub(crate) fn feedback_of(&mut self, photo: ImageId) -> Rc<[VisitorEntry]> {
        let shown = self.library.feedback.shown.as_ref();
        if shown.is_none_or(|shown| shown.photo != photo) {
            self.load_feedback(photo, |_| false);
        }
        let shown = self.library.feedback.shown.as_ref();
        shown.map_or_else(|| Rc::from([]), |shown| Rc::clone(&shown.entries))
    }

    /// The user has seen these entries if they are in front of the app.
    pub(crate) fn see_feedback(&mut self, ctx: &egui::Context, ids: &[Uuid]) {
        let Some(shown) = &mut self.library.feedback.shown else {
            return;
        };
        if shown.unseen.is_empty() || !ctx.input(|input| input.focused) {
            return;
        }
        let new: Vec<_> = ids.iter().filter(|id| shown.unseen.remove(id)).collect();
        let new: Vec<_> = new.into_iter().copied().collect();
        if new.is_empty() {
            return;
        }
        let catalog = self.catalog.as_ref();
        if let Some(Err(e)) = catalog.map(|catalog| catalog.mark_feedback_seen(&new)) {
            self.show_message_error(MessageId::ErrorFeedbackStoreSeen, &e);
        }
        self.load_new_feedback();
    }

    pub(crate) fn run_feedback_action(
        &mut self,
        ctx: &egui::Context,
        photo: ImageId,
        action: FeedbackAction,
    ) {
        match action {
            FeedbackAction::UseRating(rating) => {
                self.change_library(|library, catalog| {
                    library.set_rating(catalog, &[photo], rating)
                });
            }
            FeedbackAction::UseColor(color) => {
                self.change_library(|library, catalog| {
                    library.set_label(catalog, &[photo], Some(color))
                });
            }
            FeedbackAction::SetHidden(id, is_hidden) => self.hide_feedback(ctx, id, is_hidden),
        }
    }

    fn hide_feedback(&mut self, ctx: &egui::Context, id: Uuid, is_hidden: bool) {
        if self.library.feedback.is_busy {
            // An answer that is on its way does not know the change.
            self.show_message(MessageId::StatusFeedbackBusy, &MessageArgs::new());
            return;
        }
        let shown = self.library.feedback.shown.iter();
        let mut entries = shown.flat_map(|shown| shown.entries.iter());
        let Some(entry) = entries.find(|entry| entry.feedback.id == id) else {
            return;
        };
        let kind = entry.feedback.value.kind();
        let Some(Ok(hub)) = self.hub_connection() else {
            self.show_message(MessageId::StatusFeedbackConnectHub, &MessageArgs::new());
            return;
        };
        self.library.feedback.is_busy = true;
        self.tasks.run_async(
            ctx,
            async move {
                let result = hub.hide_feedback(kind, id, is_hidden).await;
                result.map_err(TaskError::from)
            },
            move |result| {
                TaskResult::Feedback(FeedbackResult::Hidden {
                    id,
                    is_hidden,
                    result,
                })
            },
        );
    }

    /// Render the stars and color marks of visitors.
    pub(crate) fn ui_visitor_ratings(&mut self, ui: &mut egui::Ui, photo: ImageId) {
        let localization = self.localization.clone();
        let entries = self.feedback_of(photo);
        let is_rating =
            |entry: &&VisitorEntry| !matches!(entry.feedback.value, FeedbackValue::Comment(_));
        let entries: Vec<_> = entries.iter().filter(is_rating).collect();
        let Some(image) = self.library.library.image(photo) else {
            return;
        };
        if entries.is_empty() {
            return;
        }
        let (own_rating, own_label) = (image.rating, image.label);
        let mut action = None;
        let mut seen = Vec::new();
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.weak(localization.text(MessageId::LibraryFeedbackFromGalleries));
            if let Some((average, count)) = average_rating(&entries) {
                // The average keeps its exact one-decimal format as raw text.
                let average = format!("{average:.1}");
                let args = MessageArgs::new()
                    .with("average", average.as_str())
                    .with("count", count);
                ui.weak(localization.format(MessageId::LibraryFeedbackAverage, &args));
            }
        });
        for entry in entries {
            let value = &entry.feedback.value;
            ui.push_id(entry.feedback.id, |ui| {
                let row = ui.horizontal(|ui| {
                    let (used, is_used) = match value {
                        FeedbackValue::Rating(stars) => {
                            ui_visitor_stars(ui, *stars);
                            (FeedbackAction::UseRating(*stars), own_rating == *stars)
                        }
                        FeedbackValue::Color(color) => {
                            let (rect, _) =
                                ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                            ui.painter().rect_filled(rect, 2.0, label_color(*color));
                            let action = FeedbackAction::UseColor(*color);
                            (action, own_label == Some(*color))
                        }
                        FeedbackValue::Comment(_) => return,
                    };
                    // The buttons stay in place, no matter how long the name is.
                    let right = egui::Layout::right_to_left(egui::Align::Center);
                    ui.with_layout(right, |ui| {
                        if let Some(chosen) = entry.ui_hide(ui, &localization) {
                            action = Some(chosen);
                        }
                        if !entry.feedback.is_hidden {
                            let button =
                                egui::Button::new(localization.text(MessageId::ActionUse)).small();
                            if ui
                                .add_enabled(!is_used, button)
                                .on_hover_text(localization.text(MessageId::LibraryFeedbackUseHint))
                                .on_disabled_hover_text(
                                    localization.text(MessageId::LibraryFeedbackUsedHint),
                                )
                                .clicked()
                            {
                                action = Some(used);
                            }
                        }
                        entry.ui_new(ui, &localization);
                        let left = egui::Layout::left_to_right(egui::Align::Center);
                        ui.with_layout(left, |ui| entry.ui_author(ui, &localization));
                    });
                });
                if ui.is_rect_visible(row.response.rect) {
                    seen.push(entry.feedback.id);
                }
            });
        }
        self.see_feedback(ui.ctx(), &seen);
        if let Some(action) = action {
            self.run_feedback_action(ui.ctx(), photo, action);
        }
    }
}

impl VisitorEntry {
    /// Render who said it, and where.
    pub fn ui_author(&self, ui: &mut egui::Ui, localization: &Localizer) {
        let feedback = &self.feedback;
        let fallback = localization.text(MessageId::LibraryFeedbackVisitor);
        let author = if feedback.author.is_empty() {
            fallback.as_str()
        } else {
            feedback.author.as_str()
        };
        let time = feedback.time.format("%Y-%m-%d %H:%M UTC").to_string();
        let args = MessageArgs::new()
            .with("author", author)
            .with("gallery", self.gallery.as_str())
            .with("time", time.as_str());
        ui.add(egui::Label::new(self.text(author).strong()).truncate())
            .on_hover_text(localization.format(MessageId::LibraryFeedbackAuthorHint, &args));
    }

    /// Text that is crossed out if visitors do not see it.
    pub fn text(&self, text: &str) -> RichText {
        let text = RichText::new(text);
        if self.feedback.is_hidden {
            text.strikethrough()
        } else {
            text
        }
    }

    pub fn ui_new(&self, ui: &mut egui::Ui, localization: &Localizer) {
        if self.feedback.is_new {
            let badge = localization.text(MessageId::LibraryFeedbackNewBadge);
            ui.label(RichText::new(badge).color(ui.visuals().selection.bg_fill));
        }
    }

    /// Render the gallery that a comment is from.
    pub fn ui_gallery(&self, ui: &mut egui::Ui, localization: &Localizer) {
        let args = MessageArgs::new().with("gallery", self.gallery.as_str());
        let gallery = localization.format(MessageId::LibraryFeedbackGallery, &args);
        ui.add(egui::Label::new(RichText::new(gallery).weak()).wrap());
    }

    /// Render the button for hiding it, or for showing it again.
    pub fn ui_hide(&self, ui: &mut egui::Ui, localization: &Localizer) -> Option<FeedbackAction> {
        let is_hidden = self.feedback.is_hidden;
        if !self.can_hide {
            if is_hidden {
                ui.weak(localization.text(MessageId::LibraryFeedbackHidden));
            }
            return None;
        }
        let (text, hint) = if is_hidden {
            (
                localization.text(MessageId::ActionShowAgain),
                localization.text(MessageId::LibraryFeedbackShowAgainHint),
            )
        } else {
            (
                localization.text(MessageId::ActionHide),
                localization.text(MessageId::LibraryFeedbackHideHint),
            )
        };
        let button = ui.small_button(text).on_hover_text(hint);
        let action = FeedbackAction::SetHidden(self.feedback.id, !is_hidden);
        button.clicked().then_some(action)
    }
}

fn ui_visitor_stars(ui: &mut egui::Ui, stars: u8) {
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let (on, off) = (
            ui.visuals().selection.bg_fill,
            ui.visuals().widgets.inactive.bg_fill,
        );
        let text = |count: u8, color| RichText::new("★".repeat(count.into())).color(color);
        ui.label(text(stars, on));
        ui.label(text(MAX_RATING.saturating_sub(stars), off));
    });
}

/// The average of the ratings that are not hidden, if there are several.
fn average_rating(entries: &[&VisitorEntry]) -> Option<(f32, usize)> {
    let shown = entries.iter().filter(|entry| !entry.feedback.is_hidden);
    let ratings: Vec<_> = shown
        .filter_map(|entry| match entry.feedback.value {
            FeedbackValue::Rating(stars) => Some(f32::from(stars)),
            _ => None,
        })
        .collect();
    let count = ratings.len();
    (count > 1).then(|| (ratings.iter().sum::<f32>() / count as f32, count))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(value: FeedbackValue, is_hidden: bool) -> VisitorEntry {
        VisitorEntry {
            feedback: Feedback {
                id: Uuid::new_v4(),
                gallery: Uuid::new_v4(),
                author: "Anna".into(),
                value,
                time: Utc::now(),
                is_hidden,
                is_new: true,
            },
            gallery: "Wedding".into(),
            can_hide: true,
        }
    }

    #[test]
    fn test_average_without_hidden_ratings() {
        let entries = [
            entry(FeedbackValue::Rating(2), false),
            entry(FeedbackValue::Rating(5), true),
            entry(FeedbackValue::Color(ColorLabel::Red), false),
            entry(FeedbackValue::Rating(3), false),
        ];
        let entries: Vec<_> = entries.iter().collect();
        assert_eq!(average_rating(&entries), Some((2.5, 2)));
        assert_eq!(average_rating(&entries[..3]), None);
    }

    #[test]
    fn test_photos_stay_in_the_filter_after_they_were_seen() {
        let [a, b] = [ImageId::new(), ImageId::new()];
        let feedback = GalleryFeedback {
            filter: Some(HashSet::from([a])),
            ..GalleryFeedback::default()
        };
        let mut photos = vec![a, b];
        feedback.retain_filtered(&mut photos);
        assert_eq!(photos, [a]);
        assert_eq!(feedback.new_count(a), 0);
    }

    #[test]
    fn test_when_to_ask_for_feedback() {
        let [short, long] = [PAUSE / 2, PAUSE].map(Some);
        // The Hub said it: also behind other windows, but not for each star.
        assert!(is_due(true, None, false) && is_due(true, long, false));
        assert!(!is_due(true, short, true));
        // Without a reason.
        assert!(is_due(false, None, true) && is_due(false, Some(INTERVAL), true));
        assert!(!is_due(false, long, true) && !is_due(false, None, false));
    }
}
