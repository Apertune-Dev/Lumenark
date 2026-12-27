//! Projects that other computers have as well, through a Lumenark Hub (ADR-056).
//!
//! `lumenark-services` syncs them in the background. This starts and stops that, and shows what is
//! different after it. [`window`] has the list of projects, and [`conflicts`] the decisions.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use chrono::Utc;
use eframe::egui;
use lumenark_catalog::{
    AwaitedPhoto, Catalog, CatalogError, RemovedPhoto, SharedCounts, SharedProject,
};
use lumenark_core::{FolderId, ImageId, MemberRights, PhotoFilter, Place};
use lumenark_services::{
    FeedbackNews, HubError, ProjectState, ProjectWatch, SyncReport, WatchStatus,
};
use uuid::Uuid;

use crate::app::{LumenarkApp, shared_files_path};
use crate::library::sidebar::Node;
use crate::library::view::{PhotoAction, photo_count};

mod conflicts;
mod members;
mod preview;
mod sign;
mod window;

use conflicts::ConflictWindow;
use members::MemberWindow;
use preview::LargePreview;
pub(crate) use preview::NEEDS_ORIGINAL;
pub(crate) use sign::{SIGN_SIZE, Sign, ui_sign};
use window::ProjectWindow;
pub use window::SharedResult;

#[derive(Default)]
pub(crate) struct SharedProjects {
    pub list: Vec<SharedProject>,
    counts: HashMap<Uuid, SharedCounts>,
    /// Photos that somebody else removed.
    removed: HashMap<ImageId, RemovedPhoto>,
    /// Photos whose original is not here.
    awaited: HashMap<ImageId, AwaitedPhoto>,
    large: Option<LargePreview>,
    /// Photos with edits of a newer version.
    newer: HashSet<ImageId>,
    /// Photos that the user may not change completely.
    limited: HashMap<ImageId, MemberRights>,
    is_loaded: bool,
    /// Runs while the Hub is on and has one of the projects.
    watch: Option<RunningWatch>,
    /// Of the watch, as of this frame.
    status: Option<WatchStatus>,
    /// Whether there is a Hub to ask.
    is_connected: bool,
    /// Whether the user can share own projects, because the Hub is theirs.
    can_share: bool,
    window: ProjectWindow,
    conflicts: ConflictWindow,
    members: MemberWindow,
}

struct RunningWatch {
    server: String,
    /// `None` if it did not start.
    watch: Option<ProjectWatch>,
}

impl SharedProjects {
    /// Read everything again, because something may have changed.
    pub fn check(&mut self) {
        self.is_loaded = false;
    }

    /// Close the connection to the catalog, for example because a backup replaces it.
    pub fn stop(&mut self) {
        self.watch = None;
        self.status = None;
    }

    pub fn can_share(&self) -> bool {
        self.can_share
    }

    pub fn of_folder(&self, folder: FolderId) -> Option<&SharedProject> {
        self.list.iter().find(|project| project.folder == folder)
    }

    /// What the user may do with a photo.
    pub fn rights_for(&self, photo: ImageId) -> MemberRights {
        self.limited
            .get(&photo)
            .copied()
            .unwrap_or(MemberRights::Owner)
    }

    /// The least that the user may do with all of these photos.
    pub fn rights_for_all(&self, photos: &[ImageId]) -> MemberRights {
        let mut rights = MemberRights::Owner;
        for photo in photos.iter().filter(|_| !self.limited.is_empty()) {
            match self.rights_for(*photo) {
                MemberRights::View => return MemberRights::View,
                MemberRights::CommentAndRate => rights = MemberRights::CommentAndRate,
                MemberRights::Edit | MemberRights::Owner => {}
            }
        }
        rights
    }

