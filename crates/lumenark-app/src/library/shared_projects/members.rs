//! The window with the other people in a shared project, and invitations for more.

use std::time::{Duration, Instant};

use chrono::Local;
use eframe::egui;
use lumenark_core::MemberRights;
use lumenark_services::{HubMember, HubProject, PairingCode, shared_settings};
use uuid::Uuid;

use super::window::{ProjectProblem, SharedResult, project_problem_text, rights_key};
use crate::app::LumenarkApp;
use crate::library::sidebar::{Node, ui_confirm_localized};
use crate::localization::{Localizer, MessageArgs, MessageId};
use crate::settings::hub_settings::{grouped, to_hub_error};
use crate::settings::window::centered;
use crate::tasks::TaskError;
use crate::toggle::ToggleUi as _;

/// What can be given to others.
const CHOICES: [MemberRights; 3] = [
    MemberRights::View,
    MemberRights::CommentAndRate,
    MemberRights::Edit,
];

/// A code that somebody can join with.
struct Invitation {
    code: String,
    rights: MemberRights,
    ends_at: Instant,
}

#[derive(Default)]
pub(super) struct MemberWindow {
    /// The project that is shown. The window is closed without one.
    project: Option<Uuid>,
    /// What the Hub said about it.
    known: Option<(HubProject, Vec<HubMember>)>,
    rights: Option<MemberRights>,
    invitation: Option<Invitation>,
    question: Option<HubMember>,
    problem: Option<ProjectProblem>,
}

enum Change {
    Refresh,
    Invite(MemberRights),
    SetRights(HubMember, MemberRights),
    AskToRemove(HubMember),
    DeleteFiles(bool),
}

/// The name of the rights in the window. The owner is the default variant.
fn choice_name(rights: MemberRights, localization: &Localizer) -> String {
    let args = MessageArgs::new().with("rights", rights_key(rights));
    localization.format(MessageId::LibraryMemberRights, &args)
}

/// What a member with these rights can do.
fn explain(rights: MemberRights, localization: &Localizer) -> String {
    let args = MessageArgs::new().with("rights", rights_key(rights));
    localization.format(MessageId::LibraryMemberRightsHint, &args)
}

fn ui_rights(
    ui: &mut egui::Ui,
    id: impl std::hash::Hash + std::fmt::Debug,
    rights: &mut MemberRights,
    localization: &Localizer,
) -> bool {
    let before = *rights;
    egui::ComboBox::from_id_salt(id)
        .selected_text(choice_name(*rights, localization))
        .show_ui(ui, |ui| {
            for value in CHOICES {
                let name = choice_name(value, localization);
                let hint = explain(value, localization);
                ui.selectable_value(rights, value, name).on_hover_text(hint);
            }
        });
    *rights != before
}

