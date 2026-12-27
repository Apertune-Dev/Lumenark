//! The window with shared projects, and the questions before sharing one or stopping it.

use eframe::egui;
use lumenark_catalog::SharedProject;
use lumenark_core::{FolderId, ImageId, MemberRights};
use lumenark_services::{HubConnection, HubError, HubProject};
use uuid::Uuid;

use crate::app::LumenarkApp;
use crate::library::sidebar::{Node, ui_confirm, ui_confirm_with};
use crate::library::view::photo_count;
use crate::settings::hub_settings::to_hub_error;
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
}

#[derive(Default)]
pub(super) struct ProjectWindow {
    is_open: bool,
    /// What the Hub has.
    projects: Vec<HubProject>,
    question: Option<Question>,
    /// A request runs, so nothing can be changed. All have a time limit.
    is_busy: bool,
    problem: Option<String>,
}

enum Action {
    Show(FolderId),
    Decide(Uuid),
    Retry(Uuid),
    Ask(Question),
    Join(HubProject),
}

fn rights_name(rights: MemberRights) -> &'static str {
    match rights {
        MemberRights::Owner => "Yours",
        MemberRights::Edit => "You can edit",
        MemberRights::CommentAndRate => "You can comment and rate",
        MemberRights::View => "You can view",
    }
}

impl LumenarkApp {
    pub(crate) fn open_shared_projects(&mut self, ctx: &egui::Context) {
        let window = &mut self.library.shared.window;
        window.is_open = true;
        window.problem = None;
        self.list_hub_projects(ctx);
    }

    fn list_hub_projects(&mut self, ctx: &egui::Context) {
        if self.library.shared.can_share && !self.library.shared.window.is_busy {
            self.run_shared_request(ctx, SharedResult::Listed, |hub| async move {
                hub.projects().await
            });
        }
    }

