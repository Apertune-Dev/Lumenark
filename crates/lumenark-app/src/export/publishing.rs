//! Sending photos to galleries in the background, and what the window knows about galleries.

use std::sync::Arc;
use std::time::{Duration, Instant};

use eframe::egui;
use lumenark_catalog::{Catalog, CatalogError};
use lumenark_core::{Gallery, GalleryPhoto, GalleryPhotoState, GalleryState};
use lumenark_services::{HubConnection, HubError, PublishProgress};
use uuid::Uuid;

use crate::app::LumenarkApp;
use crate::export::gallery::PublishDialog;
use crate::export::gallery_window::GalleryWindow;
use crate::labeled_progress::labeled_progress;
use crate::library::feedback::GalleryFeedback;
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::tasks::{TaskError, TaskResult};

/// A gallery with its photos.
pub(crate) struct ShownGallery {
    pub gallery: Gallery,
    pub photos: Vec<GalleryPhoto>,
    /// Number of comments, ratings, and color marks of visitors.
    pub feedback: usize,
}

impl ShownGallery {
    fn load(catalog: &Catalog, gallery: Gallery) -> Result<Self, CatalogError> {
        let photos = catalog.gallery_photos(gallery.id)?;
        let feedback = catalog.feedback_count(gallery.id)?;
        Ok(Self {
            gallery,
            photos,
            feedback,
        })
    }

    pub fn count(&self, state: GalleryPhotoState) -> usize {
        let photos = self.photos.iter();
        photos.filter(|photo| photo.state == state).count()
    }
}

struct Running {
    progress: Arc<PublishProgress>,
    server: String,
    /// What was shown last.
    revision: u64,
    gallery: Option<Uuid>,
}

/// Something about a gallery that the user should know, until they saw it.
struct Notice {
    gallery: Uuid,
    kind: NoticeKind,
    /// The raw gallery name, which the rendered message quotes.
    name: String,
    link: Option<String>,
}

/// What happened to a gallery that the user should know about.
#[derive(Clone, Copy, Debug)]
enum NoticeKind {
    Published,
    NotFinished,
}

#[derive(Default)]
pub(crate) struct Galleries {
    pub shown: Vec<ShownGallery>,
    pub dialog: Option<PublishDialog>,
    pub window: GalleryWindow,
    is_loaded: bool,
    /// Whether something may wait for being sent.
    is_checked: bool,
    running: Option<Running>,
    notice: Option<Notice>,
}

impl Galleries {
    pub fn list(&self) -> impl Iterator<Item = &Gallery> {
        self.shown.iter().map(|shown| &shown.gallery)
    }

    pub fn find(&self, id: Uuid) -> Option<&ShownGallery> {
        self.shown.iter().find(|shown| shown.gallery.id == id)
    }

    /// Read the galleries again, and send what waits.
    pub fn check(&mut self) {
        self.is_loaded = false;
        self.is_checked = false;
    }

    pub fn is_publishing(&self) -> bool {
        self.running.is_some()
    }

    /// Re-render the window's problem in a newly active catalog.
    pub(crate) fn reload_localization(&mut self, localization: &Localizer) {
        if let Some(problem) = &mut self.window.problem {
            problem.reload(localization);
        }
    }

    fn load(&mut self, catalog: &Catalog) -> Result<(), CatalogError> {
        self.is_loaded = true;
        let galleries = catalog.galleries()?.into_iter();
        let shown = galleries.map(|gallery| ShownGallery::load(catalog, gallery));
        let shown: Vec<_> = shown.collect::<Result<_, _>>()?;
        for new in &shown {
            self.notice_change(&new.gallery);
        }
        self.shown = shown;
        Ok(())
    }

    fn load_one(&mut self, catalog: &Catalog, id: Uuid) -> Result<(), CatalogError> {
        let Some(gallery) = catalog.gallery(id)? else {
            return Ok(());
        };
        self.notice_change(&gallery);
        let new = ShownGallery::load(catalog, gallery)?;
        match self.shown.iter_mut().find(|shown| shown.gallery.id == id) {
            Some(shown) => *shown = new,
            None => self.shown.insert(0, new),
        }
        Ok(())
    }

