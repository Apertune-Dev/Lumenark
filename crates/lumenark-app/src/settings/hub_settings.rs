//! The Lumenark Hub on the Collaboration page: turning it on, connecting this computer, and the
//! computers with access (ADR-056).
//!
//! Nothing is sent while the Hub is off, and nothing before the user clicks "Connect" for the
//! first time.

use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Local;
use eframe::egui;
use lumenark_services::{
    HubAddress, HubCheck, HubComputer, HubConnection, HubError, HubSetup, HubStatus, HubVersion,
    NewConnection, PairingCode, find_own_key, split_port,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::LumenarkApp;
use crate::controls::segmented;
use crate::library::sidebar::ui_confirm;
use crate::settings::window::next_title;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

const FIELD_WIDTH: f32 = 260.0;
const PORT_WIDTH: f32 = 60.0;
/// Longest name of a computer, in characters.
const MAX_COMPUTER_NAME: usize = 100;

/// Which Hub this computer uses. The key is not here, but in the keychain.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct HubSettings {
    /// Without it, there are no connections to the Hub.
    pub is_on: bool,
    pub server: String,
    /// `None` is the usual port.
    pub port: Option<u16>,
    /// Whether this computer was set up for the server.
    pub is_connected: bool,
    /// The Hub's name for the key of this computer. It is no secret.
    pub key_id: Option<Uuid>,
    /// Whether the Hub belongs to somebody else, who invited the user. Only owners can share
    /// projects and publish galleries.
    pub is_guest: bool,
}

impl HubSettings {
    pub(crate) fn address(&self) -> Result<HubAddress, HubError> {
        HubAddress::parse(&self.server, self.port)
    }

    /// Whether requests may be sent without a click.
    pub(crate) fn is_active(&self) -> bool {
        self.is_on && self.is_connected
    }

    /// Whether photos can be published there.
    pub(crate) fn has_galleries(&self) -> bool {
        self.is_active() && !self.is_guest
    }

    /// Move the port of a pasted address to its own field.
    fn split_port(&mut self) {
        if let Some((server, port)) = split_port(&self.server) {
            self.server = server;
            self.port = Some(port);
        }
    }

    fn connect(&mut self, key_id: Option<Uuid>) {
        self.is_connected = true;
        self.key_id = key_id;
    }

    /// Keeps the server, so that the user can connect again.
    fn disconnect(&mut self) {
        self.is_connected = false;
        self.key_id = None;
        self.is_guest = false;
    }
}

/// How the user wants to connect this computer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SetupKind {
    First,
    Add,
    Join,
    Recover,
}

/// The second step of connecting.
struct SetupForm {
    version: HubVersion,
    kind: SetupKind,
    code: String,
    computer: String,
    /// Of the user, for the other people in a project.
    name: String,
}

/// A code for another computer.
struct ShownCode {
    code: String,
    ends_at: Instant,
}

/// The only copy. It is shown until the user confirms that it was saved.
struct RecoveryCode {
    code: String,
    is_saved: bool,
}

enum Question {
    Remove(HubComputer),
    Disconnect,
    ChangeServer,
    NewRecoveryCode,
}

/// What the Hub answered.
pub enum HubResult {
    Checked(Result<HubCheck, TaskError>),
    SetUp {
        kind: SetupResultKind,
        result: Result<Box<NewConnection>, TaskError>,
    },
    CodeCreated(Result<PairingCode, TaskError>),
    RecoveryCodeCreated(Result<String, TaskError>),
    ComputerRemoved(Result<Vec<HubComputer>, TaskError>),
    Disconnected(Result<(), TaskError>),
    Named(Result<(), TaskError>),
}

/// What a setup should have returned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetupResultKind {
    WithRecoveryCode,
    WithoutRecoveryCode,
    /// There is a project instead.
    Joined,
}

