//! The window with all galleries: their links, permissions, and photos.

use chrono::{DateTime, Utc};
use eframe::egui;
use lumenark_catalog::Catalog;
use lumenark_core::{
    FeedbackChoice, Gallery, GalleryPhotoState, GalleryState, ImageId, VisitorRights,
};
use lumenark_services::{HubConnection, HubError, HubShare};
use uuid::Uuid;

use crate::app::LumenarkApp;
use crate::export::gallery::{Terms, rights_key, shown_date};
use crate::export::publishing::ShownGallery;
use crate::library::sidebar::ui_confirm_localized;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage};
use crate::settings::hub_settings::{hub_error_message, to_hub_error};
use crate::settings::window::centered;
use crate::tasks::{TaskError, TaskResult};

/// What the user decided for a gallery later.
#[derive(Debug, Clone, Copy)]
pub struct NewTerms {
    rights: VisitorRights,
    brings_back: FeedbackChoice,
    expires_at: DateTime<Utc>,
}

/// What the Hub answered.
pub enum GalleryResult {
    /// The links of all computers of the user.
    Shares(Result<Vec<HubShare>, TaskError>),
    Changed {
        gallery: Uuid,
        terms: NewTerms,
        result: Result<(), TaskError>,
    },
    Ended {
        gallery: Uuid,
        result: Result<(), TaskError>,
    },
    /// A link of another computer.
    ShareEnded {
        share: Uuid,
        result: Result<(), TaskError>,
    },
    TakenOut {
        gallery: Uuid,
        image: ImageId,
        result: Result<(), TaskError>,
    },
}

enum Question {
    End { gallery: Uuid, name: String },
    EndShare(Uuid),
    TakeOut { gallery: Uuid, image: ImageId },
}

#[derive(Default)]
pub(crate) struct GalleryWindow {
    is_open: bool,
    /// The gallery whose photos are shown.
    expanded: Option<Uuid>,
    /// Links that this catalog knows nothing about.
    others: Vec<HubShare>,
    question: Option<Question>,
    editing: Option<(Uuid, Terms)>,
    /// A request runs, so nothing can be changed. All have a time limit.
    is_busy: bool,
    /// Why the last request failed. Raw diagnostics stay raw; the connect-hub
    /// hint is a registered message that renders again in a new catalog.
    pub(crate) problem: Option<StatusMessage>,
}

impl GalleryWindow {
    pub fn show(&mut self, gallery: Uuid) {
        self.expanded = Some(gallery);
    }
}

enum Action {
    Continue(Uuid),
    Retry(Uuid),
    Pause(Uuid),
    Edit(Uuid),
    Ask(Question),
    Expand(Option<Uuid>),
}

/// The state of a gallery in words.
fn state_text(shown: &ShownGallery, localization: &Localizer) -> String {
    let gallery = &shown.gallery;
    let end = shown_date(gallery.expires_at);
    match gallery.state {
        GalleryState::Publishing => {
            let waiting = shown.count(GalleryPhotoState::Waiting);
            let args = MessageArgs::new().with("count", waiting);
            localization.format(MessageId::GalleryStatePublishing, &args)
        }
        GalleryState::Paused => localization.text(MessageId::GalleryStateNotFinished),
        GalleryState::Ended => localization.text(MessageId::GalleryStateEnded),
        GalleryState::Ready if gallery.expires_at <= Utc::now() => {
            let args = MessageArgs::new().with("end", end.as_str());
            localization.format(MessageId::GalleryStateLinkEndedOn, &args)
        }
        GalleryState::Ready => {
            let args = MessageArgs::new().with("end", end.as_str());
            localization.format(MessageId::GalleryStateLinkWorksUntil, &args)
        }
    }
}