    /// Tell the user when publishing a gallery has ended.
    fn notice_change(&mut self, new: &Gallery) {
        // What was said about the last time is no longer true.
        if new.state == GalleryState::Publishing {
            self.notice.take_if(|notice| notice.gallery == new.id);
        }
        let before = self.find(new.id).map(|shown| shown.gallery.state);
        if before != Some(GalleryState::Publishing) {
            return;
        }
        let kind = match (new.state, &new.problem) {
            (GalleryState::Ready, _) => NoticeKind::Published,
            (GalleryState::Paused, Some(_)) => NoticeKind::NotFinished,
            _ => return,
        };
        self.notice = Some(Notice {
            gallery: new.id,
            kind,
            name: new.name.clone(),
            link: new
                .link
                .clone()
                .filter(|_| new.state == GalleryState::Ready),
        });
    }
}

impl LumenarkApp {
    /// Address of the connected Hub. `None` without one.
    pub(crate) fn hub_server(&self) -> Option<String> {
        let connection = self.hub_connection()?.ok()?;
        Some(connection.server().to_string())
    }

    /// `None` if the user did not connect one, or turned it off.
    pub(crate) fn hub_connection(&self) -> Option<Result<HubConnection, HubError>> {
        let hub = &self.settings.collaboration.hub;
        if !hub.is_active() {
            return None;
        }
        let connection = |address| {
            HubConnection::new(
                address,
                Arc::clone(&self.api_keys),
                hub.trusted_certificates.clone(),
            )
        };
        Some(hub.address().map(connection))
    }

    /// Send what waits, and show what happened. Called for every frame.
    pub(crate) fn update_galleries(&mut self, ctx: &egui::Context) {
        self.follow_publishing(ctx);
        if self.galleries.is_loaded && self.galleries.is_checked {
            return;
        }
        let Some(catalog) = &self.catalog else {
            return;
        };
        if !self.galleries.is_loaded
            && let Err(e) = self.galleries.load(catalog)
        {
            self.show_message_error(MessageId::ErrorGalleriesRead, &e);
            return;
        }
        if self.galleries.is_checked || self.galleries.running.is_some() {
            return;
        }
        let Some(Ok(hub)) = self.hub_connection() else {
            // Connecting a Hub checks again.
            return;
        };
        self.galleries.is_checked = true;
        let is_waiting = |gallery: &Gallery| {
            gallery.state == GalleryState::Publishing && gallery.server == hub.server()
        };
        if self.galleries.list().any(is_waiting) {
            self.start_publishing(ctx, hub);
        }
    }