impl MemberWindow {
    fn ui(&mut self, ui: &mut egui::Ui, is_busy: bool, localization: &Localizer) -> Option<Change> {
        if let Some(problem) = &self.problem {
            let text = project_problem_text(problem, localization);
            ui.colored_label(ui.visuals().error_fg_color, text);
        }
        let mut change = None;
        ui.add_enabled_ui(!is_busy, |ui| {
            let Some((project, _)) = &self.known else {
                if !is_busy
                    && ui
                        .button(localization.text(MessageId::ActionTryAgain))
                        .clicked()
                {
                    change = Some(Change::Refresh);
                }
                return;
            };
            let is_owner = project.rights == MemberRights::Owner;
            let (has_rights, deletes_files) = (project.has_member_rights, project.deletes_files);
            change = self.ui_members(ui, is_owner && has_rights, is_owner, localization);
            if !is_owner {
                ui.weak(localization.text(MessageId::LibraryMembersOwnerOnly));
                return;
            }
            ui.separator();
            change = change
                .take()
                .or(self.ui_invitation(ui, has_rights, localization));
            ui.separator();
            let mut is_on = deletes_files;
            if ui
                .toggle(
                    &mut is_on,
                    localization.text(MessageId::LibraryMembersDeleteFiles),
                )
                .changed()
            {
                change = Some(Change::DeleteFiles(is_on));
            }
            ui.weak(localization.text(MessageId::LibraryMembersDeleteFilesHint));
        });
        if is_busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(localization.text(MessageId::LibraryWaitingForHub));
            });
        }
        change
    }

    fn ui_members(
        &self,
        ui: &mut egui::Ui,
        can_change: bool,
        is_owner: bool,
        localization: &Localizer,
    ) -> Option<Change> {
        let (_, members) = self.known.as_ref()?;
        let mut change = None;
        ui.horizontal(|ui| {
            ui.strong(localization.text(MessageId::LibraryMembersHeader));
            if ui
                .button(localization.text(MessageId::ActionRefresh))
                .clicked()
            {
                change = Some(Change::Refresh);
            }
        });
        if members.is_empty() {
            ui.weak(localization.text(MessageId::LibraryMembersNobody));
        }
        let grid = egui::Grid::new("members").num_columns(4).striped(true);
        grid.show(ui, |ui| {
            for member in members {
                ui.label(&member.name);
                if can_change {
                    let mut rights = member.rights;
                    if ui_rights(ui, member.id, &mut rights, localization) {
                        change = Some(Change::SetRights(member.clone(), rights));
                    }
                } else {
                    ui.label(choice_name(member.rights, localization));
                }
                let since = member.since.with_timezone(&Local);
                let date = since.format("%Y-%m-%d").to_string();
                let args = MessageArgs::new().with("date", date.as_str());
                ui.weak(localization.format(MessageId::LibraryMembersSince, &args));
                if is_owner
                    && ui
                        .button(localization.text(MessageId::LibraryMembersRemove))
                        .clicked()
                {
                    change = Some(Change::AskToRemove(member.clone()));
                }
                ui.end_row();
            }
        });
        change
    }

    fn ui_invitation(
        &mut self,
        ui: &mut egui::Ui,
        has_rights: bool,
        localization: &Localizer,
    ) -> Option<Change> {
        ui.strong(localization.text(MessageId::LibraryMembersInvite));
        let mut change = None;
        let mut rights = self.rights.unwrap_or(MemberRights::CommentAndRate);
        if !has_rights {
            rights = MemberRights::Edit;
            let text = localization.text(MessageId::LibraryMembersNoPermissions);
            ui.colored_label(ui.visuals().warn_fg_color, text);
        }
        ui.horizontal(|ui| {
            if has_rights {
                ui.label(localization.text(MessageId::LibraryMembersTheyCan));
                ui_rights(ui, "new member", &mut rights, localization);
                self.rights = Some(rights);
            }
            if ui
                .button(localization.text(MessageId::LibraryMembersCreateCode))
                .clicked()
            {
                change = Some(Change::Invite(rights));
            }
        });
        ui.weak(explain(rights, localization));
        self.invitation
            .take_if(|invitation| invitation.ends_at <= Instant::now());
        if let Some(invitation) = &self.invitation {
            ui.group(|ui| {
                ui.horizontal(|ui| {
                    let code = egui::RichText::new(grouped(&invitation.code));
                    ui.label(code.monospace().strong());
                    if ui
                        .button(localization.text(MessageId::ActionCopy))
                        .clicked()
                    {
                        ui.copy_text(invitation.code.clone());
                    }
                });
                let left = invitation.ends_at - Instant::now();
                let minutes = left.as_secs().div_ceil(60);
                let rights = choice_name(invitation.rights, localization);
                let args = MessageArgs::new()
                    .with("rights", rights.as_str())
                    .with("minutes", minutes);
                ui.label(localization.format(MessageId::LibraryMembersInvitationText, &args));
                ui.weak(localization.text(MessageId::LibraryMembersInvitationHint));
            });
            ui.ctx().request_repaint_after(Duration::from_secs(5));
        }
        change
    }
}

impl LumenarkApp {
    /// Show who is in a project, and ask the Hub for the present state.
    pub(crate) fn open_members(&mut self, ctx: &egui::Context, project: Uuid) {
        self.library.shared.members = MemberWindow {
            project: Some(project),
            ..MemberWindow::default()
        };
        self.list_members(ctx, project);
    }

    fn list_members(&mut self, ctx: &egui::Context, project: Uuid) {
        let to_result = move |result| SharedResult::Members { project, result };
        self.run_member_request(ctx, to_result, move |hub| async move {
            hub.members(project).await
        });
    }

    /// Like [`Self::run_shared_request`], with problems in this window.
    fn run_member_request<T, F>(
        &mut self,
        ctx: &egui::Context,
        to_result: impl FnOnce(Result<T, TaskError>) -> SharedResult + Send + 'static,
        work: impl FnOnce(lumenark_services::HubConnection) -> F,
    ) where
        T: Send + 'static,
        F: Future<Output = Result<T, lumenark_services::HubError>> + Send + 'static,
    {
        self.library.shared.members.problem = None;
        self.run_shared_request(ctx, to_result, work);
        self.library.shared.members.problem = self.library.shared.window.take_problem();
    }

    pub(super) fn show_members(
        &mut self,
        project: Uuid,
        result: Result<(HubProject, Vec<HubMember>), TaskError>,
    ) {
        let (known, members) = match result {
            Ok(result) => result,
            Err(e) => return self.show_member_problem(project, e),
        };
        if let Some(catalog) = &self.catalog {
            let settings = shared_settings(&known);
            let mut projects = self.library.shared.list.iter();
            let here = projects.find(|other| other.id == project);
            if here.is_some_and(|here| here.settings() != settings) {
                if let Err(e) = catalog.update_shared_project(project, settings) {
                    self.show_message_error(MessageId::ErrorStoreProjectSettings, &e);
                }
                self.library.shared.check();
            }
        }
        let window = &mut self.library.shared.members;
        if window.project == Some(project) {
            let before = window.known.as_ref().map(|(_, members)| members.len());
            if before.is_some_and(|before| before < members.len()) {
                // Somebody new has used the code.
                window.invitation = None;
            }
            window.known = Some((known, members));
        }
    }

