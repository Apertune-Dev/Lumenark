//! The window with shared projects, and the questions before sharing one or stopping it.

use eframe::egui;
use lumenark_catalog::SharedProject;
use lumenark_core::{FolderId, ImageId, MemberRights};
use lumenark_services::{
    ConnectionProblem, DeletedPhotos, HubConnection, HubError, HubMember, HubProject, PairingCode,
    SystemTrash, delete_received_photos, shared_settings,
};
use uuid::Uuid;

use crate::app::{LumenarkApp, shared_files_path};
use crate::library::sidebar::{Node, ui_confirm_localized, ui_confirm_with_localized};
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::settings::hub_settings::{hub_error_message, to_hub_error};
use crate::settings::window::centered;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi as _;

/// What the Hub answered.
pub enum SharedResult {
    /// The projects that the user has access to.
    Listed(Result<Vec<HubProject>, TaskError>),
    Created {
        folder: FolderId,
        server: String,
        result: Result<HubProject, TaskError>,
    },
    /// Nobody can sync it any more.
    Deleted {
        project: Uuid,
        result: Result<(), TaskError>,
    },
    /// A project was deleted that could not be shared after all.
    Discarded(Result<(), TaskError>),
    /// The user joined a project with a code.
    Joined(Result<HubProject, TaskError>),
    /// Who is in a project.
    Members {
        project: Uuid,
        result: Result<(HubProject, Vec<HubMember>), TaskError>,
    },
    Invited {
        project: Uuid,
        rights: MemberRights,
        result: Result<PairingCode, TaskError>,
    },
    MemberChanged {
        project: Uuid,
        result: Result<(), TaskError>,
    },
    Left {
        project: Uuid,
        deletes: bool,
        result: Result<(), TaskError>,
    },
    /// Received files are in the trash.
    PhotosDeleted {
        project: Uuid,
        result: Result<DeletedPhotos, TaskError>,
    },
    /// A preview that is shown large.
    Preview {
        photo: ImageId,
        result: Result<image::RgbaImage, TaskError>,
    },
    /// Pictures with the edits of both sides of a conflict.
    Compared {
        conflict: Uuid,
        result: Result<Vec<image::RgbaImage>, TaskError>,
    },
}

enum Question {
    Share {
        folder: FolderId,
        has_originals: bool,
    },
    Stop {
        project: Uuid,
        for_everybody: bool,
    },
    Keep(Uuid),
    /// Not be a member of a project of somebody else any more.
    Leave {
        project: Uuid,
        deletes: bool,
    },
    /// Delete what others sent, after the access has ended.
    Delete(Uuid),
}

/// A shared-project problem retained without flattening localized text.
pub(super) enum ProjectProblem {
    ConnectHub,
    /// A structured Hub error, mapped to its registered message at render time.
    Hub(HubError),
}

pub(super) fn project_problem_text(problem: &ProjectProblem, localization: &Localizer) -> String {
    match problem {
        ProjectProblem::ConnectHub => localization.text(MessageId::LibraryConnectHub),
        ProjectProblem::Hub(error) => {
            // Raw-only diagnostic variants keep the technical-details wrapper
            // so the user can identify them as untranslated diagnostics.
            // Structured variants map to their registered message.
            let raw_details = match error {
                HubError::Local(details) => Some(details.as_str()),
                HubError::Connection {
                    problem: ConnectionProblem::Raw(details),
                    ..
                } => Some(details.as_str()),
                _ => None,
            };
            if let Some(details) = raw_details {
                let args = MessageArgs::new().with(TECHNICAL_DETAILS, details);
                localization.format(MessageId::TechnicalDetails, &args)
            } else {
                let (id, args) = hub_error_message(error);
                localization.format(id, &args.as_args())
            }
        }
    }
}

#[derive(Default)]
pub(super) struct ProjectWindow {
    is_open: bool,
    /// What the Hub has.
    projects: Vec<HubProject>,
    /// A code for joining a project.
    code: String,
    question: Option<Question>,
    /// A request runs, so nothing can be changed. All have a time limit.
    is_busy: bool,
    problem: Option<ProjectProblem>,
}

enum Action {
    Show(FolderId),
    Decide(Uuid),
    Retry(Uuid),
    Ask(Question),
    Join(HubProject),
    JoinWith(String),
    Members(Uuid),
    Sync(Uuid),
    KeepRefused(Uuid),
}