    /// The state of a project, and what the user should know about it.
    pub fn sign_of(&self, project: &SharedProject) -> (Sign, String) {
        let counts = self.counts.get(&project.id).copied().unwrap_or_default();
        let is_here = |running: &RunningWatch| running.server == project.server;
        let is_running = self.watch.as_ref().is_some_and(is_here);
        let status = self.status.as_ref().filter(|_| is_running);
        sign::sign_of(project, counts, status)
    }

    fn load(&mut self, catalog: &Catalog) -> Result<(), CatalogError> {
        self.is_loaded = true;
        self.list = catalog.shared_projects()?;
        if self.list.is_empty() {
            self.counts.clear();
            self.removed.clear();
            self.awaited.clear();
            self.newer.clear();
            self.limited.clear();
            return Ok(());
        }
        self.counts = catalog.shared_counts()?;
        self.removed = catalog.removed_by_others()?;
        self.awaited = catalog.awaited_photos()?;
        self.newer = catalog.photos_with_newer_edits()?;
        self.limited = catalog.limited_photos()?;
        Ok(())
    }
}

impl LumenarkApp {
    /// Sync in the background, and show what others changed. Called for every frame.
    pub(crate) fn update_shared_projects(&mut self, ctx: &egui::Context) {
        self.load_shared_projects();
        self.run_project_watch(ctx);
        let editing = self.session.as_ref().map(|s| s.image_ref().id);
        let is_editing = self.has_unsaved_edits() || self.is_any_pointer_down(ctx);
        let shared = &mut self.library.shared;
        let Some(watch) = shared
            .watch
            .as_ref()
            .and_then(|running| running.watch.as_ref())
        else {
            return;
        };
        watch.set_editing(editing.filter(|_| is_editing));
        let status = watch.status();
        let reports: Vec<_> = std::iter::from_fn(|| watch.next_report()).collect();
        let news = watch.take_feedback_news();
        if shared.status.as_ref() != Some(&status) {
            shared.is_loaded = false;
            shared.status = Some(status);
        }
        if news != FeedbackNews::default()
            && self.library.feedback.tell(&news, self.galleries.list())
        {
            ctx.request_repaint();
        }
        for report in reports {
            self.show_sync_report(ctx, &report);
        }
        let status = self.library.shared.status.as_ref();
        if status.is_some_and(|s| s.has_stopped && s.problem == Some(HubError::KeyRefused)) {
            self.library.shared.stop();
            self.lose_hub_access();
        }
    }

    fn load_shared_projects(&mut self) {
        if self.library.shared.is_loaded {
            return;
        }
        let Some(catalog) = &self.catalog else {
            return;
        };
        if let Err(e) = self.library.shared.load(catalog) {
            self.show_error("Failed to read the shared projects", &e);
        }
        self.reload_conflicts();
    }

    /// Start or stop syncing, depending on the settings, the projects, and the galleries.
    fn run_project_watch(&mut self, ctx: &egui::Context) {
        let hub = self.hub_connection().and_then(Result::ok);
        let shared = &mut self.library.shared;
        shared.is_connected = hub.is_some();
        shared.can_share = hub.is_some() && !self.settings.collaboration.hub.is_guest;
        let hub = hub.filter(|hub| {
            let mut projects = shared.list.iter();
            let mut galleries = self.galleries.list();
            projects.any(|project| project.server == hub.server() && !project.has_ended)
                || galleries.any(|gallery| {
                    gallery.server == hub.server() && gallery.can_have_feedback(Utc::now())
                })
        });
        let running = shared.watch.as_ref().map(|running| running.server.as_str());
        if running == hub.as_ref().map(|hub| hub.server()) {
            return;
        }
        shared.stop();
        let (Some(hub), Some(catalog)) = (hub, &self.catalog) else {
            return;
        };
        let server = hub.server().to_string();
        let ctx = ctx.clone();
        let on_change = move || ctx.request_repaint();
        let runtime = self.tasks.runtime();
        let renderer = Arc::clone(&self.renderer);
        match ProjectWatch::start(
            catalog,
            hub,
            shared_files_path(),
            renderer,
            runtime,
            on_change,
        ) {
            Ok(watch) => {
                let watch = Some(watch);
                self.library.shared.watch = Some(RunningWatch { server, watch });
            }
            Err(e) => {
                let watch = None;
                self.library.shared.watch = Some(RunningWatch { server, watch });
                self.show_error("Shared projects are not synced", &e);
            }
        }
    }