/// The state of the page. Everything that must survive is in the settings.
#[derive(Default)]
pub(crate) struct HubPage {
    /// A request runs, so nothing can be changed. All have a time limit.
    is_busy: bool,
    /// The answer can have a recovery code.
    is_setting_up: bool,
    port: Option<String>,
    setup: Option<SetupForm>,
    status: Option<HubStatus>,
    /// Whether the Hub was asked for the status since the app started.
    was_asked: bool,
    code: Option<ShownCode>,
    recovery_code: Option<RecoveryCode>,
    /// The answer with the recovery code was lost.
    has_lost_code: bool,
    question: Option<Question>,
    problem: Option<String>,
    /// The Hub could not be told that this computer disconnects.
    can_forget: bool,
}

impl HubPage {
    /// Forget what the user entered, for example because another page is opened. A recovery code
    /// stays.
    pub fn cancel(&mut self) {
        self.port = None;
        self.setup = None;
        self.code = None;
        self.question = None;
        self.can_forget = false;
    }

    /// Whether closing the app would lose the recovery code.
    pub fn needs_the_app(&self) -> bool {
        self.is_setting_up || self.recovery_code.is_some()
    }

    /// A new computer in the list has used the code.
    fn show_status(&mut self, status: HubStatus) {
        let count = |status: &HubStatus| status.computers.len();
        if self.status.as_ref().map(count) < Some(count(&status)) {
            self.code = None;
        }
        self.status = Some(status);
    }

    fn show_recovery_code(&mut self, code: String) {
        self.recovery_code = Some(RecoveryCode {
            code,
            is_saved: false,
        });
        self.has_lost_code = false;
    }

    fn forget_connection(&mut self) {
        self.cancel();
        self.status = None;
        self.has_lost_code = false;
    }
}