impl ProjectWindow {
    /// For another window that made the request.
    pub fn take_problem(&mut self) -> Option<ProjectProblem> {
        self.problem.take()
    }

    pub fn is_busy(&self) -> bool {
        self.is_busy
    }
}

/// The stable app-side key of the rights for the select messages.
pub(super) const fn rights_key(rights: MemberRights) -> &'static str {
    match rights {
        MemberRights::Owner => "owner",
        MemberRights::Edit => "edit",
        MemberRights::CommentAndRate => "comment-and-rate",
        MemberRights::View => "view",
    }
}

fn rights_name(rights: MemberRights, localization: &Localizer) -> String {
    let args = MessageArgs::new().with("rights", rights_key(rights));
    localization.format(MessageId::LibraryRightsName, &args)
}

impl LumenarkApp {
    pub(crate) fn open_shared_projects(&mut self, ctx: &egui::Context) {
        let window = &mut self.library.shared.window;
        window.is_open = true;
        window.problem = None;
        self.list_hub_projects(ctx);
    }

    fn list_hub_projects(&mut self, ctx: &egui::Context) {
        if self.library.shared.is_connected && !self.library.shared.window.is_busy {
            self.run_shared_request(ctx, SharedResult::Listed, |hub| async move {
                hub.projects().await
            });
        }
    }

    pub(super) fn run_shared_request<T, F>(
        &mut self,
        ctx: &egui::Context,
        to_result: impl FnOnce(Result<T, TaskError>) -> SharedResult + Send + 'static,
        work: impl FnOnce(HubConnection) -> F,
    ) where
        T: Send + 'static,
        F: Future<Output = Result<T, HubError>> + Send + 'static,
    {
        let hub = match self.hub_connection() {
            Some(Ok(hub)) => hub,
            Some(Err(e)) => {
                self.library.shared.window.problem = Some(ProjectProblem::Hub(e));
                return;
            }
            None => {
                self.library.shared.window.problem = Some(ProjectProblem::ConnectHub);
                return;
            }
        };
        let window = &mut self.library.shared.window;
        window.problem = None;
        window.is_busy = true;
        let work = work(hub);
        self.tasks.run_async(
            ctx,
            async move { work.await.map_err(TaskError::from) },
            move |result| TaskResult::SharedProjects(to_result(result)),
        );
    }

    pub(crate) fn finish_shared_request(&mut self, ctx: &egui::Context, result: SharedResult) {
        if let SharedResult::Compared { conflict, result } = result {
            return self.show_compared_edits(ctx, conflict, result);
        }
        if let SharedResult::Preview { photo, result } = result {
            return self.show_large_preview(ctx, photo, result);
        }
        self.library.shared.window.is_busy = false;
        let e = match result {
            SharedResult::Members { project, result } => {
                return self.show_members(project, result);
            }
            SharedResult::Invited {
                project,
                rights,
                result,
            } => return self.show_invitation(project, rights, result),
            SharedResult::MemberChanged { project, result } => {
                return self.finish_member_change(ctx, project, result);
            }
            SharedResult::Joined(Ok(project)) => {
                let window = &mut self.library.shared.window;
                window.code.clear();
                window.projects.retain(|other| other.id != project.id);
                window.projects.push(project.clone());
                return self.join_shared_project(&project);
            }
            SharedResult::Left {
                project,
                deletes,
                result: Ok(()),
            } => return self.finish_leaving(ctx, project, deletes),
            SharedResult::PhotosDeleted { project, result } => {
                return self.finish_deleting(project, result);
            }
            SharedResult::Listed(Ok(projects)) => {
                self.library.shared.window.projects = projects;
                return;
            }
            SharedResult::Created {
                folder,
                server,
                result: Ok(project),
            } => return self.finish_sharing(ctx, folder, &server, project),
            SharedResult::Deleted {
                project,
                result: Ok(()),
            } => {
                let projects = &mut self.library.shared.window.projects;
                projects.retain(|other| other.id != project);
                return self.stop_sharing_here(project);
            }
            SharedResult::Discarded(Ok(()))
            | SharedResult::Compared { .. }
            | SharedResult::Preview { .. } => return,
            SharedResult::Listed(Err(e))
            | SharedResult::Discarded(Err(e))
            | SharedResult::Joined(Err(e))
            | SharedResult::Left { result: Err(e), .. }
            | SharedResult::Created { result: Err(e), .. }
            | SharedResult::Deleted { result: Err(e), .. } => e,
        };
        // The window can be closed while a project is shared from the sidebar.
        self.library.shared.window.is_open = true;
        self.library.shared.window.problem = Some(ProjectProblem::Hub(to_hub_error(e)));
    }