    fn show_sync_report(&mut self, ctx: &egui::Context, report: &SyncReport) {
        let photos: Vec<_> = report.changes.images.iter().copied().map(ImageId).collect();
        if !report.deleted.is_empty() {
            return self.show_deleted_photos(report);
        }
        if report.is_files {
            return self.show_received_files(ctx, &photos);
        }
        self.show_changes_of_others(&photos);
        let mut projects = self.library.shared.list.iter();
        let project = projects.find(|project| project.id == report.project);
        let folder = project.map(|project| Node::Folder(project.folder));
        let name = folder.map_or_else(String::new, |node| self.library.tree_of(node).path(node));
        if self.shown_error().is_some() {
            return;
        }
        if report.has_ended {
            self.show_status(format!(
                "You have no access to “{name}” any more. It stays on this computer until you \
                 delete it"
            ));
        } else if !photos.is_empty() {
            let count = photo_count(photos.len());
            self.show_status(format!("Received changes of {count} in “{name}”"));
        }
    }

    /// The files of photos went to the trash, because somebody removed them for everyone.
    fn show_deleted_photos(&mut self, report: &SyncReport) {
        self.library.shared.check();
        self.forget_deleted_photos(&report.deleted);
        if self.shown_error().is_none() {
            self.show_status(format!(
                "Somebody removed {} for everyone. The files are in the trash",
                photo_count(report.deleted.len())
            ));
        }
    }

    /// Show the library and these photos as they are in the catalog now.
    fn show_changes_of_others(&mut self, photos: &[ImageId]) {
        for id in photos {
            self.library.thumbnails.invalidate(*id);
        }
        if !photos.is_empty() {
            self.assistants.expect_other_edits();
        }
        self.library.shared.check();
        // Before thumbnails are requested, which would report files that have not arrived.
        self.load_shared_projects();
        self.refresh_catalog_info();
    }

    /// Render what the user should know about a photo of a shared project.
    pub(crate) fn ui_shared_photo(&mut self, ui: &mut egui::Ui, photo: ImageId) {
        self.ui_newer_edits(ui, photo);
        self.ui_limits(ui, photo);
        let Some(removed) = self.library.shared.removed.get(&photo).cloned() else {
            return;
        };
        ui.colored_label(
            ui.visuals().warn_fg_color,
            format!("{} removed this photo from the shared project", removed.by),
        );
        ui.weak("It is still on this computer. What you do with it is not sent to others.");
        ui.horizontal_wrapped(|ui| {
            let hint = "Its shared edits, ratings, and descriptions were reset";
            if removed.can_restore && ui.button("Bring back edits").on_hover_text(hint).clicked() {
                self.restore_shared_values(photo);
            }
            if ui.button("Remove here as well…").clicked() {
                self.apply_photo_action(ui.ctx(), PhotoAction::AskToRemove);
            }
        });
    }

    /// Say that a photo needs an update, if it does.
    pub(crate) fn ui_newer_edits(&self, ui: &mut egui::Ui, photo: ImageId) {
        if self.library.shared.newer.contains(&photo) {
            let text = "Somebody edited this photo with a newer version of Lumenark. Update \
                        Lumenark to see it. Until then, your edits stay on this computer.";
            ui.add(egui::Label::new(
                egui::RichText::new(text).color(ui.visuals().warn_fg_color),
            ));
        }
    }

    /// Say why most things cannot be changed, if that is so.
    pub(crate) fn ui_limits(&self, ui: &mut egui::Ui, photo: ImageId) {
        if let Some(text) = limits_text(self.library.shared.rights_for(photo)) {
            ui.weak(text);
        }
    }