    pub(super) fn show_invitation(
        &mut self,
        project: Uuid,
        rights: MemberRights,
        result: Result<PairingCode, TaskError>,
    ) {
        let code = match result {
            Ok(code) => code,
            Err(e) => return self.show_member_problem(project, e),
        };
        let window = &mut self.library.shared.members;
        if window.project == Some(project) {
            let duration = Duration::from_secs(code.expires_in_seconds.into());
            window.invitation = Some(Invitation {
                code: code.code,
                rights,
                ends_at: Instant::now() + duration,
            });
        }
    }

    /// The Hub changed something about the members or the settings, or did not.
    pub(super) fn finish_member_change(
        &mut self,
        ctx: &egui::Context,
        project: Uuid,
        result: Result<(), TaskError>,
    ) {
        // Also after a problem, because the change could have arrived.
        self.list_members(ctx, project);
        if let Err(e) = result {
            self.show_member_problem(project, e);
        }
    }

    fn show_member_problem(&mut self, project: Uuid, e: TaskError) {
        let window = &mut self.library.shared.members;
        if window.project == Some(project) {
            window.problem = Some(ProjectProblem::Raw(to_hub_error(e).to_string()));
        }
    }

    pub(super) fn ui_members(&mut self, ctx: &egui::Context) {
        let Some(id) = self.library.shared.members.project else {
            return;
        };
        let mut projects = self.library.shared.list.iter();
        let Some(project) = projects.find(|project| project.id == id) else {
            self.library.shared.members = MemberWindow::default();
            return;
        };
        let node = Node::Folder(project.folder);
        let localization = self.localization.clone();
        let title = {
            let name = self.library.tree_of(node).path(node);
            let args = MessageArgs::new().with("name", name.as_str());
            localization.format(MessageId::LibraryMembersTitle, &args)
        };
        let is_busy = self.library.shared.window.is_busy();
        let mut is_open = true;
        let mut change = None;
        let window = egui::Window::new(title)
            .id(egui::Id::unique("members"))
            .open(&mut is_open)
            .collapsible(false)
            .default_width(440.0);
        centered(window, ctx).show(ctx, |ui| {
            change = self.library.shared.members.ui(ui, is_busy, &localization);
        });
        self.ui_remove_member(ctx, id);
        if !is_open {
            self.library.shared.members = MemberWindow::default();
            return;
        }
        let to_changed = move |result| SharedResult::MemberChanged {
            project: id,
            result,
        };
        match change {
            None => {}
            Some(Change::Refresh) => self.list_members(ctx, id),
            Some(Change::AskToRemove(member)) => {
                self.library.shared.members.question = Some(member);
            }
            Some(Change::Invite(rights)) => {
                self.library.shared.members.invitation = None;
                let to_result = move |result| SharedResult::Invited {
                    project: id,
                    rights,
                    result,
                };
                self.run_member_request(ctx, to_result, move |hub| async move {
                    hub.invite(id, rights).await
                });
            }
            Some(Change::SetRights(member, rights)) => {
                self.run_member_request(ctx, to_changed, move |hub| async move {
                    hub.set_member_rights(id, &member, rights).await
                });
            }
            Some(Change::DeleteFiles(is_on)) => {
                self.run_member_request(ctx, to_changed, move |hub| async move {
                    hub.set_deletes_files(id, is_on).await
                });
            }
        }
    }

    fn ui_remove_member(&mut self, ctx: &egui::Context, project: Uuid) {
        let localization = self.localization.clone();
        let Some(member) = &self.library.shared.members.question else {
            return;
        };
        let title = {
            let args = MessageArgs::new().with("name", member.name.as_str());
            localization.format(MessageId::LibraryMembersRemoveQuestion, &args)
        };
        let text = localization.text(MessageId::LibraryMembersRemoveText);
        let accept = localization.text(MessageId::ActionRemove);
        let Some(is_confirmed) = ui_confirm_localized(ctx, &localization, &title, &text, &accept)
        else {
            return;
        };
        let member = self.library.shared.members.question.take();
        if let Some(member) = member.filter(|_| is_confirmed) {
            let to_result = move |result| SharedResult::MemberChanged { project, result };
            self.run_member_request(ctx, to_result, move |hub| async move {
                hub.remove_member(project, &member).await
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_choices_are_all_rights_of_members() {
        let localization = Localizer::bootstrap();
        assert!(CHOICES.iter().all(|rights| *rights != MemberRights::Owner));
        assert_eq!(
            choice_name(MemberRights::CommentAndRate, &localization),
            "Comment and rate"
        );
        assert_eq!(choice_name(MemberRights::Owner, &localization), "Owner");
        // From less to more.
        let edits: Vec<_> = CHOICES.iter().map(|r| r.may_change_all()).collect();
        assert_eq!(edits, [false, false, true]);
    }
}