fn ui_gallery(
    ui: &mut egui::Ui,
    shown: &ShownGallery,
    is_expanded: bool,
    localization: &Localizer,
) -> Option<Action> {
    let gallery = &shown.gallery;
    let id = gallery.id;
    let mut action = None;
    ui.horizontal(|ui| {
        ui.strong(&gallery.name);
        ui.weak(state_text(shown, localization));
    });
    let photos = shown.photos.len() - shown.count(GalleryPhotoState::Removed);
    let feedback_kind = if shown.feedback == 0 {
        "zero"
    } else {
        "nonzero"
    };
    let args = MessageArgs::new()
        .with("photos", photos)
        .with("rights", rights_key(gallery.rights))
        .with("feedback-kind", feedback_kind)
        .with("feedback", shown.feedback);
    ui.label(localization.format(MessageId::GalleryRowSummary, &args));
    if let Some(problem) = &gallery.problem {
        ui.colored_label(ui.visuals().error_fg_color, problem);
    }
    let failed = shown.count(GalleryPhotoState::Failed);
    ui.horizontal(|ui| {
        let has_ended = gallery.state == GalleryState::Ended;
        if let Some(link) = gallery.link.as_ref().filter(|_| !has_ended) {
            if ui
                .button(localization.text(MessageId::GalleryCopyLink))
                .clicked()
            {
                ui.copy_text(link.clone());
            }
            if ui
                .button(localization.text(MessageId::GalleryOpen))
                .clicked()
            {
                ui.open_url(egui::OpenUrl::new_tab(link));
            }
        }
        // Without any photo there will be no link.
        let can_continue = shown.count(GalleryPhotoState::Waiting) > 0
            || shown.photos.iter().any(|photo| photo.is_shown);
        match gallery.state {
            GalleryState::Publishing
                if ui
                    .button(localization.text(MessageId::GalleryStopPublishing))
                    .clicked() =>
            {
                action = Some(Action::Pause(id));
            }
            GalleryState::Paused
                if can_continue
                    && ui
                        .button(localization.text(MessageId::GalleryContinue))
                        .clicked() =>
            {
                action = Some(Action::Continue(id));
            }
            _ => {}
        }
        // The link is about to be created with the current choices.
        let can_change = gallery.share.is_some() || gallery.state != GalleryState::Publishing;
        if !has_ended {
            let button = ui.add_enabled(
                can_change,
                egui::Button::new(localization.text(MessageId::GalleryChangeTerms)),
            );
            if button
                .on_hover_text(localization.text(MessageId::GalleryChangeTermsHint))
                .on_disabled_hover_text(
                    localization.text(MessageId::GalleryChangeTermsDisabledHint),
                )
                .clicked()
            {
                action = Some(Action::Edit(id));
            }
            let text = if gallery.link.is_some() {
                localization.text(MessageId::GalleryEndLink)
            } else {
                localization.text(MessageId::GalleryGiveUp)
            };
            if ui.button(text).clicked() {
                let name = gallery.name.clone();
                action = Some(Action::Ask(Question::End { gallery: id, name }));
            }
        }
        let text = if is_expanded {
            localization.text(MessageId::GalleryHidePhotos)
        } else {
            localization.text(MessageId::GalleryPhotos)
        };
        if ui.button(text).clicked() {
            action = Some(Action::Expand((!is_expanded).then_some(id)));
        }
        if failed > 0
            && !has_ended
            && ui
                .button(localization.format(
                    MessageId::GalleryRetryFailed,
                    &MessageArgs::new().with("count", failed),
                ))
                .on_hover_text(localization.text(MessageId::GalleryRetryHint))
                .clicked()
        {
            action = Some(Action::Retry(id));
        }
    });
    if is_expanded && let Some(clicked) = ui_photos(ui, shown, localization) {
        action = Some(clicked);
    }
    action
}

fn ui_photos(ui: &mut egui::Ui, shown: &ShownGallery, localization: &Localizer) -> Option<Action> {
    let mut action = None;
    let gallery = &shown.gallery;
    // Its entry on the Hub could be about to change.
    let can_take_out = gallery.state != GalleryState::Publishing;
    let photos = shown.photos.iter();
    let photos: Vec<_> = photos
        .filter(|photo| photo.state != GalleryPhotoState::Removed)
        .collect();
    let height = ui.text_style_height(&egui::TextStyle::Button) + 6.0;
    egui::ScrollArea::vertical()
        .id_salt(gallery.id)
        .max_height(200.0)
        .show_rows(ui, height, photos.len(), |ui, rows| {
            for photo in &photos[rows] {
                ui.push_id(photo.image, |ui| {
                    ui.horizontal(|ui| {
                        let button =
                            egui::Button::new(localization.text(MessageId::GalleryTakeOut)).small();
                        if ui
                            .add_enabled(can_take_out, button)
                            .on_disabled_hover_text(
                                localization.text(MessageId::GalleryTakeOutDisabledHint),
                            )
                            .clicked()
                        {
                            action = Some(Action::Ask(Question::TakeOut {
                                gallery: gallery.id,
                                image: photo.image,
                            }));
                        }
                        ui.label(&photo.label);
                        match (photo.state, &photo.problem) {
                            (GalleryPhotoState::Waiting, _) => {
                                ui.weak(localization.text(MessageId::ExportStateWaiting));
                            }
                            (GalleryPhotoState::Failed, problem) => {
                                // The Hub's reason is raw; only the fallback is app-owned.
                                let fallback = localization.text(MessageId::ExportStateFailed);
                                let text = problem.as_deref().unwrap_or(fallback.as_str());
                                let color = ui.visuals().error_fg_color;
                                ui.add(
                                    egui::Label::new(egui::RichText::new(text).color(color))
                                        .truncate(),
                                );
                            }
                            _ => {}
                        }
                    });
                });
            }
        });
    action
}