impl LumenarkApp {
    pub(crate) fn ui_hub_settings(&mut self, ui: &mut egui::Ui) {
        next_title(ui, "Lumenark Hub");
        ui.weak(
            "A server that you or somebody you know runs, for galleries and shared projects. \
             Lumenark works fully without it.",
        );
        let is_busy = self.hub.is_busy;
        let mut is_on = self.settings.collaboration.hub.is_on;
        ui.add_enabled_ui(!is_busy, |ui| {
            if ui.toggle(&mut is_on, "Use a Lumenark Hub").changed() {
                self.settings.collaboration.hub.is_on = is_on;
                self.hub.forget_connection();
                self.hub.problem = None;
                self.hub.was_asked = false;
                self.galleries.check();
                self.library.feedback.check();
                self.library.shared.check();
                self.save_settings();
            }
        });
        if !is_on {
            return;
        }
        ui.add_space(4.0);
        ui.add_enabled_ui(!is_busy, |ui| {
            if self.settings.collaboration.hub.is_connected {
                self.ui_connected_hub(ui);
            } else {
                self.ui_hub_address(ui);
                self.ui_hub_setup(ui);
            }
        });
        if is_busy {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("Waiting for the Hub…");
            });
        }
        if let Some(problem) = &self.hub.problem {
            ui.colored_label(ui.visuals().error_fg_color, problem);
        }
        self.ui_hub_question(ui.ctx());
    }

    fn ui_hub_address(&mut self, ui: &mut egui::Ui) {
        let hub = &mut self.settings.collaboration.hub;
        let page = &mut self.hub;
        let before = (hub.server.clone(), hub.port);
        let mut is_entered = false;
        egui::Grid::new("hub address")
            .num_columns(2)
            .show(ui, |ui| {
                let name = ui.label("Server");
                let field = egui::TextEdit::singleline(&mut hub.server);
                let field = field
                    .desired_width(FIELD_WIDTH)
                    .hint_text("hub.example.com");
                let field = ui.add(field).labelled_by(name.id);
                let has_enter = |ui: &egui::Ui| ui.input(|i| i.key_pressed(egui::Key::Enter));
                if field.lost_focus() {
                    hub.split_port();
                    if hub.port != before.1 {
                        page.port = None;
                    }
                    is_entered |= has_enter(ui);
                }
                ui.end_row();

                let name = ui.label("Port");
                let shown = hub.port.map(|port| port.to_string()).unwrap_or_default();
                let mut port = page.port.clone().unwrap_or(shown);
                let field = egui::TextEdit::singleline(&mut port);
                let field = field.desired_width(PORT_WIDTH).hint_text("443");
                let field = ui.add(field).labelled_by(name.id);
                if field.changed() {
                    hub.port = port.trim().parse().ok();
                    page.port = Some(port);
                }
                is_entered |= field.lost_focus() && has_enter(ui);
                ui.end_row();
            });
        if (&hub.server, hub.port) != (&before.0, before.1) {
            // The other server may be in another state.
            page.setup = None;
            page.problem = None;
            page.has_lost_code = false;
            self.save_settings();
        }
        ui.weak("Lumenark connects with HTTPS. Leave the port empty if you do not know it.");
        if self.hub.setup.is_none() && (ui.button("Connect").clicked() || is_entered) {
            self.check_hub(ui.ctx());
        }
    }

    /// Second step, after the Hub answered that it does not know this computer.
    fn ui_hub_setup(&mut self, ui: &mut egui::Ui) {
        let Some(form) = &mut self.hub.setup else {
            return;
        };
        ui.add_space(6.0);
        ui.label(format!(
            "✔ Found Hub {}. How do you want to connect this computer?",
            form.version.0
        ));
        let kinds = [
            (SetupKind::First, "The Hub is new"),
            (SetupKind::Add, "I have another computer"),
            (SetupKind::Join, "I was invited"),
            (SetupKind::Recover, "I lost my computers"),
        ];
        segmented(ui, &mut form.kind, &kinds);
        ui.label(match form.kind {
            SetupKind::First => {
                "This becomes the first computer of the Hub. You get a recovery code that you \
                 need to keep in a safe place."
            }
            SetupKind::Add => {
                "Open this page on a computer that is connected already, choose “Add a \
                 computer”, and enter the code here. This computer then gets all of your rights."
            }
            SetupKind::Join => {
                "Enter the code that somebody gave you for their project. Codes work once, and for \
                 15 minutes."
            }
            SetupKind::Recover => {
                "Enter your recovery code. All your other computers lose their access. The code \
                 only works once, and you get a new one."
            }
        });
        egui::Grid::new("hub setup").num_columns(2).show(ui, |ui| {
            if form.kind != SetupKind::First {
                let name = ui.label(if form.kind == SetupKind::Recover {
                    "Recovery code"
                } else {
                    "Code"
                });
                let field = egui::TextEdit::singleline(&mut form.code).desired_width(FIELD_WIDTH);
                ui.add(field).labelled_by(name.id);
                ui.end_row();
            }
            let name = ui.label("Name of this computer");
            let field = egui::TextEdit::singleline(&mut form.computer);
            let field = field
                .desired_width(FIELD_WIDTH)
                .char_limit(MAX_COMPUTER_NAME);
            ui.add(field).labelled_by(name.id);
            ui.end_row();
            if form.kind == SetupKind::Join {
                let name = ui.label("Your name");
                let field = egui::TextEdit::singleline(&mut form.name);
                let field = field
                    .desired_width(FIELD_WIDTH)
                    .char_limit(MAX_COMPUTER_NAME)
                    .hint_text("Others see it");
                ui.add(field).labelled_by(name.id);
                ui.end_row();
            }
        });
        let has_name = form.kind != SetupKind::Join || !form.name.trim().is_empty();
        let has_code = form.kind == SetupKind::First || !form.code.trim().is_empty();
        let is_complete = has_code && has_name && !form.computer.trim().is_empty();
        let text = match form.kind {
            SetupKind::First => "Set up the Hub",
            SetupKind::Add => "Connect this computer",
            SetupKind::Join => "Join the project",
            SetupKind::Recover => "Recover access",
        };
        let mut starts = false;
        ui.horizontal(|ui| {
            let button = ui.add_enabled(is_complete, egui::Button::new(text));
            starts = button.clicked();
            if ui.button("Cancel").clicked() {
                self.hub.setup = None;
                self.hub.problem = None;
            }
        });
        if starts {
            self.set_up_hub(ui.ctx());
        }
    }

    fn ui_connected_hub(&mut self, ui: &mut egui::Ui) {
        if !self.hub.was_asked && !self.hub.is_busy {
            self.check_hub(ui.ctx());
        }
        let hub = &self.settings.collaboration.hub;
        let address = hub.address();
        let server = address.map_or_else(|_| hub.server.clone(), |a| a.origin().to_string());
        let own = hub.key_id;
        ui.horizontal(|ui| {
            ui.label(format!("Server: {server}"));
            if ui.button("Change…").clicked() {
                self.hub.question = Some(Question::ChangeServer);
            }
        });
        if let Some(status) = &self.hub.status {
            if self.hub.problem.is_none() {
                ui.label(format!("✔ Connected, version {}", status.version.0));
            }
            if hub.is_guest {
                ui.weak(
                    "This Hub belongs to somebody else. You can take part in their projects, but \
                     not share your own or publish galleries.",
                );
            }
            ui.add_space(4.0);
            ui.label(if hub.is_guest {
                "Your computers with access:"
            } else {
                "Computers with access:"
            });
            egui::Grid::new("hub computers")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    for computer in &status.computers {
                        ui.label(&computer.label);
                        let date = computer.created_at.with_timezone(&Local);
                        ui.weak(format!("since {}", date.format("%Y-%m-%d")));
                        if own == Some(computer.id) {
                            ui.weak("This computer");
                        } else if ui.button("Remove").clicked() {
                            self.hub.question = Some(Question::Remove(computer.clone()));
                        }
                        ui.end_row();
                    }
                });
        }
        if self.hub.has_lost_code {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "You have no recovery code that works, because the answer of the Hub with it was \
                 lost. Create a new one, so that you do not lose your access.",
            );
        }
        self.ui_pairing_code(ui);
        ui.horizontal(|ui| {
            let hint = "For another person, share a project and invite them there";
            if ui.button("Add a computer").on_hover_text(hint).clicked() {
                self.create_pairing_code(ui.ctx());
            }
            let hint = "If you do not find yours, or somebody else has seen it";
            let button = egui::Button::new("New recovery code…");
            if !self.settings.collaboration.hub.is_guest
                && ui.add(button).on_hover_text(hint).clicked()
            {
                self.hub.question = Some(Question::NewRecoveryCode);
            }
            if ui.button("Refresh").clicked() {
                self.check_hub(ui.ctx());
            }
            if ui.button("Disconnect this computer").clicked() {
                self.hub.question = Some(Question::Disconnect);
            }
        });
        if self.hub.can_forget {
            let text = "Disconnect without telling the Hub";
            let hint = "Deletes the key from this computer. The Hub still lists the computer \
                        until you remove it on another one";
            if ui.button(text).on_hover_text(hint).clicked() {
                self.disconnect_hub(ui.ctx(), true);
            }
        }
    }

    fn ui_pairing_code(&mut self, ui: &mut egui::Ui) {
        let Some(shown) = &self.hub.code else {
            return;
        };
        let left = shown.ends_at.saturating_duration_since(Instant::now());
        if left.is_zero() {
            self.hub.code = None;
            return;
        }
        ui.group(|ui| {
            ui.label("Enter this code on the other computer:");
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(grouped(&shown.code))
                        .monospace()
                        .strong(),
                );
                if ui.button("Copy").clicked() {
                    ui.copy_text(shown.code.clone());
                }
            });
            let minutes = left.as_secs().div_ceil(60);
            ui.weak(format!("It works once, and for {minutes} more minutes."));
            ui.colored_label(
                ui.visuals().warn_fg_color,
                "Only for your own computers: whoever has this code gets all of your rights.",
            );
        });
        ui.ctx().request_repaint_after(Duration::from_secs(5));
    }

    fn ui_hub_question(&mut self, ctx: &egui::Context) {
        let Some(question) = &self.hub.question else {
            return;
        };
        let computers = self
            .hub
            .status
            .as_ref()
            .map(|status| status.computers.len());
        let answer = match question {
            Question::Remove(computer) => {
                let title = format!("Remove “{}”?", computer.label);
                let text = "It loses its access to the Hub immediately. Its photos and edits stay \
                            on it.";
                ui_confirm(ctx, &title, text, "Remove")
            }
            Question::Disconnect => {
                let mut text = String::from(
                    "This computer loses its access to the Hub. Your photos and edits stay here.",
                );
                if computers == Some(1) {
                    text += " It is the only computer with access, so you can only get back with \
                             the recovery code.";
                }
                ui_confirm(ctx, "Disconnect this computer?", &text, "Disconnect")
            }
            Question::ChangeServer => {
                let text = "Another server needs its own setup, and shared projects stop syncing. \
                            This computer keeps its access to the current one. If you do not \
                            want that, disconnect it first.";
                ui_confirm(ctx, "Change the server?", text, "Change")
            }
            Question::NewRecoveryCode => {
                let text = "The one that you have now stops working immediately. All computers \
                            keep their access.";
                ui_confirm(ctx, "Create a new recovery code?", text, "Create")
            }
        };
        let Some(is_confirmed) = answer else {
            return;
        };
        let question = self.hub.question.take();
        if !is_confirmed {
            return;
        }
        match question {
            Some(Question::Remove(computer)) => {
                self.run_hub(ctx, HubResult::ComputerRemoved, move |hub| async move {
                    hub.remove_computer(computer.id).await
                });
            }
            Some(Question::Disconnect) => self.disconnect_hub(ctx, false),
            Some(Question::ChangeServer) => {
                self.settings.collaboration.hub.disconnect();
                self.hub.forget_connection();
                self.hub.problem = None;
                self.save_settings();
            }
            Some(Question::NewRecoveryCode) => {
                self.run_hub(ctx, HubResult::RecoveryCodeCreated, |hub| async move {
                    hub.create_recovery_code().await
                });
                self.hub.is_setting_up = self.hub.is_busy;
            }
            None => {}
        }
    }

    /// Render the recovery code, on top of everything until the user has saved it.
    pub(crate) fn ui_recovery_code(&mut self, ctx: &egui::Context) {
        let Some(recovery) = &mut self.hub.recovery_code else {
            return;
        };
        let mut is_done = false;
        egui::Modal::new(egui::Id::unique("recovery code")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading("Save your recovery code");
            ui.label(
                "If you ever lose all your computers, this code is the only way back to your Hub. \
                 Earlier ones do not work any more. It is not shown again, and Lumenark does not \
                 store it.",
            );
            ui.add_space(6.0);
            let code = egui::RichText::new(grouped(&recovery.code)).monospace();
            ui.add(egui::Label::new(code.size(16.0).strong()).selectable(true));
            if ui.button("Copy").clicked() {
                ui.copy_text(recovery.code.clone());
            }
            ui.add_space(6.0);
            let text = "I saved the code in a safe place";
            ui.toggle(&mut recovery.is_saved, text);
            ui.add_space(6.0);
            let button = ui.add_enabled(recovery.is_saved, egui::Button::new("Done"));
            is_done = button.clicked();
        });
        if is_done {
            self.hub.recovery_code = None;
        }
    }

    /// Send a request in the background. Nothing is sent if the address is wrong.
    fn run_hub<T, F>(
        &mut self,
        ctx: &egui::Context,
        to_result: impl FnOnce(Result<T, TaskError>) -> HubResult + Send + 'static,
        work: impl FnOnce(HubConnection) -> F,
    ) where
        T: Send + 'static,
        F: Future<Output = Result<T, HubError>> + Send + 'static,
    {
        self.hub.problem = None;
        self.hub.can_forget = false;
        let address = match self.settings.collaboration.hub.address() {
            Ok(address) => address,
            Err(e) => {
                self.hub.problem = Some(e.to_string());
                return;
            }
        };
        self.hub.is_busy = true;
        let work = work(HubConnection::new(address, Arc::clone(&self.api_keys)));
        self.tasks.run_async(
            ctx,
            async move { work.await.map_err(TaskError::from) },
            move |result| TaskResult::Hub(to_result(result)),
        );
    }

    fn check_hub(&mut self, ctx: &egui::Context) {
        self.hub.was_asked = true;
        self.settings.collaboration.hub.split_port();
        self.run_hub(
            ctx,
            HubResult::Checked,
            |hub| async move { hub.check().await },
        );
    }

    fn set_up_hub(&mut self, ctx: &egui::Context) {
        let Some(form) = &self.hub.setup else {
            return;
        };
        let (code, computer) = (form.code.clone(), form.computer.trim().to_string());
        if form.kind == SetupKind::Join {
            self.settings.collaboration.user_name = form.name.trim().to_string();
        }
        let (setup, kind) = match form.kind {
            SetupKind::First => (HubSetup::First, SetupResultKind::WithRecoveryCode),
            SetupKind::Add => (HubSetup::Add { code }, SetupResultKind::WithoutRecoveryCode),
            SetupKind::Join => (HubSetup::Join { code }, SetupResultKind::Joined),
            SetupKind::Recover => {
                let setup = HubSetup::Recover { code };
                (setup, SetupResultKind::WithRecoveryCode)
            }
        };
        let name = self.settings.collaboration.user_name.clone();
        let to_result = move |result: Result<NewConnection, TaskError>| HubResult::SetUp {
            kind,
            result: result.map(Box::new),
        };
        self.run_hub(ctx, to_result, move |hub| async move {
            hub.set_up(setup, &computer, &name).await
        });
        self.hub.is_setting_up = self.hub.is_busy;
    }

    fn create_pairing_code(&mut self, ctx: &egui::Context) {
        self.hub.code = None;
        self.run_hub(ctx, HubResult::CodeCreated, |hub| async move {
            hub.create_pairing_code().await
        });
    }

    fn disconnect_hub(&mut self, ctx: &egui::Context, only_here: bool) {
        let key_id = self.settings.collaboration.hub.key_id;
        self.run_hub(ctx, HubResult::Disconnected, move |hub| async move {
            match key_id {
                Some(key_id) if !only_here => hub.disconnect(key_id).await,
                _ => hub.forget().await,
            }
        });
    }

    /// Tell the Hub the new name of the user, if this computer is connected to one.
    pub(crate) fn send_name_to_hub(&mut self, ctx: &egui::Context) {
        if !self.settings.collaboration.hub.is_active() || self.hub.is_busy {
            return;
        }
        let name = self.settings.collaboration.user_name.clone();
        self.run_hub(ctx, HubResult::Named, move |hub| async move {
            hub.set_name(&name).await
        });
    }

    pub(crate) fn finish_hub_request(&mut self, ctx: &egui::Context, result: HubResult) {
        self.hub.is_busy = false;
        match result {
            HubResult::Checked(Ok(HubCheck::Connected(status))) => {
                let hub = &mut self.settings.collaboration.hub;
                let own = find_own_key(&status.computers, &computer_name(), hub.key_id);
                hub.connect(own);
                hub.is_guest = !status.is_hub_owner;
                self.galleries.check();
                self.library.feedback.check();
                self.library.shared.check();
                self.hub.setup = None;
                self.hub.show_status(status);
                self.save_settings();
            }
            HubResult::Checked(Ok(HubCheck::NeedsSetup(version))) => {
                let mut kind = SetupKind::First;
                if self.settings.collaboration.hub.is_connected {
                    self.lose_hub_access();
                    // The Hub is set up already.
                    kind = SetupKind::Add;
                }
                self.hub.setup = Some(SetupForm {
                    version,
                    kind,
                    code: String::new(),
                    computer: computer_name(),
                    name: self.settings.collaboration.user_name.clone(),
                });
            }
            HubResult::SetUp { kind, result } => self.finish_hub_setup(ctx, kind, result),
            HubResult::CodeCreated(Ok(code)) => {
                let duration = Duration::from_secs(code.expires_in_seconds.into());
                self.hub.code = Some(ShownCode {
                    code: code.code,
                    ends_at: Instant::now() + duration,
                });
            }
            HubResult::RecoveryCodeCreated(result) => self.finish_recovery_code(result),
            HubResult::ComputerRemoved(Ok(computers)) => {
                if let Some(status) = &mut self.hub.status {
                    status.computers = computers;
                }
            }
            HubResult::Disconnected(Ok(())) => {
                let has_key_id = self.settings.collaboration.hub.key_id.is_some();
                self.settings.collaboration.hub.disconnect();
                self.hub.forget_connection();
                self.save_settings();
                self.show_status(if has_key_id {
                    "This computer is disconnected from the Hub"
                } else {
                    "Disconnected. Remove this computer from the list on another one as well"
                });
            }
            HubResult::Named(Ok(())) => {}
            HubResult::Disconnected(Err(e)) => {
                self.show_hub_problem(e);
                self.hub.can_forget = self.settings.collaboration.hub.is_connected;
            }
            HubResult::Checked(Err(e))
            | HubResult::CodeCreated(Err(e))
            | HubResult::ComputerRemoved(Err(e)) => self.show_hub_problem(e),
            HubResult::Named(Err(e)) => {
                self.show_hub_problem(e);
                if self.settings.collaboration.hub.is_connected
                    && let Some(problem) = &mut self.hub.problem
                {
                    *problem = format!("The Hub did not get your name. Save it again. {problem}");
                }
            }
        }
    }

    fn finish_hub_setup(
        &mut self,
        ctx: &egui::Context,
        kind: SetupResultKind,
        result: Result<Box<NewConnection>, TaskError>,
    ) {
        self.hub.is_setting_up = false;
        let connection = match result {
            Ok(connection) => *connection,
            Err(e) => {
                let e = to_hub_error(e);
                self.hub.has_lost_code |=
                    e.is_uncertain() && kind == SetupResultKind::WithRecoveryCode;
                let mut problem = e.to_string();
                if e.is_uncertain() {
                    problem += ". It may have worked anyway, so try again";
                }
                self.hub.problem = Some(problem);
                return;
            }
        };
        let hub = &mut self.settings.collaboration.hub;
        hub.connect(connection.key_id);
        hub.is_guest = !connection.status.is_hub_owner;
        self.galleries.check();
        self.library.feedback.check();
        self.library.shared.check();
        self.hub.setup = None;
        self.hub.has_lost_code |= connection.lost_recovery_code;
        self.hub.status = Some(connection.status);
        if let Some(code) = connection.recovery_code {
            self.hub.show_recovery_code(code);
        }
        self.save_settings();
        self.show_status("This computer is connected to the Hub");
        for project in &connection.projects {
            self.join_shared_project(project);
        }
        if kind == SetupResultKind::Joined && connection.projects.is_empty() {
            // The user can add it there as soon as the Hub answers.
            self.open_shared_projects(ctx);
        }
    }

    fn finish_recovery_code(&mut self, result: Result<String, TaskError>) {
        self.hub.is_setting_up = false;
        match result.map_err(to_hub_error) {
            Ok(code) => self.hub.show_recovery_code(code),
            Err(e) => {
                // The earlier one may not work any more.
                self.hub.has_lost_code |= e.is_uncertain();
                self.show_hub_problem(e.into());
            }
        }
    }

    fn show_hub_problem(&mut self, e: TaskError) {
        let e = to_hub_error(e);
        if e == HubError::KeyRefused && self.settings.collaboration.hub.is_connected {
            self.lose_hub_access();
        } else {
            self.hub.problem = Some(e.to_string());
        }
    }

    /// The key was revoked. Nothing on this computer is deleted.
    pub(crate) fn lose_hub_access(&mut self) {
        self.settings.collaboration.hub.disconnect();
        self.hub.forget_connection();
        self.hub.problem = Some(format!(
            "{}. Your photos and edits are still here",
            HubError::KeyRefused
        ));
        self.save_settings();
    }
}