    fn run_shared_request<T, F>(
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
                self.library.shared.window.problem = Some(e.to_string());
                return;
            }
            None => {
                let text = "Connect to the Hub first, in Settings on the page Collaboration";
                self.library.shared.window.problem = Some(text.into());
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
            | SharedResult::Created { result: Err(e), .. }
            | SharedResult::Deleted { result: Err(e), .. } => e,
        };
        // The window can be closed while a project is shared from the sidebar.
        self.library.shared.window.is_open = true;
        self.library.shared.window.problem = Some(to_hub_error(e).to_string());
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
            Ok(()) => self.show_status(format!("“{}” is shared", project.name)),
            Err(e) => {
                self.show_error("Failed to share the project", &e);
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
            Ok(()) => self.show_status("The project is not shared any more on this computer"),
            Err(e) => self.show_error("Failed to stop sharing", &e),
        }
        self.library.shared.check();
        self.refresh_catalog_info();
    }

    fn join_shared_project(&mut self, project: &HubProject) {
        let (Some(server), Some(catalog)) = (self.hub_server(), &self.catalog) else {
            return;
        };
        let name = project.name.trim();
        let name = if name.is_empty() { "Shared" } else { name };
        let (rights, has_originals) = (project.rights, project.has_originals);
        match catalog.join_project(name, project.id, &server, rights, has_originals) {
            Ok(_) => self.show_status(format!("Receiving “{name}”")),
            Err(e) => self.show_error("Failed to add the project", &e),
        }
        self.library.shared.check();
        self.refresh_catalog_info();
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
        if !self.library.shared.window.is_open {
            return;
        }
        let mut is_open = true;
        let mut action = None;
        let window = egui::Window::new("Shared projects")
            .open(&mut is_open)
            .collapsible(false)
            .default_width(480.0);
        centered(window, ctx).show(ctx, |ui| {
            if let Some(problem) = &self.library.shared.window.problem {
                ui.colored_label(ui.visuals().error_fg_color, problem);
            }
            egui::ScrollArea::vertical()
                .max_height(ctx.content_rect().height() * 0.6)
                .show(ui, |ui| {
                    ui.strong("On this computer");
                    if self.library.shared.list.is_empty() {
                        ui.weak("None. To share a project, choose “Share…” in its menu.");
                    }
                    for project in &self.library.shared.list {
                        let clicked = ui.push_id(project.id, |ui| self.ui_project(ui, project));
                        action = action.take().or(clicked.inner);
                    }
                    let clicked = self.ui_other_projects(ui);
                    action = action.take().or(clicked);
                });
            if self.library.shared.window.is_busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.label("Waiting for the Hub…");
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
            None => {}
        }
    }

    fn ui_project(&self, ui: &mut egui::Ui, project: &SharedProject) -> Option<Action> {
        let shared = &self.library.shared;
        let node = Node::Folder(project.folder);
        let mut action = None;
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            ui.label(self.library.tree_of(node).path(node));
            ui.weak(rights_name(project.rights));
        });
        ui.weak(shared.sign_of(project).1);
        let too_large = shared
            .status
            .as_ref()
            .and_then(|s| s.too_large.get(&project.id));
        if let Some(photos) = too_large {
            let text = format!(
                "{} cannot be sent, because the Hub does not take files of this size",
                photo_count(photos.len())
            );
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }
        ui.horizontal(|ui| {
            if ui.button("Show photos").clicked() {
                action = Some(Action::Show(project.folder));
            }
            let conflicts = shared.counts.get(&project.id).map_or(0, |c| c.conflicts);
            if conflicts > 0 && ui.button("Decide…").clicked() {
                action = Some(Action::Decide(project.id));
            }
            if project.has_ended {
                if ui.button("Keep as a normal project…").clicked() {
                    action = Some(Action::Ask(Question::Keep(project.id)));
                }
                return;
            }
            if self.has_sync_problem(project.id) && ui.button("Try again").clicked() {
                action = Some(Action::Retry(project.id));
            }
            let can_ask = !shared.window.is_busy;
            let stop = ui.add_enabled(can_ask, egui::Button::new("Stop sharing…"));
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
        let shared = &self.library.shared;
        ui.add_space(8.0);
        ui.strong("Only in the Hub");
        if !shared.can_share {
            ui.weak("Connect to the Hub first, in Settings on the page Collaboration.");
            return None;
        }
        let is_here = |id| shared.list.iter().any(|project| project.id == id);
        let others = shared.window.projects.iter();
        let others: Vec<_> = others.filter(|project| !is_here(project.id)).collect();
        if others.is_empty() && !shared.window.is_busy {
            ui.weak("None. Projects that you share on another computer appear here.");
        }
        let mut action = None;
        for project in others {
            ui.push_id(project.id, |ui| {
                ui.horizontal(|ui| {
                    ui.label(&project.name);
                    ui.weak(rights_name(project.rights));
                    if ui.button("Add to this computer").clicked() {
                        action = Some(Action::Join(project.clone()));
                    }
                });
            });
        }
        action
    }

    fn ui_shared_question(&mut self, ctx: &egui::Context) {
        let Some(mut question) = self.library.shared.window.question.take() else {
            return;
        };
        let answer = match &mut question {
            Question::Share {
                folder,
                has_originals,
            } => {
                let node = Node::Folder(*folder);
                let name = self.library.tree_of(node).path(node);
                let photos = self.library.counts.nodes.get(&node).copied();
                let server = self.hub_server().unwrap_or_default();
                let text = format!(
                    "{} with their edits, ratings, keywords, descriptions, locations, and comments \
                     are sent to {server}, and later changes as well. Whoever runs this Hub can \
                     see them.",
                    photo_count(photos.unwrap_or_default())
                );
                ui_confirm_with(ctx, &format!("Share “{name}”?"), &text, "Share", |ui| {
                    ui.add_space(4.0);
                    ui.toggle(has_originals, "Send original files");
                    ui.weak(if *has_originals {
                        "Others can edit the photos, and see all edits right away."
                    } else {
                        "Others only get smaller pictures, which they can rate and describe."
                    });
                    ui.weak("Files are sent while Lumenark is open on this computer.");
                })
            }
            Question::Stop {
                project,
                for_everybody,
            } => {
                let mut projects = self.library.shared.list.iter();
                let project = projects.find(|other| other.id == *project);
                let is_owner = project.is_some_and(|p| p.rights == MemberRights::Owner);
                let text = "It becomes a normal project on this computer, with all photos and \
                            edits. Changes that were not sent yet stay here only.";
                let without = self.library.shared.awaited.values();
                let id = project.map(|project| project.id);
                let without = without.filter(|photo| Some(photo.project) == id).count();
                let text = &match without {
                    0 => text.to_string(),
                    count => format!(
                        "{text}\n\nThe originals of {} are not on this computer. They will not \
                         arrive any more, and there is no preview of them after this.",
                        photo_count(count)
                    ),
                };
                ui_confirm_with(ctx, "Stop sharing?", text, "Stop sharing", |ui| {
                    if is_owner {
                        ui.add_space(4.0);
                        ui.toggle(for_everybody, "For everybody");
                        ui.weak("Others keep what they have, but get no more changes.");
                    }
                })
            }
            Question::Keep(_) => ui_confirm(
                ctx,
                "Keep it as a normal project?",
                "All photos and edits stay. It is not connected with the shared project any more.",
                "Keep",
            ),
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
                    return self.show_error("Failed to save the edits", &e);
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
            Question::Stop { project, .. } | Question::Keep(project) => {
                self.stop_sharing_here(project);
            }
        }
    }
}