impl LumenarkApp {
    pub(crate) fn open_galleries(&mut self, ctx: &egui::Context) {
        self.galleries.window.is_open = true;
        self.galleries.window.problem = None;
        self.library.feedback.check();
        self.ask_for_shares(ctx);
    }

    /// Galleries that were made on other computers are only known to the Hub.
    fn ask_for_shares(&mut self, ctx: &egui::Context) {
        if self.settings.collaboration.hub.is_active() && !self.galleries.window.is_busy {
            self.run_gallery_request(ctx, GalleryResult::Shares, |hub| async move {
                hub.shares().await
            });
        }
    }

    fn run_gallery_request<T, F>(
        &mut self,
        ctx: &egui::Context,
        to_result: impl FnOnce(Result<T, TaskError>) -> GalleryResult + Send + 'static,
        work: impl FnOnce(HubConnection) -> F,
    ) where
        T: Send + 'static,
        F: Future<Output = Result<T, HubError>> + Send + 'static,
    {
        let window = &mut self.galleries.window;
        window.problem = None;
        let hub = match self.hub_connection() {
            Some(Ok(hub)) => hub,
            Some(Err(e)) => {
                let (id, args) = hub_error_message(&e);
                let problem =
                    StatusMessage::localized(&self.localization, id, &args.as_args(), true);
                self.galleries.window.problem = Some(problem);
                return;
            }
            None => {
                let problem = StatusMessage::localized(
                    &self.localization,
                    MessageId::LibraryConnectHub,
                    &MessageArgs::new(),
                    true,
                );
                self.galleries.window.problem = Some(problem);
                return;
            }
        };
        self.galleries.window.is_busy = true;
        let work = work(hub);
        self.tasks.run_async(
            ctx,
            async move { work.await.map_err(TaskError::from) },
            move |result| TaskResult::Gallery(to_result(result)),
        );
    }

    pub(crate) fn finish_gallery_request(&mut self, result: GalleryResult) {
        self.galleries.window.is_busy = false;
        match result {
            GalleryResult::Shares(Ok(shares)) => {
                self.galleries.window.others = shares;
            }
            GalleryResult::Changed {
                gallery,
                terms,
                result: Ok(()),
            } => self.store_terms(gallery, terms),
            GalleryResult::Ended {
                gallery,
                result: Ok(()),
            } => {
                self.change_gallery(gallery, |gallery| {
                    gallery.state = GalleryState::Ended;
                    gallery.problem = None;
                });
                self.show_message(MessageId::GalleryStatusEnded, &MessageArgs::new());
            }
            GalleryResult::ShareEnded {
                share,
                result: Ok(()),
            } => {
                let others = &mut self.galleries.window.others;
                others.retain(|other| other.id != share);
            }
            GalleryResult::TakenOut {
                gallery,
                image,
                result: Ok(()),
            } => self.store_in_catalog(|catalog| catalog.remove_gallery_photo(gallery, image)),
            GalleryResult::Shares(Err(e))
            | GalleryResult::Changed { result: Err(e), .. }
            | GalleryResult::Ended { result: Err(e), .. }
            | GalleryResult::ShareEnded { result: Err(e), .. }
            | GalleryResult::TakenOut { result: Err(e), .. } => {
                let e = to_hub_error(e);
                let (id, args) = hub_error_message(&e);
                let problem =
                    StatusMessage::localized(&self.localization, id, &args.as_args(), true);
                self.galleries.window.problem = Some(problem);
                if e == HubError::KeyRefused && self.settings.collaboration.hub.is_connected {
                    self.lose_hub_access();
                }
            }
        }
    }

    fn store_terms(&mut self, gallery: Uuid, terms: NewTerms) {
        self.change_gallery(gallery, |gallery| {
            gallery.rights = terms.rights;
            gallery.brings_back = terms.brings_back;
            gallery.expires_at = terms.expires_at;
        });
    }

    fn change_gallery(&mut self, id: Uuid, change: impl FnOnce(&mut Gallery)) {
        self.store_in_catalog(|catalog| catalog.change_gallery(id, change));
    }