/// Tasks also fail because of bugs, which have no type of their own.
pub(crate) fn to_hub_error(e: TaskError) -> HubError {
    match e.downcast::<HubError>() {
        Ok(e) => *e,
        Err(e) => HubError::Local(e.to_string()),
    }
}

/// The name that the operating system has for this computer.
fn computer_name() -> String {
    let names = [whoami::devicename().ok(), whoami::hostname().ok()];
    let names = names.into_iter().flatten();
    let name = names.map(|name| name.trim().to_string());
    let name = name.into_iter().find(|name| !name.is_empty());
    let name = name.unwrap_or_else(|| "Computer".into());
    name.chars().take(MAX_COMPUTER_NAME).collect()
}

/// Easier to read and to write down. Lumenark ignores the spaces when a code is entered.
pub(crate) fn grouped(code: &str) -> String {
    let characters: Vec<char> = code.chars().collect();
    let groups = characters.chunks(5).map(|group| group.iter().collect());
    groups.collect::<Vec<String>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_off_by_default() {
        let hub = HubSettings::default();
        assert!(!hub.is_on && !hub.is_connected && !hub.is_active());
        assert!(hub.address().is_err());
        // Connected, but turned off.
        let mut hub = HubSettings::default();
        hub.connect(None);
        assert!(!hub.is_active());
    }

    #[test]
    fn test_pasted_address_fills_both_fields() {
        let mut hub = HubSettings {
            server: "https://hub.example.com:8443".into(),
            ..HubSettings::default()
        };
        hub.split_port();
        assert_eq!(hub.server, "https://hub.example.com");
        assert_eq!(hub.port, Some(8443));
        let address = hub.address().unwrap();
        assert_eq!(address.origin(), "https://hub.example.com:8443");
    }

    #[test]
    fn test_disconnecting_keeps_the_server() {
        let mut hub = HubSettings {
            is_on: true,
            server: "hub.example.com".into(),
            ..HubSettings::default()
        };
        hub.connect(Some(Uuid::nil()));
        assert!(hub.is_active());
        hub.disconnect();
        assert!(!hub.is_active() && hub.key_id.is_none());
        assert_eq!(hub.server, "hub.example.com");
    }

    /// A new field must not bring a secret into the settings file.
    #[test]
    fn test_settings_contain_no_secret() {
        let json = serde_json::to_value(HubSettings::default()).unwrap();
        let names: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        let expected = [
            "is_connected",
            "is_guest",
            "is_on",
            "key_id",
            "port",
            "server",
        ];
        assert_eq!(names, expected);
    }

    #[test]
    fn test_only_the_recovery_code_survives_another_page() {
        let mut page = HubPage {
            code: Some(ShownCode {
                code: "A".into(),
                ends_at: Instant::now(),
            }),
            recovery_code: Some(RecoveryCode {
                code: "B".into(),
                is_saved: false,
            }),
            ..HubPage::default()
        };
        page.cancel();
        assert!(page.code.is_none());
        assert!(page.needs_the_app());
        page.recovery_code = None;
        assert!(!page.needs_the_app());
        page.is_setting_up = true;
        assert!(page.needs_the_app());
    }

    #[test]
    fn test_codes_are_shown_in_groups() {
        assert_eq!(grouped("ABCDEFGHJKLM"), "ABCDE FGHJK LM");
        assert_eq!(grouped(""), "");
    }

    #[test]
    fn test_errors_of_tasks() {
        let e = to_hub_error(HubError::KeyRefused.into());
        assert_eq!(e, HubError::KeyRefused);
        assert_eq!(to_hub_error("bug".into()), HubError::Local("bug".into()));
        assert!(!computer_name().is_empty());
    }
}