    fn start_publishing(&mut self, ctx: &egui::Context, hub: HubConnection) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let progress = Arc::new(PublishProgress::default());
        self.galleries.running = Some(Running {
            progress: Arc::clone(&progress),
            server: hub.server().to_string(),
            revision: 0,
            gallery: None,
        });
        let path = catalog.path().to_path_buf();
        let renderer = Arc::clone(&self.renderer);
        let runtime = self.tasks.runtime();
        let work = move || {
            let catalog = Catalog::open(&path)?;
            hub.publish(&catalog, &renderer, &runtime, &progress)
        };
        self.tasks.run(ctx, work, TaskResult::Published);
    }

    fn follow_publishing(&mut self, ctx: &egui::Context) {
        let server = self.hub_server();
        let (Some(running), Some(catalog)) = (&mut self.galleries.running, &self.catalog) else {
            return;
        };
        if server.as_ref() != Some(&running.server) {
            // The user disconnected or turned off the Hub.
            running.progress.cancel();
        }
        ctx.request_repaint_after(Duration::from_millis(500));
        let status = running.progress.status();
        if status.revision == running.revision {
            return;
        }
        running.revision = status.revision;
        let previous = std::mem::replace(&mut running.gallery, status.gallery);
        let mut changed = vec![status.gallery];
        if previous != status.gallery {
            changed.push(previous);
        }
        for id in changed.into_iter().flatten() {
            if let Err(e) = self.galleries.load_one(catalog, id) {
                self.show_message_error(MessageId::ErrorGalleryRead, &e);
                return;
            }
        }
    }

    pub(crate) fn finish_publishing(&mut self, result: Result<(), TaskError>) {
        self.galleries.running = None;
        // The user can have published more at the last moment.
        self.galleries.check();
        if let Err(e) = result {
            self.show_task_error(MessageId::ErrorPublishingFailed, e.as_ref());
        }
    }

    /// Do not go on with this gallery until the user continues.
    pub(crate) fn pause_publishing(&mut self, id: Uuid) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        if let Err(e) = catalog.pause_gallery(id, None) {
            self.show_message_error(MessageId::ErrorPublishingStop, &e);
            return;
        }
        if let Some(running) = &self.galleries.running
            && running.progress.status().gallery == Some(id)
        {
            running.progress.cancel();
        }
        self.galleries.is_loaded = false;
    }

    /// Stop sending before the app ends. The rest is sent after the next start.
    pub(crate) fn end_publishing(&mut self) {
        if let Some(running) = &self.galleries.running {
            running.progress.cancel();
            // The task has another one until it ends, no matter how.
            while Arc::strong_count(&running.progress) > 1 {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    }

    /// The catalog is an old one from a backup. Its queue can contain what was sent long ago.
    pub(crate) fn pause_restored_galleries(&mut self) {
        self.galleries = Galleries::default();
        self.library.feedback = GalleryFeedback::default();
        if let Some(catalog) = &self.catalog
            && let Err(e) = catalog.pause_galleries()
        {
            self.show_message_error(MessageId::ErrorPublishingPauseBackup, &e);
        }
    }

    /// Render the progress in the status bar. From right to left.
    pub(crate) fn ui_publish_status(&mut self, ui: &mut egui::Ui) {
        self.ui_gallery_notice(ui);
        let Some(running) = &self.galleries.running else {
            return;
        };
        let status = running.progress.status();
        let Some(id) = status.gallery else {
            return;
        };
        let is_stopping = running.progress.is_cancelled();
        if is_stopping {
            ui.label(self.localization.text(MessageId::ExportStopping));
        } else if ui
            .small_button(self.localization.text(MessageId::GalleryStopPublishing))
            .on_hover_text(self.localization.text(MessageId::PublishingStopHint))
            .clicked()
        {
            self.pause_publishing(id);
        }
        // After a break, only the link can be missing.
        if status.total > 0 {
            let share = status.done as f32 / status.total as f32;
            let args = MessageArgs::new()
                .with("done", status.done)
                .with("total", status.total);
            let text = self
                .localization
                .format(MessageId::PublishingProgress, &args);
            labeled_progress(ui, share, 120.0, text);
        }
        match &status.waiting {
            Some(waiting) if !is_stopping => {
                let left = waiting.until.saturating_duration_since(Instant::now());
                let left = left.as_secs() + 1;
                let args = MessageArgs::new().with("seconds", left);
                ui.label(
                    self.localization
                        .format(MessageId::PublishingContinuesIn, &args),
                )
                .on_hover_text(&waiting.reason);
            }
            _ => {
                ui.label(self.localization.text(MessageId::PublishingPublishing))
                    .on_hover_text(&status.name);
            }
        }
    }

    fn ui_gallery_notice(&mut self, ui: &mut egui::Ui) {
        let Some(notice) = &self.galleries.notice else {
            return;
        };
        let id = notice.gallery;
        // Render on demand, so a newly active catalog needs no reload here.
        let args = MessageArgs::new().with("name", notice.name.as_str());
        let text = match notice.kind {
            NoticeKind::Published => self
                .localization
                .format(MessageId::PublishingNoticePublished, &args),
            NoticeKind::NotFinished => self
                .localization
                .format(MessageId::PublishingNoticeNotFinished, &args),
        };
        let link = notice.link.clone();
        let mut is_seen = ui
            .small_button("✖")
            .on_hover_text(self.localization.text(MessageId::PublishingHideMessage))
            .clicked();
        let shows = ui
            .small_button(self.localization.text(MessageId::ExportShow))
            .clicked();
        if let Some(link) = link
            && ui
                .small_button(self.localization.text(MessageId::GalleryCopyLink))
                .clicked()
        {
            ui.copy_text(link);
            is_seen = true;
        }
        ui.label(text);
        if shows {
            self.open_galleries(ui.ctx());
            self.galleries.window.show(id);
        }
        if is_seen || shows {
            self.galleries.notice = None;
        }
    }
}