    fn store_in_catalog(
        &mut self,
        change: impl FnOnce(&Catalog) -> Result<(), lumenark_catalog::CatalogError>,
    ) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        if let Err(e) = change(catalog) {
            self.show_message_error(MessageId::ErrorGalleryStoreChange, &e);
        }
        self.galleries.check();
    }

    pub(crate) fn ui_galleries(&mut self, ctx: &egui::Context) {
        if !self.galleries.window.is_open {
            return;
        }
        let server = self.hub_server();
        let localization = self.localization.clone();
        let mut is_open = true;
        let mut action = None;
        let window = egui::Window::new(localization.text(MessageId::GalleryWindowTitle))
            // The title is display-only; this permanent salt preserves the
            // window identity (position and state) when its translation
            // changes. It matches the legacy English title that egui used as
            // the identity source.
            .id(egui::Id::unique("Galleries"))
            .open(&mut is_open)
            .collapsible(false)
            .default_width(560.0);
        centered(window, ctx).show(ctx, |ui| {
            let galleries = &self.galleries;
            let page = &galleries.window;
            if galleries.shown.is_empty() {
                ui.label(localization.text(MessageId::GalleryNoGalleries));
                ui.weak(localization.text(MessageId::GalleryNoGalleriesHint));
            }
            if let Some(problem) = &page.problem {
                ui.colored_label(ui.visuals().error_fg_color, problem.text());
            }
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.6)
                .show(ui, |ui| {
                    for (index, shown) in galleries.shown.iter().enumerate() {
                        let id = shown.gallery.id;
                        if index > 0 {
                            ui.separator();
                        }
                        let is_here = Some(&shown.gallery.server) == server.as_ref();
                        ui.push_id(id, |ui| {
                            if !is_here {
                                let args = MessageArgs::new()
                                    .with("server", shown.gallery.server.as_str());
                                ui.weak(localization.format(MessageId::GalleryOnServer, &args));
                            }
                            ui.add_enabled_ui(is_here && !page.is_busy, |ui| {
                                let clicked =
                                    ui_gallery(ui, shown, page.expanded == Some(id), &localization);
                                action = action.take().or(clicked);
                            });
                        });
                    }
                    let clicked = self.ui_other_shares(ui, &localization);
                    action = action.take().or(clicked);
                });
            if page.is_busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(localization.text(MessageId::LibraryWaitingForHub));
                });
            }
        });
        self.galleries.window.is_open = is_open;
        if let Some(action) = action {
            self.run_gallery_action(action);
        }
        self.ui_gallery_question(ctx);
        self.ui_gallery_terms(ctx);
    }

    /// Links of galleries that are not in this catalog.
    fn ui_other_shares(&self, ui: &mut egui::Ui, localization: &Localizer) -> Option<Action> {
        let galleries = &self.galleries;
        let is_known = |share: &HubShare| {
            let mut known = galleries.list();
            known.any(|gallery| gallery.collection == Some(share.collection))
        };
        let others = galleries.window.others.iter();
        let others: Vec<_> = others.filter(|share| !is_known(share)).collect();
        if others.is_empty() {
            return None;
        }
        let mut action = None;
        ui.separator();
        ui.strong(localization.text(MessageId::GalleryOtherComputers));
        ui.weak(localization.text(MessageId::GalleryOtherComputersHint));
        for share in others {
            ui.push_id(share.id, |ui| {
                ui.horizontal(|ui| {
                    let created = shown_date(share.created_at);
                    let ends = shown_date(share.expires_at);
                    let args = MessageArgs::new()
                        .with("created", created.as_str())
                        .with("ends", ends.as_str());
                    ui.label(localization.format(MessageId::GalleryShareDates, &args));
                    let button = egui::Button::new(localization.text(MessageId::GalleryEndLink));
                    let button = ui.add_enabled(!galleries.window.is_busy, button);
                    if button.clicked() {
                        action = Some(Action::Ask(Question::EndShare(share.id)));
                    }
                });
            });
        }
        action
    }

    fn run_gallery_action(&mut self, action: Action) {
        match action {
            Action::Continue(id) => self.continue_gallery(id),
            Action::Retry(id) => {
                self.store_in_catalog(|catalog| catalog.retry_gallery_photos(id));
                self.continue_gallery(id);
            }
            Action::Pause(id) => self.pause_publishing(id),
            Action::Edit(id) => {
                if let Some(shown) = self.galleries.find(id) {
                    let terms = Terms::of(&shown.gallery);
                    self.galleries.window.editing = Some((id, terms));
                }
            }
            Action::Ask(question) => self.galleries.window.question = Some(question),
            Action::Expand(id) => self.galleries.window.expanded = id,
        }
    }

    fn continue_gallery(&mut self, id: Uuid) {
        self.change_gallery(id, |gallery| {
            // The user can have ended it meanwhile.
            if gallery.state != GalleryState::Ended {
                gallery.state = GalleryState::Publishing;
                gallery.problem = None;
            }
        });
    }

    fn ui_gallery_question(&mut self, ctx: &egui::Context) {
        let Some(question) = &self.galleries.window.question else {
            return;
        };
        let localization = &self.localization;
        let (title, text, accept) = match question {
            Question::End { name, .. } => (
                localization.format(
                    MessageId::GalleryQuestionEndTitle,
                    &MessageArgs::new().with("name", name.as_str()),
                ),
                localization.text(MessageId::GalleryQuestionEndBody),
                localization.text(MessageId::GalleryQuestionEndAccept),
            ),
            Question::EndShare(_) => (
                localization.text(MessageId::GalleryQuestionEndShareTitle),
                localization.text(MessageId::GalleryQuestionEndShareBody),
                localization.text(MessageId::GalleryQuestionEndShareAccept),
            ),
            Question::TakeOut { .. } => (
                localization.text(MessageId::GalleryQuestionTakeOutTitle),
                localization.text(MessageId::GalleryQuestionTakeOutBody),
                localization.text(MessageId::GalleryQuestionTakeOutAccept),
            ),
        };
        let Some(answer) = ui_confirm_localized(ctx, localization, &title, &text, &accept) else {
            return;
        };
        let question = self.galleries.window.question.take();
        let Some(question) = question.filter(|_| answer) else {
            return;
        };
        match question {
            Question::End { gallery, .. } => self.end_gallery(ctx, gallery),
            Question::EndShare(share) => self.run_gallery_request(
                ctx,
                move |result| GalleryResult::ShareEnded { share, result },
                move |hub| async move { hub.end_share(share).await },
            ),
            Question::TakeOut { gallery, image } => self.take_out(ctx, gallery, image),
        }
    }

    fn end_gallery(&mut self, ctx: &egui::Context, id: Uuid) {
        // Otherwise, it could create the link at the same time.
        self.pause_publishing(id);
        let shown = self.galleries.find(id);
        let Some(collection) = shown.and_then(|shown| shown.gallery.collection) else {
            // The Hub does not know it yet.
            self.change_gallery(id, |gallery| gallery.state = GalleryState::Ended);
            return;
        };
        self.run_gallery_request(
            ctx,
            move |result| GalleryResult::Ended {
                gallery: id,
                result,
            },
            move |hub| async move { hub.end_gallery(collection).await },
        );
    }

    fn take_out(&mut self, ctx: &egui::Context, gallery: Uuid, image: ImageId) {
        let photos = self.galleries.find(gallery).map(|shown| &shown.photos);
        let mut photos = photos.into_iter().flatten();
        let photo = photos.find(|photo| photo.image == image);
        let Some(photo) = photo.and_then(|photo| photo.photo) else {
            self.store_in_catalog(|catalog| catalog.remove_gallery_photo(gallery, image));
            return;
        };
        self.run_gallery_request(
            ctx,
            move |result| GalleryResult::TakenOut {
                gallery,
                image,
                result,
            },
            move |hub| async move { hub.take_out_of_gallery(photo).await },
        );
    }

    /// The dialog for what visitors may do later.
    fn ui_gallery_terms(&mut self, ctx: &egui::Context) {
        let Some((id, terms)) = &mut self.galleries.window.editing else {
            return;
        };
        let id = *id;
        let localization = self.localization.clone();
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("gallery terms")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(localization.text(MessageId::GalleryChangeTitle));
            ui.add_space(4.0);
            terms.ui(ui, &localization);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let expires_at = terms.expires_at();
                let button = egui::Button::new(localization.text(MessageId::ActionSave));
                if ui.add_enabled(expires_at.is_some(), button).clicked() {
                    answer = expires_at.map(|expires_at| {
                        Some(NewTerms {
                            rights: terms.rights,
                            brings_back: terms.brings_back,
                            expires_at,
                        })
                    });
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    .clicked()
                {
                    answer = Some(None);
                }
            });
        });
        if modal.should_close() {
            answer = Some(None);
        }
        let Some(answer) = answer else {
            return;
        };
        self.galleries.window.editing = None;
        let (Some(terms), Some(shown)) = (answer, self.galleries.find(id)) else {
            return;
        };
        let Some(share) = shown.gallery.share else {
            // The link is created with this.
            self.store_terms(id, terms);
            return;
        };
        self.run_gallery_request(
            ctx,
            move |result| GalleryResult::Changed {
                gallery: id,
                terms,
                result,
            },
            move |hub| async move {
                hub.change_share(share, terms.rights, terms.expires_at)
                    .await
            },
        );
    }
}