    fn finish_sharing(
        &mut self,
        ctx: &egui::Context,
        folder: FolderId,
        server: &str,
        project: HubProject,
    ) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        let has_originals = project.has_originals;
        match catalog.share_project(folder, project.id, server, has_originals) {
            Ok(()) => {
                let args = MessageArgs::new().with("name", project.name.as_str());
                self.show_message(MessageId::StatusProjectShared, &args);
            }
            Err(e) => {
                self.show_message_error(MessageId::ErrorShareProject, &e);
                // Nobody has it, so it must not stay in the Hub.
                let id = project.id;
                self.run_shared_request(ctx, SharedResult::Discarded, move |hub| async move {
                    hub.delete_project(id).await
                });
                return;
            }
        }
        self.library.shared.window.projects.push(project);
        self.library.shared.check();
    }

    fn stop_sharing_here(&mut self, project: Uuid) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        match catalog.stop_sharing(project) {
            Ok(()) => self.show_message(MessageId::StatusProjectNotShared, &MessageArgs::new()),
            Err(e) => self.show_message_error(MessageId::ErrorStopSharing, &e),
        }
        self.library.shared.check();
        self.refresh_catalog_info();
    }

    pub(crate) fn join_shared_project(&mut self, project: &HubProject) {
        let mut here = self.library.shared.list.iter();
        if here.any(|other| other.id == project.id && !other.has_ended) {
            return self.show_message(MessageId::StatusProjectAlreadyHere, &MessageArgs::new());
        }
        let (Some(server), Some(catalog)) = (self.hub_server(), &self.catalog) else {
            return;
        };
        let name = project.name.trim();
        // A default name is stored in the catalog and stays untranslated.
        let name = if name.is_empty() { "Shared" } else { name };
        let settings = shared_settings(project);
        match catalog.join_project(name, project.id, &server, settings) {
            Ok(_) => {
                let args = MessageArgs::new().with("name", name);
                self.show_message(MessageId::StatusReceivingProject, &args);
            }
            Err(e) => self.show_message_error(MessageId::ErrorAddProject, &e),
        }
        self.library.shared.check();
        self.refresh_catalog_info();
    }

    fn finish_leaving(&mut self, ctx: &egui::Context, project: Uuid, deletes: bool) {
        let window = &mut self.library.shared.window;
        window.projects.retain(|other| other.id != project);
        if !deletes {
            return self.stop_sharing_here(project);
        }
        let Some(catalog) = &self.catalog else {
            return;
        };
        // If deleting fails, the project still offers it.
        let result = catalog.end_shared_project(project);
        self.library.shared.check();
        match result {
            Ok(()) => self.delete_received(ctx, project),
            Err(e) => self.show_message_error(MessageId::ErrorLeaveProject, &e),
        }
    }

    /// Move the files that others sent to the trash in the background, and end the project.
    fn delete_received(&mut self, ctx: &egui::Context, project: Uuid) {
        if !self.may_trash_files() {
            return;
        }
        if let Err(e) = self.save_edits() {
            return self.show_service_error(MessageId::ErrorTrashSaveEdits, &e);
        }
        let Some(catalog) = &self.catalog else {
            return;
        };
        let path = catalog.path().to_path_buf();
        self.library.shared.window.is_busy = true;
        self.show_message(MessageId::StatusMovingReceivedFiles, &MessageArgs::new());
        self.tasks.run(
            ctx,
            move || delete_received_photos(&path, &shared_files_path(), project, &SystemTrash),
            move |result| {
                TaskResult::SharedProjects(SharedResult::PhotosDeleted { project, result })
            },
        );
    }

    fn finish_deleting(&mut self, project: Uuid, result: Result<DeletedPhotos, TaskError>) {
        self.library.shared.check();
        let deleted = match result {
            Ok(deleted) => deleted,
            Err(e) => {
                self.refresh_catalog_info();
                return self.show_task_error(MessageId::ErrorDeleteReceivedFiles, e.as_ref());
            }
        };
        self.forget_deleted_photos(&deleted.photos);
        if let Some(problem) = deleted.problem {
            let problem_args = crate::app::trash_problem_args(&problem);
            let args = MessageArgs::new()
                .with("count", deleted.failed)
                .with("problem-kind", problem_args.key)
                .with("problem-path", problem_args.path.as_str())
                .with("problem-other", problem_args.other.as_str())
                .with("problem-catalog-id", problem_args.catalog_id.as_str())
                .with(TECHNICAL_DETAILS, problem_args.details.as_str());
            let error = std::io::Error::other(problem.to_string());
            return self.show_message_error_with_args(
                MessageId::ErrorReceivedNotDeleted,
                &args,
                &error,
            );
        }
        let mut projects = self.library.shared.list.iter();
        let is_known = projects.any(|other| other.id == project);
        if is_known || !deleted.photos.is_empty() {
            let args = MessageArgs::new().with("count", deleted.photos.len());
            self.show_message(MessageId::StatusRemovedOthers, &args);
        }
    }

    /// Photos were deleted by something else than the library, together with their files.
    pub(super) fn forget_deleted_photos(&mut self, photos: &[ImageId]) {
        if let Some(catalog) = &self.catalog {
            // They cannot come back by undoing something.
            self.library.library.clear_undo(catalog);
        }
        self.invalidate_pending_loads();
        self.forget_removed_photos(photos);
        self.missing_files.check();
    }

    /// Exchange everything now, and try again what did not work.
    pub(crate) fn sync_project_now(&mut self, id: Uuid) {
        if self.has_sync_problem(id) {
            return self.retry_sync(id);
        }
        let running = self.library.shared.watch.as_ref();
        if let Some(watch) = running.and_then(|running| running.watch.as_ref()) {
            watch.sync_now();
        } else {
            self.show_message(MessageId::LibraryConnectHub, &MessageArgs::new());
        }
    }

    fn keep_refused_here(&mut self, id: Uuid) {
        let Some(catalog) = &self.catalog else {
            return;
        };
        match catalog.keep_refused_here(id) {
            Ok(()) => self.show_message(MessageId::StatusChangesStayHere, &MessageArgs::new()),
            Err(e) => self.show_message_error(MessageId::ErrorKeepChanges, &e),
        }
        self.library.shared.check();
    }

    /// Ask before a project of somebody else is left.
    pub(crate) fn ask_to_leave(&mut self, project: Uuid) {
        self.library.shared.window.question = Some(Question::Leave {
            project,
            deletes: false,
        });
    }

    /// Ask before a project is not synced any more.
    pub(crate) fn ask_to_stop_sharing(&mut self, project: Uuid) {
        self.library.shared.window.question = Some(Question::Stop {
            project,
            for_everybody: false,
        });
    }

    /// Ask what others get of a project before sharing it.
    pub(crate) fn ask_to_share(&mut self, folder: FolderId) {
        self.library.shared.window.question = Some(Question::Share {
            folder,
            has_originals: true,
        });
    }

    pub(crate) fn ui_shared_projects(&mut self, ctx: &egui::Context) {
        self.ui_shared_question(ctx);
        self.ui_conflicts(ctx);
        self.ui_members(ctx);
        if !self.library.shared.window.is_open {
            return;
        }
        let localization = self.localization.clone();
        let mut is_open = true;
        let mut action = None;
        let window = egui::Window::new(localization.text(MessageId::LibrarySharedProjectsTitle))
            .id(egui::Id::unique("Shared projects"))
            .open(&mut is_open)
            .collapsible(false)
            .default_width(480.0);
        centered(window, ctx).show(ctx, |ui| {
            if let Some(problem) = &self.library.shared.window.problem {
                let text = project_problem_text(problem, &localization);
                ui.colored_label(ui.visuals().error_fg_color, text);
            }
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.6)
                .show(ui, |ui| {
                    ui.strong(localization.text(MessageId::LibrarySharedOnThisComputer));
                    if self.library.shared.list.is_empty() {
                        let id = if self.library.shared.can_share() {
                            MessageId::LibrarySharedNoneCanShare
                        } else {
                            MessageId::LibrarySharedNoneCannotShare
                        };
                        ui.weak(localization.text(id));
                    }
                    for project in &self.library.shared.list {
                        let clicked = ui.push_id(project.id, |ui| self.ui_project(ui, project));
                        action = action.take().or(clicked.inner);
                    }
                    let clicked = self.ui_other_projects(ui);
                    action = action.take().or(clicked);
                    let clicked = self.ui_join_with_code(ui);
                    action = action.take().or(clicked);
                });
            if self.library.shared.window.is_busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label(localization.text(MessageId::LibraryWaitingForHub));
                });
            }
        });
        self.library.shared.window.is_open &= is_open;
        match action {
            Some(Action::Show(folder)) => {
                self.library.place = lumenark_core::Place::Folder(folder);
                self.library.refresh();
                self.set_module(crate::app::Module::Library);
            }
            Some(Action::Decide(id)) => self.open_conflicts(id),
            Some(Action::Retry(id)) => self.retry_sync(id),
            Some(Action::Ask(question)) => self.library.shared.window.question = Some(question),
            Some(Action::Join(project)) => self.join_shared_project(&project),
            Some(Action::JoinWith(code)) => {
                self.run_shared_request(ctx, SharedResult::Joined, move |hub| async move {
                    hub.accept_invitation(&code).await
                });
            }
            Some(Action::Members(id)) => self.open_members(ctx, id),
            Some(Action::Sync(id)) => self.sync_project_now(id),
            Some(Action::KeepRefused(id)) => self.keep_refused_here(id),
            None => {}
        }
    }

    fn ui_project(&self, ui: &mut egui::Ui, project: &SharedProject) -> Option<Action> {
        let localization = self.localization.clone();
        let shared = &self.library.shared;
        let node = Node::Folder(project.folder);
        let mut action = None;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(self.library.tree_of(node).path(node));
            ui.weak(rights_name(project.rights, &localization));
        });
        ui.weak(shared.sign_of(project, &localization).1);
        let too_large = shared
            .status
            .as_ref()
            .and_then(|s| s.too_large.get(&project.id));
        if let Some(photos) = too_large {
            let args = MessageArgs::new().with("count", photos.len());
            let text = localization.format(MessageId::LibrarySharedTooLarge, &args);
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }
        ui.horizontal_wrapped(|ui| {
            if ui
                .button(localization.text(MessageId::LibrarySharedShowPhotos))
                .clicked()
            {
                action = Some(Action::Show(project.folder));
            }
            let conflicts = shared.counts.get(&project.id).map_or(0, |c| c.conflicts);
            if conflicts > 0
                && ui
                    .button(localization.text(MessageId::LibrarySharedDecide))
                    .clicked()
            {
                action = Some(Action::Decide(project.id));
            }
            let can_ask = !shared.window.is_busy;
            if project.has_ended {
                let delete =
                    egui::Button::new(localization.text(MessageId::LibrarySharedDeleteReceived));
                if ui.add_enabled(can_ask, delete).clicked() {
                    action = Some(Action::Ask(Question::Delete(project.id)));
                }
                if ui
                    .button(localization.text(MessageId::LibrarySharedKeepNormal))
                    .clicked()
                {
                    action = Some(Action::Ask(Question::Keep(project.id)));
                }
                return;
            }
            if self.has_sync_problem(project.id)
                && ui
                    .button(localization.text(MessageId::ActionTryAgain))
                    .clicked()
            {
                action = Some(Action::Retry(project.id));
            }
            let refused = shared.counts.get(&project.id).map_or(0, |c| c.refused);
            let hint = localization.text(MessageId::LibrarySharedKeepOnlyHereHint);
            if refused > 0
                && ui
                    .button(localization.text(MessageId::LibrarySharedKeepOnlyHere))
                    .on_hover_text(hint)
                    .clicked()
            {
                action = Some(Action::KeepRefused(project.id));
            }
            let is_owner = project.rights == MemberRights::Owner;
            let people = if is_owner {
                localization.text(MessageId::LibraryInviteMembers)
            } else {
                localization.text(MessageId::LibraryMembers)
            };
            if ui.add_enabled(can_ask, egui::Button::new(people)).clicked() {
                action = Some(Action::Members(project.id));
            }
            if ui
                .button(localization.text(MessageId::LibrarySyncNow))
                .clicked()
            {
                action = Some(Action::Sync(project.id));
            }
            let leave = egui::Button::new(localization.text(MessageId::LibraryLeave));
            if !is_owner && ui.add_enabled(can_ask, leave).clicked() {
                action = Some(Action::Ask(Question::Leave {
                    project: project.id,
                    deletes: false,
                }));
            }
            let stop = ui.add_enabled(
                can_ask,
                egui::Button::new(localization.text(MessageId::LibraryStopSharing)),
            );
            if stop.clicked() {
                action = Some(Action::Ask(Question::Stop {
                    project: project.id,
                    for_everybody: false,
                }));
            }
        });
        action
    }

    /// Projects of the Hub that are not on this computer.
    fn ui_other_projects(&self, ui: &mut egui::Ui) -> Option<Action> {
        let localization = self.localization.clone();
        let shared = &self.library.shared;
        ui.add_space(8.0);
        ui.strong(localization.text(MessageId::LibrarySharedOnlyInHub));
        if !shared.is_connected {
            ui.weak(localization.text(MessageId::LibraryConnectHubPage));
            return None;
        }
        let is_here = |id| shared.list.iter().any(|project| project.id == id);
        let others = shared.window.projects.iter();
        let others: Vec<_> = others.filter(|project| !is_here(project.id)).collect();
        if others.is_empty() && !shared.window.is_busy {
            ui.weak(localization.text(MessageId::LibrarySharedNoneOther));
        }
        let mut action = None;
        for project in others {
            ui.push_id(project.id, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&project.name);
                    ui.weak(rights_name(project.rights, &localization));
                    if ui
                        .button(localization.text(MessageId::LibrarySharedAddToComputer))
                        .clicked()
                    {
                        action = Some(Action::Join(project.clone()));
                    }
                });
            });
        }
        action
    }

    fn ui_join_with_code(&mut self, ui: &mut egui::Ui) -> Option<Action> {
        if !self.library.shared.is_connected {
            return None;
        }
        let localization = self.localization.clone();
        ui.add_space(8.0);
        let name = ui.strong(localization.text(MessageId::LibrarySharedJoinWithCode));
        let window = &mut self.library.shared.window;
        let mut action = None;
        ui.horizontal(|ui| {
            let field = egui::TextEdit::singleline(&mut window.code);
            let field = field
                .desired_width(180.0)
                .hint_text(localization.text(MessageId::LibrarySharedCodeHint));
            let field = ui.add(field).labelled_by(name.id);
            let is_entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let can_join = !window.is_busy && !window.code.trim().is_empty();
            let join = ui.add_enabled(
                can_join,
                egui::Button::new(localization.text(MessageId::LibrarySharedJoin)),
            );
            if can_join && (join.clicked() || is_entered) {
                action = Some(Action::JoinWith(window.code.clone()));
            }
        });
        action
    }

    fn ui_shared_question(&mut self, ctx: &egui::Context) {
        let Some(mut question) = self.library.shared.window.question.take() else {
            return;
        };
        let localization = self.localization.clone();
        let answer = match &mut question {
            Question::Share {
                folder,
                has_originals,
            } => {
                let node = Node::Folder(*folder);
                let name = self.library.tree_of(node).path(node);
                let photos = self.library.counts.nodes.get(&node).copied();
                let server = self.hub_server().unwrap_or_default();
                let title = {
                    let args = MessageArgs::new().with("name", name.as_str());
                    localization.format(MessageId::LibraryShareQuestion, &args)
                };
                let text = {
                    let args = MessageArgs::new()
                        .with("count", photos.unwrap_or_default())
                        .with("server", server.as_str());
                    localization.format(MessageId::LibraryShareQuestionText, &args)
                };
                let accept = localization.text(MessageId::ActionShare);
                ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
                    ui.add_space(4.0);
                    ui.toggle(
                        has_originals,
                        localization.text(MessageId::LibraryShareSendOriginals),
                    );
                    let hint = if *has_originals {
                        localization.text(MessageId::LibraryShareOriginalsHint)
                    } else {
                        localization.text(MessageId::LibrarySharePreviewsHint)
                    };
                    ui.weak(hint);
                    ui.weak(localization.text(MessageId::LibraryShareFilesHint));
                })
            }
            Question::Stop {
                project,
                for_everybody,
            } => {
                let mut projects = self.library.shared.list.iter();
                let project = projects.find(|other| other.id == *project);
                let is_owner = project.is_some_and(|p| p.rights == MemberRights::Owner);
                let without = self.library.shared.awaited.values();
                let id = project.map(|project| project.id);
                let without = without.filter(|photo| Some(photo.project) == id).count();
                let title = localization.text(MessageId::LibraryStopSharingQuestion);
                let text = {
                    let args = MessageArgs::new()
                        .with(
                            "without-kind",
                            if without == 0 { "zero" } else { "nonzero" },
                        )
                        .with("without", without);
                    localization.format(MessageId::LibraryStopSharingText, &args)
                };
                let accept = localization.text(MessageId::LibraryStopSharingAccept);
                ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
                    if is_owner {
                        ui.add_space(4.0);
                        ui.toggle(
                            for_everybody,
                            localization.text(MessageId::LibraryStopForEverybody),
                        );
                        ui.weak(localization.text(MessageId::LibraryStopForEverybodyHint));
                    }
                })
            }
            Question::Leave { deletes, .. } => {
                let title = localization.text(MessageId::LibraryLeaveQuestion);
                let text = localization.text(MessageId::LibraryLeaveText);
                let accept = localization.text(MessageId::ActionLeave);
                ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
                    ui.add_space(4.0);
                    ui.toggle(
                        deletes,
                        localization.text(MessageId::LibraryLeaveDeleteReceived),
                    );
                    let hint = if *deletes {
                        localization.text(MessageId::LibraryLeaveDeleteHint)
                    } else {
                        localization.text(MessageId::LibraryLeaveKeepHint)
                    };
                    ui.weak(hint);
                })
            }
            Question::Delete(id) => {
                let photos = self.catalog.as_ref().map(|c| c.received_photos(*id));
                let count = photos.and_then(Result::ok).map_or(0, |photos| photos.len());
                let title = localization.text(MessageId::LibraryDeleteReceivedQuestion);
                let text = {
                    let args = MessageArgs::new().with("count", count);
                    localization.format(MessageId::LibraryDeleteReceivedText, &args)
                };
                let accept = localization.text(MessageId::ActionDelete);
                ui_confirm_localized(ctx, &localization, &title, &text, &accept)
            }
            Question::Keep(_) => {
                let title = localization.text(MessageId::LibraryKeepNormalQuestion);
                let text = localization.text(MessageId::LibraryKeepNormalText);
                let accept = localization.text(MessageId::ActionKeep);
                ui_confirm_localized(ctx, &localization, &title, &text, &accept)
            }
        };
        match answer {
            None => self.library.shared.window.question = Some(question),
            Some(false) => {}
            Some(true) => self.apply_shared_question(ctx, &question),
        }
    }

    fn apply_shared_question(&mut self, ctx: &egui::Context, question: &Question) {
        match *question {
            Question::Share {
                folder,
                has_originals,
            } => {
                // The edits of the open photo belong to it as well.
                if let Err(e) = self.save_edits() {
                    return self.show_service_error(MessageId::ErrorSaveEdits, &e);
                }
                let node = Node::Folder(folder);
                let name = self.library.tree_of(node).path(node);
                let server = self.hub_server().unwrap_or_default();
                let to_result = move |result| SharedResult::Created {
                    folder,
                    server,
                    result,
                };
                self.run_shared_request(ctx, to_result, |hub| async move {
                    hub.create_project(&name, has_originals).await
                });
            }
            Question::Stop {
                project,
                for_everybody: true,
            } => {
                let to_result = move |result| SharedResult::Deleted { project, result };
                self.run_shared_request(ctx, to_result, move |hub| async move {
                    hub.delete_project(project).await
                });
            }
            Question::Leave { project, deletes } => {
                let to_result = move |result| SharedResult::Left {
                    project,
                    deletes,
                    result,
                };
                self.run_shared_request(ctx, to_result, move |hub| async move {
                    hub.leave_project(project).await
                });
            }
            Question::Delete(project) => self.delete_received(ctx, project),
            Question::Stop { project, .. } | Question::Keep(project) => {
                self.stop_sharing_here(project);
            }
        }
    }
}