    /// Whether the edits of the open photo cannot be changed.
    pub(crate) fn is_open_photo_locked(&self) -> bool {
        let photo = self.session.as_ref().map(|s| s.image_ref().id);
        photo.is_some_and(|id| !self.library.shared.rights_for(id).may_change_all())
    }

    fn restore_shared_values(&mut self, photo: ImageId) {
        if let Err(e) = self.save_edits() {
            return self.show_error("Failed to save the edits", &e);
        }
        let Some(catalog) = &self.catalog else {
            return;
        };
        if let Err(e) = catalog.restore_values(photo) {
            return self.show_error("Failed to bring the edits back", &e);
        }
        self.show_changes_of_others(&[photo]);
        self.show_status("The edits are back. You can undo them in the history");
    }

    /// What happens for others if these photos are removed. Nothing if they are not shared.
    pub(crate) fn note_for_others(&self, photos: &[ImageId]) -> Option<&'static str> {
        let shared = &self.library.shared;
        // The Hub does not let others remove photos.
        let projects = shared.list.iter();
        let projects = projects.filter(|p| !p.has_ended && p.rights.may_change_all());
        let affected = projects.filter(|project| {
            let folder = Place::Folder(project.folder);
            let inside = self.library.library.photos(folder, &PhotoFilter::default());
            let mut inside = inside.iter().filter(|id| !shared.removed.contains_key(id));
            inside.any(|id| photos.contains(id))
        });
        // Whether one of them deletes files.
        let deletes = affected.map(|project| project.deletes_files);
        deletes.reduce(|a, b| a || b).map(|deletes| {
            if deletes {
                " Others with the shared project are told, and the files that they received go to \
                 their trash."
            } else {
                " Others with a shared project are told, and their files stay as well."
            }
        })
    }

    /// Whether to tell the user more before a folder is deleted.
    pub(crate) fn is_shared_node(&self, node: Node) -> bool {
        matches!(node, Node::Folder(id) if self.library.shared.of_folder(id).is_some())
    }

    /// Show what a sign in the sidebar is about.
    pub(crate) fn open_shared_project(&mut self, ctx: &egui::Context, id: Uuid) {
        let counts = self.library.shared.counts.get(&id);
        if counts.is_some_and(|counts| counts.conflicts > 0) {
            self.open_conflicts(id);
        } else {
            self.open_shared_projects(ctx);
        }
    }

    /// Whether a project needs another try after a problem.
    fn has_sync_problem(&self, id: Uuid) -> bool {
        let shared = &self.library.shared;
        let refused = shared.counts.get(&id).map_or(0, |counts| counts.refused);
        let status = shared.status.as_ref();
        let has_failed = shared.watch.as_ref().is_some_and(|w| w.watch.is_none());
        refused > 0
            || has_failed
            || status.is_some_and(|status| {
                status.has_stopped
                    || matches!(status.projects.get(&id), Some(ProjectState::Failed(_)))
            })
    }

    fn retry_sync(&mut self, id: Uuid) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        if let Err(e) = catalog.retry_refused(id) {
            return self.show_error("Failed to try again", &e);
        }
        // A new one starts with everything.
        self.library.shared.stop();
        self.library.shared.check();
    }
}

/// What the user should know about their rights for a photo. Nothing if they can edit.
fn limits_text(rights: MemberRights) -> Option<&'static str> {
    match rights {
        MemberRights::View => Some(
            "You can only view this photo of a shared project. To edit it, create a virtual copy, \
             which others do not see, or ask the owner of the project for the permission.",
        ),
        MemberRights::CommentAndRate => Some(
            "You can comment on this photo of a shared project, and rate it. To edit it, create a \
             virtual copy, which others do not see, or ask the owner of the project for the \
             permission.",
        ),
        MemberRights::Edit | MemberRights::Owner => None,
    }
}
