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
use crate::export::gallery::{Terms, shown_date};
use crate::export::publishing::ShownGallery;
use crate::library::sidebar::ui_confirm;
use crate::library::view::photo_count;
use crate::settings::hub_settings::to_hub_error;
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
    problem: Option<String>,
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
fn state_text(shown: &ShownGallery) -> String {
    let gallery = &shown.gallery;
    let end = shown_date(gallery.expires_at);
    match gallery.state {
        GalleryState::Publishing => {
            let waiting = shown.count(GalleryPhotoState::Waiting);
            format!("Publishing, {} left", photo_count(waiting))
        }
        GalleryState::Paused => "Not finished".into(),
        GalleryState::Ended => "The link was ended".into(),
        GalleryState::Ready if gallery.expires_at <= Utc::now() => {
            format!("The link ended on {end}")
        }
        GalleryState::Ready => format!("The link works until {end}"),
    }
}

fn ui_gallery(ui: &mut egui::Ui, shown: &ShownGallery, is_expanded: bool) -> Option<Action> {
    let gallery = &shown.gallery;
    let id = gallery.id;
    let mut action = None;
    ui.horizontal(|ui| {
        ui.strong(&gallery.name);
        ui.weak(state_text(shown));
    });
    let photos = shown.photos.len() - shown.count(GalleryPhotoState::Removed);
    let feedback = match shown.feedback {
        0 => String::new(),
        1 => " · One comment or rating".into(),
        count => format!(" · {count} comments and ratings"),
    };
    ui.label(format!(
        "{} · Visitors may: {}{feedback}",
        photo_count(photos),
        gallery.rights.name()
    ));
    if let Some(problem) = &gallery.problem {
        ui.colored_label(ui.visuals().error_fg_color, problem);
    }
    let failed = shown.count(GalleryPhotoState::Failed);
    ui.horizontal(|ui| {
        let has_ended = gallery.state == GalleryState::Ended;
        if let Some(link) = gallery.link.as_ref().filter(|_| !has_ended) {
            if ui.button("Copy link").clicked() {
                ui.copy_text(link.clone());
            }
            if ui.button("Open").clicked() {
                ui.open_url(egui::OpenUrl::new_tab(link));
            }
        }
        // Without any photo there will be no link.
        let can_continue = shown.count(GalleryPhotoState::Waiting) > 0
            || shown.photos.iter().any(|photo| photo.is_shown);
        match gallery.state {
            GalleryState::Publishing if ui.button("Stop publishing").clicked() => {
                action = Some(Action::Pause(id));
            }
            GalleryState::Paused if can_continue && ui.button("Continue").clicked() => {
                action = Some(Action::Continue(id));
            }
            _ => {}
        }
        // The link is about to be created with the current choices.
        let can_change = gallery.share.is_some() || gallery.state != GalleryState::Publishing;
        if !has_ended {
            let button = ui.add_enabled(can_change, egui::Button::new("Change…"));
            if button
                .on_hover_text("What visitors may do, and when the link ends")
                .on_disabled_hover_text("Possible once the link exists")
                .clicked()
            {
                action = Some(Action::Edit(id));
            }
            let text = if gallery.link.is_some() {
                "End link…"
            } else {
                "Give up…"
            };
            if ui.button(text).clicked() {
                let name = gallery.name.clone();
                action = Some(Action::Ask(Question::End { gallery: id, name }));
            }
        }
        let text = if is_expanded { "Hide photos" } else { "Photos" };
        if ui.button(text).clicked() {
            action = Some(Action::Expand((!is_expanded).then_some(id)));
        }
        if failed > 0
            && !has_ended
            && ui
                .button(format!("Retry {failed} failed"))
                .on_hover_text("Uses the current edits")
                .clicked()
        {
            action = Some(Action::Retry(id));
        }
    });
    if is_expanded && let Some(clicked) = ui_photos(ui, shown) {
        action = Some(clicked);
    }
    action
}

fn ui_photos(ui: &mut egui::Ui, shown: &ShownGallery) -> Option<Action> {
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
                        let button = egui::Button::new("Take out…").small();
                        if ui
                            .add_enabled(can_take_out, button)
                            .on_disabled_hover_text("Stop publishing first")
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
                                ui.weak("Waiting");
                            }
                            (GalleryPhotoState::Failed, problem) => {
                                let text = problem.as_deref().unwrap_or("Failed");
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
                self.galleries.window.problem = Some(e.to_string());
                return;
            }
            None => {
                let text = "Connect to the Hub first, in Settings on the page Collaboration";
                self.galleries.window.problem = Some(text.into());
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
                self.show_status("The gallery was ended. Visitors cannot open it any more");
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
                self.galleries.window.problem = Some(e.to_string());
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
            self.show_error("Failed to store a change of a gallery", &e);
        }
        self.galleries.check();
    }

    pub(crate) fn ui_galleries(&mut self, ctx: &egui::Context) {
        if !self.galleries.window.is_open {
            return;
        }
        let server = self.hub_server();
        let mut is_open = true;
        let mut action = None;
        let window = egui::Window::new("Galleries")
            .open(&mut is_open)
            .collapsible(false)
            .default_width(560.0);
        centered(window, ctx).show(ctx, |ui| {
            let galleries = &self.galleries;
            let page = &galleries.window;
            if galleries.shown.is_empty() {
                ui.label("No galleries yet.");
                ui.weak("Choose “Gallery” in the Export module to publish photos.");
            }
            if let Some(problem) = &page.problem {
                ui.colored_label(ui.visuals().error_fg_color, problem);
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
                                ui.weak(format!("On {}", shown.gallery.server));
                            }
                            ui.add_enabled_ui(is_here && !page.is_busy, |ui| {
                                let clicked = ui_gallery(ui, shown, page.expanded == Some(id));
                                action = action.take().or(clicked);
                            });
                        });
                    }
                    let clicked = self.ui_other_shares(ui);
                    action = action.take().or(clicked);
                });
            if page.is_busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Waiting for the Hub…");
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
    fn ui_other_shares(&self, ui: &mut egui::Ui) -> Option<Action> {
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
        ui.strong("From other computers");
        ui.weak("Their names, links, and photos are only known there.");
        for share in others {
            ui.push_id(share.id, |ui| {
                ui.horizontal(|ui| {
                    ui.label(format!(
                        "Created on {}, ends on {}",
                        shown_date(share.created_at),
                        shown_date(share.expires_at)
                    ));
                    let button = egui::Button::new("End link…");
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
        let (title, text, accept) = match question {
            Question::End { name, .. } => (
                format!("End “{name}”?"),
                "Visitors cannot open the gallery any more. This cannot be undone, but you can \
                 publish the photos again with a new link.",
                "End",
            ),
            Question::EndShare(_) => (
                "End this link?".to_string(),
                "Visitors cannot open the gallery any more. This cannot be undone.",
                "End link",
            ),
            Question::TakeOut { .. } => (
                "Take this photo out of the gallery?".to_string(),
                "Visitors do not see it any more. The photo stays in your library.",
                "Take out",
            ),
        };
        let Some(answer) = ui_confirm(ctx, &title, text, accept) else {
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
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("gallery terms")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading("Change the gallery");
            ui.add_space(4.0);
            terms.ui(ui);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                let expires_at = terms.expires_at();
                let button = egui::Button::new("Save");
                if ui.add_enabled(expires_at.is_some(), button).clicked() {
                    answer = expires_at.map(|expires_at| {
                        Some(NewTerms {
                            rights: terms.rights,
                            brings_back: terms.brings_back,
                            expires_at,
                        })
                    });
                }
                if ui.button("Cancel").clicked() {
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
