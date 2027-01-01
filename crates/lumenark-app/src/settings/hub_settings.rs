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
    CertificateInfo, ConnectionProblem, HubAddress, HubCheck, HubComputer, HubConnection, HubError,
    HubSetup, HubStatus, HubVersion, NewConnection, PairingCode, TrustedCertificate, find_own_key,
    split_port,
};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::app::{LumenarkApp, owned_text_argument};
use crate::controls::segmented;
use crate::library::sidebar::ui_confirm_localized;
use crate::localization::{Localizer, MessageArgs, MessageId, OwnedMessageArgs, TECHNICAL_DETAILS};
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
    /// Certificates that the user trusts by fingerprint, next to those of the system (ADR-070).
    /// Not secrets, like the address, so they live here and not in the keychain.
    pub trusted_certificates: Vec<TrustedCertificate>,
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

    /// Trust a certificate for its server, replacing an earlier one for the same server (ADR-070).
    fn trust_certificate(&mut self, trusted: TrustedCertificate) {
        self.trusted_certificates
            .retain(|saved| saved.server != trusted.server);
        self.trusted_certificates.push(trusted);
    }
}

/// Whether a certificate that the Hub offered differs from the saved one for this server.
fn certificate_changed(hub: &HubSettings, server: &str, fingerprint: &str) -> bool {
    hub.trusted_certificates
        .iter()
        .any(|trusted| trusted.server == server && trusted.fingerprint != fingerprint)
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

/// The certificate that the Hub offered and that this computer does not trust yet (ADR-070).
#[derive(Clone)]
struct OfferedCertificate {
    /// Shown again as a problem if the user declines.
    error: HubError,
    server: String,
    info: CertificateInfo,
    /// A different certificate than the one that is saved for this server.
    changed: bool,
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

/// Presentation-neutral Hub problem. Renders in the active catalog at display
/// time, so a language change re-renders it. Raw diagnostics stay raw
/// technical details and are never matched as English text.
#[derive(Clone, Debug)]
pub(crate) enum HubProblem {
    /// A structured Hub error, mapped at the app boundary.
    Hub(HubError),
    /// A setup answer was lost; the request may have succeeded anyway.
    UncertainSetup(HubError),
    /// The Hub did not get the user's name; the inner problem follows.
    NameNotSaved(HubError),
    /// The key was refused and this computer lost its access.
    KeyRefusedAccessLost,
}

impl HubProblem {
    /// Render the problem in the active catalog at display time. The inner
    /// error is formatted fresh on every call, never cached as a prelocalized
    /// fragment.
    fn render(&self, localization: &Localizer) -> String {
        match self {
            Self::Hub(e) => hub_error_text(localization, e),
            Self::UncertainSetup(e) => {
                let inner = hub_error_text(localization, e);
                let args = MessageArgs::new().with("problem", inner.as_str());
                localization.format(MessageId::HubProblemUncertainSetup, &args)
            }
            Self::NameNotSaved(e) => {
                let inner = hub_error_text(localization, e);
                let args = MessageArgs::new().with("problem", inner.as_str());
                localization.format(MessageId::HubProblemNameNotSaved, &args)
            }
            Self::KeyRefusedAccessLost => {
                localization.text(MessageId::HubProblemKeyRefusedAccessLost)
            }
        }
    }
}

/// Map a structured HubError to its registered message and owned arguments.
/// String payloads are classified by their production origin through the
/// stable `key()` methods, never by matching English display text. Raw
/// payloads stay technical details.
pub(crate) fn hub_error_message(error: &HubError) -> (MessageId, OwnedMessageArgs) {
    match error {
        HubError::Address(problem) => {
            let args = MessageArgs::new()
                .with("kind", problem.key())
                .with("server", problem.server().unwrap_or(""))
                .with("host", problem.host().unwrap_or(""));
            (MessageId::HubErrorAddress, args.to_owned())
        }
        HubError::Connection { problem, .. } => {
            let args = MessageArgs::new()
                .with("kind", problem.key())
                .with("server", problem.server().unwrap_or(""))
                .with(TECHNICAL_DETAILS, problem.raw_text().unwrap_or(""));
            (MessageId::HubErrorConnection, args.to_owned())
        }
        HubError::NotAHub(server) => (
            MessageId::HubErrorNotAHub,
            owned_text_argument("server", server),
        ),
        HubError::HubIsNewer(version) => (
            MessageId::HubErrorHubIsNewer,
            owned_text_argument("version", version),
        ),
        HubError::HubIsOlder(version) => (
            MessageId::HubErrorHubIsOlder,
            owned_text_argument("version", version),
        ),
        HubError::KeyRefused => (MessageId::HubErrorKeyRefused, OwnedMessageArgs::default()),
        HubError::AlreadySetUp => (MessageId::HubErrorAlreadySetUp, OwnedMessageArgs::default()),
        HubError::InvalidCode => (MessageId::HubErrorInvalidCode, OwnedMessageArgs::default()),
        HubError::NotAllowed => (MessageId::HubErrorNotAllowed, OwnedMessageArgs::default()),
        HubError::NeedsHttps => (MessageId::HubErrorNeedsHttps, OwnedMessageArgs::default()),
        HubError::Busy(duration) => {
            let seconds = duration.as_secs().to_string();
            (
                MessageId::HubErrorBusy,
                owned_text_argument("seconds", &seconds),
            )
        }
        HubError::NotFound => (MessageId::HubErrorNotFound, OwnedMessageArgs::default()),
        HubError::AccessEnded => (MessageId::HubErrorAccessEnded, OwnedMessageArgs::default()),
        HubError::NotReady => (MessageId::HubErrorNotReady, OwnedMessageArgs::default()),
        HubError::TooLarge => (MessageId::HubErrorTooLarge, OwnedMessageArgs::default()),
        HubError::Refused(details) => (
            MessageId::HubErrorRefused,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
        HubError::Hub(details) => (
            MessageId::HubErrorHub,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
        HubError::Local(details) => (
            MessageId::HubErrorLocal,
            owned_text_argument(TECHNICAL_DETAILS, details),
        ),
    }
}

/// Format a structured HubError in the active catalog.
pub(crate) fn hub_error_text(localization: &Localizer, error: &HubError) -> String {
    let (id, args) = hub_error_message(error);
    localization.format(id, &args.as_args())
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
    /// The current problem, as a neutral descriptor that renders on demand.
    problem: Option<HubProblem>,
    /// The certificate of the Hub that the user should see before deciding (ADR-070).
    certificate: Option<OfferedCertificate>,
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
        self.certificate = None;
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
        let localization = self.localization.clone();
        next_title(ui, &localization.text(MessageId::HubSettingsTitle));
        ui.weak(localization.text(MessageId::HubSettingsDescription));
        let is_busy = self.hub.is_busy;
        let mut is_on = self.settings.collaboration.hub.is_on;
        ui.add_enabled_ui(!is_busy, |ui| {
            if ui
                .toggle(&mut is_on, localization.text(MessageId::HubSettingsToggle))
                .changed()
            {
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
                ui.label(localization.text(MessageId::HubStatusWaiting));
            });
        }
        if let Some(problem) = &self.hub.problem {
            // Render from the neutral descriptor on every frame, so a
            // language change cannot leave a cached English error behind.
            ui.colored_label(ui.visuals().error_fg_color, problem.render(&localization));
        }
        self.ui_hub_question(ui.ctx());
        self.ui_hub_certificate(ui.ctx());
    }

    fn ui_hub_address(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let hub = &mut self.settings.collaboration.hub;
        let page = &mut self.hub;
        let before = (hub.server.clone(), hub.port);
        let mut is_entered = false;
        egui::Grid::new("hub address")
            .num_columns(2)
            .show(ui, |ui| {
                let name = ui.label(localization.text(MessageId::HubFieldServer));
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

                let name = ui.label(localization.text(MessageId::HubFieldPort));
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
        ui.weak(localization.text(MessageId::HubAddressHttpsHint));
        if self.hub.setup.is_none()
            && (ui
                .button(localization.text(MessageId::HubButtonConnect))
                .clicked()
                || is_entered)
        {
            self.check_hub(ui.ctx());
        }
    }

    /// Second step, after the Hub answered that it does not know this computer.
    fn ui_hub_setup(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let Some(form) = &mut self.hub.setup else {
            return;
        };
        ui.add_space(6.0);
        let args = MessageArgs::new().with("version", form.version.0.as_str());
        ui.label(localization.format(MessageId::HubSetupFound, &args));
        let kinds = [
            (
                SetupKind::First,
                localization.text(MessageId::HubSetupKindFirst),
            ),
            (
                SetupKind::Add,
                localization.text(MessageId::HubSetupKindAdd),
            ),
            (
                SetupKind::Join,
                localization.text(MessageId::HubSetupKindJoin),
            ),
            (
                SetupKind::Recover,
                localization.text(MessageId::HubSetupKindRecover),
            ),
        ];
        let kind_refs: Vec<_> = kinds
            .iter()
            .map(|(kind, label)| (*kind, label.as_str()))
            .collect();
        segmented(ui, &mut form.kind, &kind_refs);
        ui.label(match form.kind {
            SetupKind::First => localization.text(MessageId::HubSetupDescFirst),
            SetupKind::Add => localization.text(MessageId::HubSetupDescAdd),
            SetupKind::Join => localization.text(MessageId::HubSetupDescJoin),
            SetupKind::Recover => localization.text(MessageId::HubSetupDescRecover),
        });
        egui::Grid::new("hub setup").num_columns(2).show(ui, |ui| {
            if form.kind != SetupKind::First {
                let name = ui.label(if form.kind == SetupKind::Recover {
                    localization.text(MessageId::HubFieldRecoveryCode)
                } else {
                    localization.text(MessageId::HubFieldCode)
                });
                let field = egui::TextEdit::singleline(&mut form.code).desired_width(FIELD_WIDTH);
                ui.add(field).labelled_by(name.id);
                ui.end_row();
            }
            let name = ui.label(localization.text(MessageId::HubFieldComputerName));
            let field = egui::TextEdit::singleline(&mut form.computer);
            let field = field
                .desired_width(FIELD_WIDTH)
                .char_limit(MAX_COMPUTER_NAME);
            ui.add(field).labelled_by(name.id);
            ui.end_row();
            if form.kind == SetupKind::Join {
                let name = ui.label(localization.text(MessageId::HubFieldYourName));
                let field = egui::TextEdit::singleline(&mut form.name);
                let field = field
                    .desired_width(FIELD_WIDTH)
                    .char_limit(MAX_COMPUTER_NAME)
                    .hint_text(localization.text(MessageId::HubFieldYourNameHint));
                ui.add(field).labelled_by(name.id);
                ui.end_row();
            }
        });
        let has_name = form.kind != SetupKind::Join || !form.name.trim().is_empty();
        let has_code = form.kind == SetupKind::First || !form.code.trim().is_empty();
        let is_complete = has_code && has_name && !form.computer.trim().is_empty();
        let text = match form.kind {
            SetupKind::First => localization.text(MessageId::HubButtonSetUp),
            SetupKind::Add => localization.text(MessageId::HubButtonConnectComputer),
            SetupKind::Join => localization.text(MessageId::HubButtonJoinProject),
            SetupKind::Recover => localization.text(MessageId::HubButtonRecover),
        };
        let mut starts = false;
        ui.horizontal(|ui| {
            let button = ui.add_enabled(is_complete, egui::Button::new(text));
            starts = button.clicked();
            if ui
                .button(localization.text(MessageId::DialogCancel))
                .clicked()
            {
                self.hub.setup = None;
                self.hub.problem = None;
            }
        });
        if starts {
            self.set_up_hub(ui.ctx());
        }
    }

    fn ui_connected_hub(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        if !self.hub.was_asked && !self.hub.is_busy {
            self.check_hub(ui.ctx());
        }
        let hub = &self.settings.collaboration.hub;
        let address = hub.address();
        let server = address.map_or_else(|_| hub.server.clone(), |a| a.origin().to_string());
        let own = hub.key_id;
        ui.horizontal(|ui| {
            let args = MessageArgs::new().with("server", server.as_str());
            ui.label(localization.format(MessageId::HubConnectedServer, &args));
            if ui
                .button(localization.text(MessageId::HubButtonChangeServer))
                .clicked()
            {
                self.hub.question = Some(Question::ChangeServer);
            }
        });
        if let Some(status) = &self.hub.status {
            if self.hub.problem.is_none() {
                let args = MessageArgs::new().with("version", status.version.0.as_str());
                ui.label(localization.format(MessageId::HubStatusConnected, &args));
            }
            if hub.is_guest {
                ui.weak(localization.text(MessageId::HubGuestDescription));
            }
            ui.add_space(4.0);
            ui.label(if hub.is_guest {
                localization.text(MessageId::HubComputersGuest)
            } else {
                localization.text(MessageId::HubComputersOwner)
            });
            egui::Grid::new("hub computers")
                .num_columns(3)
                .striped(true)
                .show(ui, |ui| {
                    for computer in &status.computers {
                        ui.label(&computer.label);
                        let date = computer.created_at.with_timezone(&Local);
                        let date_text = date.format("%Y-%m-%d").to_string();
                        let args = MessageArgs::new().with("date", date_text.as_str());
                        ui.weak(localization.format(MessageId::HubComputerSince, &args));
                        if own == Some(computer.id) {
                            ui.weak(localization.text(MessageId::HubComputerThis));
                        } else if ui
                            .button(localization.text(MessageId::ActionRemove))
                            .clicked()
                        {
                            self.hub.question = Some(Question::Remove(computer.clone()));
                        }
                        ui.end_row();
                    }
                });
        }
        if self.hub.has_lost_code {
            ui.colored_label(
                ui.visuals().warn_fg_color,
                localization.text(MessageId::HubWarningLostCode),
            );
        }
        self.ui_pairing_code(ui);
        ui.horizontal(|ui| {
            let hint = localization.text(MessageId::HubButtonAddComputerHint);
            if ui
                .button(localization.text(MessageId::HubButtonAddComputer))
                .on_hover_text(hint)
                .clicked()
            {
                self.create_pairing_code(ui.ctx());
            }
            let hint = localization.text(MessageId::HubButtonNewRecoveryCodeHint);
            let button = egui::Button::new(localization.text(MessageId::HubButtonNewRecoveryCode));
            if !self.settings.collaboration.hub.is_guest
                && ui.add(button).on_hover_text(hint).clicked()
            {
                self.hub.question = Some(Question::NewRecoveryCode);
            }
            if ui
                .button(localization.text(MessageId::ActionRefresh))
                .clicked()
            {
                self.check_hub(ui.ctx());
            }
            if ui
                .button(localization.text(MessageId::HubButtonDisconnect))
                .clicked()
            {
                self.hub.question = Some(Question::Disconnect);
            }
        });
        if self.hub.can_forget {
            let text = localization.text(MessageId::HubButtonDisconnectLocal);
            let hint = localization.text(MessageId::HubButtonDisconnectLocalHint);
            if ui.button(text).on_hover_text(hint).clicked() {
                self.disconnect_hub(ui.ctx(), true);
            }
        }
    }

    fn ui_pairing_code(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let Some(shown) = &self.hub.code else {
            return;
        };
        let left = shown.ends_at.saturating_duration_since(Instant::now());
        if left.is_zero() {
            self.hub.code = None;
            return;
        }
        ui.group(|ui| {
            ui.label(localization.text(MessageId::HubPairingCodeLabel));
            ui.horizontal(|ui| {
                ui.label(
                    egui::RichText::new(grouped(&shown.code))
                        .monospace()
                        .strong(),
                );
                if ui
                    .button(localization.text(MessageId::ActionCopy))
                    .clicked()
                {
                    ui.copy_text(shown.code.clone());
                }
            });
            let minutes = left.as_secs().div_ceil(60).to_string();
            let args = MessageArgs::new().with("minutes", minutes.as_str());
            ui.weak(localization.format(MessageId::HubPairingCodeExpiry, &args));
            ui.colored_label(
                ui.visuals().warn_fg_color,
                localization.text(MessageId::HubPairingCodeWarning),
            );
        });
        ui.ctx().request_repaint_after(Duration::from_secs(5));
    }

    fn ui_hub_question(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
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
                let args = MessageArgs::new().with("name", computer.label.as_str());
                let title = localization.format(MessageId::HubQuestionRemoveTitle, &args);
                let text = localization.text(MessageId::HubQuestionRemoveText);
                let accept = localization.text(MessageId::ActionRemove);
                ui_confirm_localized(ctx, &localization, &title, &text, &accept)
            }
            Question::Disconnect => {
                let only_kind = if computers == Some(1) {
                    "only"
                } else {
                    "other"
                };
                let args = MessageArgs::new().with("only-kind", only_kind);
                let text = localization.format(MessageId::HubQuestionDisconnectText, &args);
                let title = localization.text(MessageId::HubQuestionDisconnectTitle);
                let accept = localization.text(MessageId::HubButtonDisconnectConfirm);
                ui_confirm_localized(ctx, &localization, &title, &text, &accept)
            }
            Question::ChangeServer => {
                let text = localization.text(MessageId::HubQuestionChangeServerText);
                let title = localization.text(MessageId::HubQuestionChangeServerTitle);
                let accept = localization.text(MessageId::ActionChange);
                ui_confirm_localized(ctx, &localization, &title, &text, &accept)
            }
            Question::NewRecoveryCode => {
                let text = localization.text(MessageId::HubQuestionNewRecoveryCodeText);
                let title = localization.text(MessageId::HubQuestionNewRecoveryCodeTitle);
                let accept = localization.text(MessageId::HubButtonCreateConfirm);
                ui_confirm_localized(ctx, &localization, &title, &text, &accept)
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

    /// The certificate that the Hub offered, on top of everything until the user decides (ADR-070).
    fn ui_hub_certificate(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        let Some(offered) = self.hub.certificate.clone() else {
            return;
        };
        let mut trust = false;
        let mut decline = false;
        egui::Modal::new(egui::Id::unique("hub certificate")).show(ctx, |ui| {
            ui.set_width(420.0);
            ui.heading(localization.text(MessageId::HubCertificateTitle));
            let args = MessageArgs::new().with("server", offered.server.as_str());
            ui.label(localization.format(MessageId::HubCertificateDescription, &args));
            ui.add_space(6.0);
            egui::Grid::new("hub certificate")
                .num_columns(2)
                .show(ui, |ui| {
                    let row = |ui: &mut egui::Ui, label: String, value: String| {
                        ui.label(label);
                        let value = egui::RichText::new(value).monospace();
                        ui.add(egui::Label::new(value).selectable(true));
                        ui.end_row();
                    };
                    row(
                        ui,
                        localization.text(MessageId::HubCertificateSubject),
                        offered.info.subject.clone(),
                    );
                    row(
                        ui,
                        localization.text(MessageId::HubCertificateIssuer),
                        offered.info.issuer.clone(),
                    );
                    let args = MessageArgs::new()
                        .with("from", offered.info.valid_from.as_str())
                        .with("until", offered.info.valid_until.as_str());
                    row(
                        ui,
                        localization.text(MessageId::HubCertificateValidity),
                        localization.format(MessageId::HubCertificateValid, &args),
                    );
                });
            ui.add_space(6.0);
            ui.label(localization.text(MessageId::HubCertificateFingerprint));
            ui.horizontal(|ui| {
                let fingerprint =
                    egui::RichText::new(grouped(&offered.info.fingerprint)).monospace();
                ui.add(egui::Label::new(fingerprint).selectable(true));
                if ui
                    .button(localization.text(MessageId::ActionCopy))
                    .clicked()
                {
                    ui.copy_text(grouped(&offered.info.fingerprint));
                }
            });
            if offered.changed {
                ui.add_space(4.0);
                ui.colored_label(
                    ui.visuals().warn_fg_color,
                    localization.text(MessageId::HubCertificateChanged),
                );
            }
            ui.add_space(6.0);
            ui.label(localization.text(MessageId::HubCertificateWarning));
            ui.add_space(6.0);
            ui.horizontal(|ui| {
                if ui
                    .button(localization.text(MessageId::HubButtonTrustCertificate))
                    .clicked()
                {
                    trust = true;
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    .clicked()
                {
                    decline = true;
                }
            });
        });
        if trust {
            // Save the fingerprint for this server, and try the connection again.
            let trusted = TrustedCertificate {
                server: offered.server.clone(),
                fingerprint: offered.info.fingerprint.clone(),
            };
            self.settings.collaboration.hub.trust_certificate(trusted);
            self.hub.certificate = None;
            self.save_settings();
            // A running watch keeps the certificates it was started with, so it
            // starts again with the saved fingerprint (ADR-070).
            self.library.shared.stop();
            // Repeat what failed: the setup with the entered code, or the check.
            if self.hub.setup.is_some() {
                self.set_up_hub(ctx);
            } else {
                self.check_hub(ctx);
            }
        } else if decline {
            self.hub.certificate = None;
            self.hub.problem = Some(HubProblem::Hub(offered.error));
        }
    }

    /// Render the recovery code, on top of everything until the user has saved it.
    pub(crate) fn ui_recovery_code(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        let Some(recovery) = &mut self.hub.recovery_code else {
            return;
        };
        let mut is_done = false;
        egui::Modal::new(egui::Id::unique("recovery code")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading(localization.text(MessageId::HubRecoveryCodeTitle));
            ui.label(localization.text(MessageId::HubRecoveryCodeDescription));
            ui.add_space(6.0);
            let code = egui::RichText::new(grouped(&recovery.code)).monospace();
            ui.add(egui::Label::new(code.size(16.0).strong()).selectable(true));
            if ui
                .button(localization.text(MessageId::ActionCopy))
                .clicked()
            {
                ui.copy_text(recovery.code.clone());
            }
            ui.add_space(6.0);
            let text = localization.text(MessageId::HubRecoveryCodeSavedToggle);
            ui.toggle(&mut recovery.is_saved, text);
            ui.add_space(6.0);
            let button = ui.add_enabled(
                recovery.is_saved,
                egui::Button::new(localization.text(MessageId::HubButtonDone)),
            );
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
                self.hub.problem = Some(HubProblem::Hub(e));
                return;
            }
        };
        self.hub.is_busy = true;
        let trusted = self.settings.collaboration.hub.trusted_certificates.clone();
        let work = work(HubConnection::new(
            address,
            Arc::clone(&self.api_keys),
            trusted,
        ));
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
                let id = if has_key_id {
                    MessageId::HubStatusDisconnected
                } else {
                    MessageId::HubStatusDisconnectedRemoval
                };
                self.show_message(id, &MessageArgs::new());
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
                let e = to_hub_error(e);
                if let Some(offered) = self.offered_certificate(&e) {
                    self.hub.certificate = Some(offered);
                } else if e == HubError::KeyRefused && self.settings.collaboration.hub.is_connected
                {
                    self.lose_hub_access();
                } else if self.settings.collaboration.hub.is_connected {
                    self.hub.problem = Some(HubProblem::NameNotSaved(e));
                } else {
                    self.hub.problem = Some(HubProblem::Hub(e));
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
                if let Some(offered) = self.offered_certificate(&e) {
                    self.hub.certificate = Some(offered);
                    return;
                }
                self.hub.problem = Some(if e.is_uncertain() {
                    HubProblem::UncertainSetup(e)
                } else {
                    HubProblem::Hub(e)
                });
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
        self.show_message(MessageId::HubStatusConnectedSuccess, &MessageArgs::new());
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
        } else if let Some(offered) = self.offered_certificate(&e) {
            // The user sees the certificate and decides (ADR-070).
            self.hub.certificate = Some(offered);
        } else {
            self.hub.problem = Some(HubProblem::Hub(e));
        }
    }

    /// The certificate that the Hub offered and that this computer does not trust, if the error
    /// is one (ADR-070).
    fn offered_certificate(&self, e: &HubError) -> Option<OfferedCertificate> {
        let HubError::Connection {
            problem:
                ConnectionProblem::Certificate {
                    server,
                    certificate: Some(info),
                },
            ..
        } = e
        else {
            return None;
        };
        let changed =
            certificate_changed(&self.settings.collaboration.hub, server, &info.fingerprint);
        Some(OfferedCertificate {
            error: e.clone(),
            server: server.clone(),
            info: info.as_ref().clone(),
            changed,
        })
    }

    /// The key was revoked. Nothing on this computer is deleted.
    pub(crate) fn lose_hub_access(&mut self) {
        self.settings.collaboration.hub.disconnect();
        self.hub.forget_connection();
        self.hub.problem = Some(HubProblem::KeyRefusedAccessLost);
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
    // This is persisted and sent attribution data, not UI prose.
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
        let mut names: Vec<_> = json.as_object().unwrap().keys().cloned().collect();
        // The order of the keys must not matter; a dependency can turn on the
        // `preserve_order` feature of serde_json for everyone.
        names.sort();
        let expected = [
            "is_connected",
            "is_guest",
            "is_on",
            "key_id",
            "port",
            "server",
            "trusted_certificates",
        ];
        assert_eq!(names, expected);
    }

    #[test]
    fn test_trusting_a_certificate_replaces_the_one_for_the_same_server() {
        let mut hub = HubSettings::default();
        let certificate = |fingerprint: &str| TrustedCertificate {
            server: "https://hub.example.com".into(),
            fingerprint: fingerprint.into(),
        };
        hub.trust_certificate(certificate("aa"));
        hub.trust_certificate(TrustedCertificate {
            server: "https://other.example.com".into(),
            fingerprint: "bb".into(),
        });
        // A changed certificate replaces the saved one, another server keeps its own.
        hub.trust_certificate(certificate("cc"));
        assert_eq!(
            hub.trusted_certificates,
            vec![
                TrustedCertificate {
                    server: "https://other.example.com".into(),
                    fingerprint: "bb".into(),
                },
                certificate("cc"),
            ]
        );
        assert!(certificate_changed(&hub, "https://hub.example.com", "dd"));
        assert!(!certificate_changed(&hub, "https://hub.example.com", "cc"));
        assert!(!certificate_changed(&hub, "https://new.example.com", "dd"));
    }

    #[test]
    fn test_trusted_certificates_survive_saving_the_settings() {
        let mut hub = HubSettings::default();
        hub.trust_certificate(TrustedCertificate {
            server: "https://hub.example.com".into(),
            fingerprint: "aa".into(),
        });
        let json = serde_json::to_string(&hub).unwrap();
        let read: HubSettings = serde_json::from_str(&json).unwrap();
        assert_eq!(read.trusted_certificates, hub.trusted_certificates);
        // Settings without the field, from an earlier version, still load.
        let read: HubSettings = serde_json::from_str("{}").unwrap();
        assert!(read.trusted_certificates.is_empty());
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

    #[test]
    fn hub_error_message_maps_every_variant_without_english_matching() {
        use lumenark_services::{AddressProblem, ConnectionProblem};

        let cases: Vec<(HubError, MessageId)> = vec![
            (
                HubError::Address(AddressProblem::Empty),
                MessageId::HubErrorAddress,
            ),
            (
                HubError::Address(AddressProblem::Invalid("x".into())),
                MessageId::HubErrorAddress,
            ),
            (
                HubError::Address(AddressProblem::HasCredentials),
                MessageId::HubErrorAddress,
            ),
            (
                HubError::Address(AddressProblem::HasExtra("h".into())),
                MessageId::HubErrorAddress,
            ),
            (
                HubError::Address(AddressProblem::NeedsHttps),
                MessageId::HubErrorAddress,
            ),
            (
                HubError::Address(AddressProblem::InvalidPort),
                MessageId::HubErrorAddress,
            ),
            (
                HubError::Connection {
                    problem: ConnectionProblem::Disconnected {
                        server: "https://hub.example.com".into(),
                    },
                    may_have_arrived: true,
                },
                MessageId::HubErrorConnection,
            ),
            (
                HubError::Connection {
                    problem: ConnectionProblem::Certificate {
                        server: "https://hub.example.com".into(),
                        certificate: None,
                    },
                    may_have_arrived: false,
                },
                MessageId::HubErrorConnection,
            ),
            (
                HubError::Connection {
                    problem: ConnectionProblem::Timeout {
                        server: "https://hub.example.com".into(),
                    },
                    may_have_arrived: true,
                },
                MessageId::HubErrorConnection,
            ),
            (
                HubError::Connection {
                    problem: ConnectionProblem::Unreachable {
                        server: "https://hub.example.com".into(),
                    },
                    may_have_arrived: false,
                },
                MessageId::HubErrorConnection,
            ),
            (
                HubError::Connection {
                    problem: ConnectionProblem::Raw("Offline".into()),
                    may_have_arrived: true,
                },
                MessageId::HubErrorConnection,
            ),
            (
                HubError::NotAHub("https://hub.example.com".into()),
                MessageId::HubErrorNotAHub,
            ),
            (
                HubError::HubIsNewer("0.2.0".into()),
                MessageId::HubErrorHubIsNewer,
            ),
            (
                HubError::HubIsOlder("0.1.0".into()),
                MessageId::HubErrorHubIsOlder,
            ),
            (HubError::KeyRefused, MessageId::HubErrorKeyRefused),
            (HubError::AlreadySetUp, MessageId::HubErrorAlreadySetUp),
            (HubError::InvalidCode, MessageId::HubErrorInvalidCode),
            (HubError::NotAllowed, MessageId::HubErrorNotAllowed),
            (HubError::NeedsHttps, MessageId::HubErrorNeedsHttps),
            (
                HubError::Busy(Duration::from_secs(60)),
                MessageId::HubErrorBusy,
            ),
            (HubError::NotFound, MessageId::HubErrorNotFound),
            (HubError::AccessEnded, MessageId::HubErrorAccessEnded),
            (HubError::NotReady, MessageId::HubErrorNotReady),
            (HubError::TooLarge, MessageId::HubErrorTooLarge),
            (
                HubError::Refused("bad code".into()),
                MessageId::HubErrorRefused,
            ),
            (
                HubError::Hub("database error".into()),
                MessageId::HubErrorHub,
            ),
            (
                HubError::Local("keychain locked".into()),
                MessageId::HubErrorLocal,
            ),
        ];
        for (error, expected_id) in cases {
            let (id, _) = hub_error_message(&error);
            assert_eq!(id, expected_id, "{error:?}");
        }
    }

    #[test]
    fn hub_error_text_matches_the_legacy_display_for_every_variant() {
        use lumenark_services::{AddressProblem, ConnectionProblem};

        let localization = Localizer::bootstrap();
        let cases: Vec<HubError> = vec![
            HubError::Address(AddressProblem::Empty),
            HubError::Address(AddressProblem::Invalid("two words".into())),
            HubError::Address(AddressProblem::HasCredentials),
            HubError::Address(AddressProblem::HasExtra("hub.example.com".into())),
            HubError::Address(AddressProblem::NeedsHttps),
            HubError::Address(AddressProblem::InvalidPort),
            HubError::Connection {
                problem: ConnectionProblem::Disconnected {
                    server: "https://hub.example.com".into(),
                },
                may_have_arrived: true,
            },
            HubError::Connection {
                problem: ConnectionProblem::Certificate {
                    server: "https://hub.example.com".into(),
                    certificate: None,
                },
                may_have_arrived: false,
            },
            HubError::Connection {
                problem: ConnectionProblem::Timeout {
                    server: "https://hub.example.com".into(),
                },
                may_have_arrived: true,
            },
            HubError::Connection {
                problem: ConnectionProblem::Unreachable {
                    server: "https://hub.example.com".into(),
                },
                may_have_arrived: false,
            },
            HubError::Connection {
                problem: ConnectionProblem::Raw("Offline".into()),
                may_have_arrived: true,
            },
            HubError::NotAHub("https://hub.example.com".into()),
            HubError::HubIsNewer("0.2.0".into()),
            HubError::HubIsOlder("0.1.0".into()),
            HubError::KeyRefused,
            HubError::AlreadySetUp,
            HubError::InvalidCode,
            HubError::NotAllowed,
            HubError::NeedsHttps,
            HubError::Busy(Duration::from_secs(60)),
            HubError::NotFound,
            HubError::AccessEnded,
            HubError::NotReady,
            HubError::TooLarge,
            HubError::Refused("bad code".into()),
            HubError::Hub("database error".into()),
            HubError::Local("keychain locked".into()),
        ];
        for error in cases {
            // The localized English output must be byte-identical to the
            // legacy Display text, so existing raw call sites are unchanged.
            assert_eq!(
                hub_error_text(&localization, &error),
                error.to_string(),
                "{error:?}"
            );
        }
    }

    #[test]
    fn hub_problem_renders_from_neutral_descriptors() {
        let localization = Localizer::bootstrap();

        let problem = HubProblem::Hub(HubError::KeyRefused);
        assert_eq!(
            problem.render(&localization),
            "The Hub does not accept the key of this computer any more. Connect it again"
        );

        let problem = HubProblem::UncertainSetup(HubError::Hub("database error".into()));
        assert_eq!(
            problem.render(&localization),
            "The Hub has a problem: database error. It may have worked anyway, so try again"
        );

        let problem = HubProblem::NameNotSaved(HubError::Local("offline".into()));
        assert_eq!(
            problem.render(&localization),
            "The Hub did not get your name. Save it again. offline"
        );

        let problem = HubProblem::KeyRefusedAccessLost;
        assert_eq!(
            problem.render(&localization),
            "The Hub does not accept the key of this computer any more. Connect it again. Your photos and edits are still here"
        );
    }

    #[test]
    fn connection_may_have_arrived_is_preserved_as_select_logic() {
        use lumenark_services::ConnectionProblem;

        let arrived = HubError::Connection {
            problem: ConnectionProblem::Timeout {
                server: "https://hub.example.com".into(),
            },
            may_have_arrived: true,
        };
        assert!(arrived.is_uncertain());

        let not_arrived = HubError::Connection {
            problem: ConnectionProblem::Unreachable {
                server: "https://hub.example.com".into(),
            },
            may_have_arrived: false,
        };
        assert!(!not_arrived.is_uncertain());

        // Hub(_) is always uncertain; other variants are not.
        assert!(HubError::Hub("x".into()).is_uncertain());
        assert!(!HubError::KeyRefused.is_uncertain());
        assert!(!HubError::Local("x".into()).is_uncertain());
    }
}
