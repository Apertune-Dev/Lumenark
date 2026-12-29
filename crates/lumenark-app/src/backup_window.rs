//! Backups of the catalog: the window for them, and the question when the app closes. What happens
//! with a damaged catalog is in [`recovery`].

use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, Utc};
use eframe::egui;
use lumenark_catalog::{Catalog, CatalogError, needs_update};
use lumenark_services::{
    AddOnFailure, AddOnKind, BackupFile, BackupInterval, BackupKind, BackupSettings, Backups,
    RestoreReport, RestoredAddOns, RestoredSettings, ServiceError,
};

use crate::app::LumenarkApp;
use crate::export::run::progress_bar;
use crate::library::description_editor::DescriptionReader;
use crate::library::shared_projects::SharedProjects;
use crate::library::sidebar::ui_confirm_with_localized;
use crate::library::view::photo_count_localized;
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage, TECHNICAL_DETAILS};
use crate::print::print_progress_bar;
use crate::settings::window::centered;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

mod recovery;

use recovery::Recovery;

#[derive(Default)]
pub(crate) struct BackupWindow {
    is_open: bool,
    /// `None` while they are read.
    files: Option<Vec<BackupFile>>,
    /// The backup to restore if the user agrees.
    question: Option<Question>,
    is_backing_up: bool,
    is_restoring: bool,
    updating: Updating,
    closing: Closing,
    /// Why there is no catalog. Kept as a neutral descriptor and rendered
    /// again in the active catalog, rather than cached as English text.
    problem: Option<BackupErrorInfo>,
    recovery: Recovery,
    /// Shown until the user closes it, because photos can look different.
    add_ons: Option<RestoredAddOns>,
}

/// The raw identity of a backup in the restore question. In particular, do
/// not store the English phrase "the backup from …" as a prelocalized name.
#[derive(Clone, Debug)]
enum QuestionName {
    File(String),
    BackupTime(String),
}

struct Question {
    path: PathBuf,
    name: QuestionName,
    with_settings: bool,
}

fn question_title(localization: &Localizer, name: &QuestionName) -> String {
    match name {
        QuestionName::File(name) => {
            let args = MessageArgs::new().with("name", name.as_str());
            localization.format(MessageId::BackupRestoreFileQuestion, &args)
        }
        QuestionName::BackupTime(time) => {
            let args = MessageArgs::new().with("time", time.as_str());
            localization.format(MessageId::BackupRestoreListQuestion, &args)
        }
    }
}

/// The operation whose error presentation a descriptor belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BackupOperation {
    Update,
    Closing,
    Create,
    List,
    Restore,
    CatalogOpenStatus,
    CatalogOpenProblem,
    /// The failed step of the damaged-catalog recovery window.
    Recovery,
}

/// Presentation-neutral backup error data. Structured service/catalog variants
/// are mapped by their Rust identity; all other diagnostics remain raw
/// technical details. No display string is matched to infer a failure kind.
#[derive(Clone, Debug)]
struct BackupErrorInfo {
    operation: BackupOperation,
    kind: &'static str,
    path: String,
    found: String,
    supported: String,
    details: String,
}

impl BackupErrorInfo {
    fn raw(operation: BackupOperation, error: &dyn std::error::Error) -> Self {
        Self {
            operation,
            kind: "raw",
            path: String::new(),
            found: String::new(),
            supported: String::new(),
            details: error.to_string(),
        }
    }

    /// Raw diagnostic text whose variant identity was already lost before this
    /// boundary, for example a string flattened in services. It keeps the raw
    /// branch of the operation's kind table.
    fn from_details(operation: BackupOperation, details: String) -> Self {
        Self {
            operation,
            kind: "raw",
            path: String::new(),
            found: String::new(),
            supported: String::new(),
            details,
        }
    }

    /// What a check of the whole catalog found.
    fn from_check(details: String) -> Self {
        Self::from_details(BackupOperation::CatalogOpenProblem, details)
    }

    fn from_task(
        operation: BackupOperation,
        error: &(dyn std::error::Error + Send + Sync + 'static),
    ) -> Self {
        let mut info = Self::raw(operation, error);
        let Some(service) = error.downcast_ref::<ServiceError>() else {
            return info;
        };
        match service {
            ServiceError::RestoreFromItself => info.kind = "restore-from-itself",
            ServiceError::BackupMissing(path) => {
                info.kind = "backup-missing";
                info.path = path.display().to_string();
            }
            ServiceError::DamagedCopy => info.kind = "damaged-copy",
            ServiceError::Catalog(error) => info.map_catalog(error),
            _ => {}
        }
        info
    }

    fn from_catalog(operation: BackupOperation, error: &CatalogError) -> Self {
        let mut info = Self::raw(operation, error);
        info.map_catalog(error);
        info
    }

    fn map_catalog(&mut self, error: &CatalogError) {
        match error {
            CatalogError::UnsupportedVersion { found, supported } => {
                self.kind = "catalog-unsupported-version";
                self.found = found.to_string();
                self.supported = supported.to_string();
            }
            CatalogError::NotFound(path) => {
                self.kind = "catalog-not-found";
                self.path = path.clone();
            }
            CatalogError::InUse => self.kind = "catalog-in-use",
            CatalogError::Damaged(details) => {
                self.kind = "catalog-damaged";
                // The catalog variant supplies the stable wrapper; only its
                // payload is a raw diagnostic.
                self.details = details.clone();
            }
            _ => {}
        }
    }

    fn with_operation(&self, operation: BackupOperation) -> Self {
        let mut info = self.clone();
        info.operation = operation;
        info
    }

    fn message_id(&self) -> MessageId {
        match self.operation {
            BackupOperation::Update => MessageId::BackupErrorUpdate,
            BackupOperation::Closing => MessageId::BackupErrorClosing,
            BackupOperation::Create => MessageId::BackupErrorCreate,
            BackupOperation::List => MessageId::BackupErrorList,
            BackupOperation::Restore => MessageId::BackupErrorRestore,
            BackupOperation::CatalogOpenStatus => MessageId::BackupCatalogOpenStatus,
            BackupOperation::CatalogOpenProblem => MessageId::BackupCatalogOpenProblem,
            BackupOperation::Recovery => MessageId::RecoveryReason,
        }
    }

    fn args(&self) -> MessageArgs<'_> {
        MessageArgs::new()
            .with("kind", self.kind)
            .with("path", self.path.as_str())
            .with("found", self.found.as_str())
            .with("supported", self.supported.as_str())
            .with(TECHNICAL_DETAILS, self.details.as_str())
    }

    fn text(&self, localization: &Localizer) -> String {
        localization.format(self.message_id(), &self.args())
    }
}

/// Render a list through complete one/two/many catalog messages. The recursive
/// `rest` value is created for this call only and is never cached. Raw names
/// remain raw arguments; stable failure descriptions are rendered afresh.
fn add_on_list(localization: &Localizer, names: &[String]) -> String {
    match names {
        [] => String::new(),
        [name] => {
            let args = MessageArgs::new().with("name", name.as_str());
            localization.format(MessageId::BackupAddOnListOne, &args)
        }
        [first, second] => {
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("second", second.as_str());
            localization.format(MessageId::BackupAddOnListTwo, &args)
        }
        [first, rest @ ..] => {
            let rest = add_on_list(localization, rest);
            let args = MessageArgs::new()
                .with("first", first.as_str())
                .with("rest", rest.as_str());
            localization.format(MessageId::BackupAddOnListMany, &args)
        }
    }
}

fn add_on_failure_list(localization: &Localizer, failures: &[AddOnFailure]) -> String {
    let names: Vec<String> = failures
        .iter()
        .map(|failure| match failure {
            AddOnFailure::Raw(name) => name.clone(),
            AddOnFailure::LookList => localization.text(MessageId::BackupAddOnFailureLookList),
            AddOnFailure::PluginDisabledList => {
                localization.text(MessageId::BackupAddOnFailurePluginDisabledList)
            }
        })
        .collect();
    add_on_list(localization, &names)
}

/// Tell why photos can look different after restoring. Returns whether the user closes it.
fn ui_add_on_report(
    ctx: &egui::Context,
    add_ons: &RestoredAddOns,
    localization: &Localizer,
) -> bool {
    let mut is_done = false;
    let modal = egui::Modal::new(egui::Id::unique("restored add-ons")).show(ctx, |ui| {
        ui.set_width(420.0);
        ui.heading(localization.text(MessageId::BackupAddOnsTitle));
        egui::ScrollArea::vertical()
            .max_height(360.0)
            .show(ui, |ui| {
                if !add_ons.missing.is_empty() {
                    ui.add_space(4.0);
                    ui.label(localization.text(MessageId::BackupAddOnsMissingLabel));
                    egui::Grid::new("missing add-ons")
                        .num_columns(3)
                        .show(ui, |ui| {
                            for missing in &add_ons.missing {
                                ui.weak(add_on_kind_label(localization, missing.kind));
                                // Add-on names are raw user/plugin values, not catalog text.
                                ui.label(&missing.name);
                                ui.weak(photo_count_localized(localization, missing.photo_count));
                                ui.end_row();
                            }
                        });
                    ui.label(localization.text(MessageId::BackupAddOnsMissingHelp));
                }
                if !add_ons.failed.is_empty() {
                    ui.add_space(4.0);
                    ui.label(localization.text(MessageId::BackupAddOnsFailedLabel));
                    ui.strong(add_on_failure_list(localization, &add_ons.failed));
                }
                if !add_ons.other_versions.is_empty() {
                    ui.add_space(4.0);
                    ui.label(localization.text(MessageId::BackupAddOnsOtherVersionsLabel));
                    // These are raw plugin names, formatted as list arguments
                    // without translating or joining prose in Rust.
                    ui.strong(add_on_list(localization, &add_ons.other_versions));
                }
            });
        ui.add_space(8.0);
        is_done = ui
            .button(localization.text(MessageId::ActionClose))
            .clicked();
    });
    is_done || modal.should_close()
}

impl BackupWindow {
    pub fn is_restoring(&self) -> bool {
        self.is_restoring
    }

    /// Whether the user may be about to replace the catalog, or closes the app.
    pub fn uses_catalog(&self) -> bool {
        let is_closing = !matches!(self.closing, Closing::No);
        self.is_open
            || self.question.is_some()
            || self.is_restoring
            || !matches!(self.updating, Updating::No)
            || self.add_ons.is_some()
            || self.recovery.is_active()
            || is_closing
    }
}

/// What happens before this version of the app changes the format of the catalog.
#[derive(Default)]
enum Updating {
    #[default]
    No,
    BackingUp,
    /// The backup failed for this reason, so the user decides.
    Failed(BackupErrorInfo),
}

/// What happens before the app closes.
#[derive(Default)]
enum Closing {
    #[default]
    No,
    /// Whether to stop the running export or print.
    Working,
    /// Close when the export and the print have ended.
    WaitingForWork,
    /// Whether to create a backup first.
    Asking,
    BackingUp,
    /// The backup failed, for this reason.
    Failed(BackupErrorInfo),
    /// Nothing is left to ask.
    Ready,
}

/// What the user wants to do in the window.
enum Action {
    BackUp,
    /// Read the list again.
    Refresh,
    ChooseFolder,
    ChooseFile,
    Ask(Question),
}

impl LumenarkApp {
    fn backups(&self) -> Backups {
        Backups::new(
            crate::app::default_catalog(),
            crate::app::backup_files(),
            &self.settings.backup,
        )
    }

    /// Open the catalog when the app starts. If this version changes its format, back it up first,
    /// because older versions cannot open it afterwards.
    pub(crate) fn start_catalog(&mut self, ctx: &egui::Context) {
        let path = crate::app::default_catalog();
        // If something else uses it, the backup waits longer. Opening it reports other problems.
        let is_outdated = needs_update(&path).unwrap_or_else(|e| e.is_no_access());
        if path.exists() && is_outdated {
            self.backup_window.updating = Updating::BackingUp;
            let backups = self.backups();
            let work = move || backups.create_before_update();
            let to_result = TaskResult::BackedUpBeforeUpdate;
            self.tasks.run(ctx, work, to_result);
        } else {
            self.backup_window.updating = Updating::No;
            self.open_catalog(ctx);
        }
    }

    pub(crate) fn finish_backup_before_update(
        &mut self,
        ctx: &egui::Context,
        result: Result<Option<BackupFile>, TaskError>,
    ) {
        match result {
            Ok(backup) => {
                self.open_updated_catalog(ctx);
                if let Some(backup) = backup.filter(|_| self.catalog.is_some()) {
                    let path = backup.path.display().to_string();
                    let args = MessageArgs::new().with("path", path.as_str());
                    self.show_message(MessageId::BackupStatusUpdated, &args);
                }
            }
            // A damaged catalog cannot be backed up.
            Err(e) => {
                let info = BackupErrorInfo::from_task(BackupOperation::Update, e.as_ref());
                self.check_after_failed_backup(ctx, info);
            }
        }
    }

    fn open_updated_catalog(&mut self, ctx: &egui::Context) {
        self.backup_window.updating = Updating::No;
        self.backup_window.files = None;
        self.open_catalog(ctx);
        // There was no catalog when the app started.
        self.import.history.reload();
        self.missing_files.check();
    }

    /// Render the progress of the backup before an update, or what to do if it failed. Returns
    /// whether it is shown.
    fn ui_updating(&mut self, ctx: &egui::Context) -> bool {
        let reason = match &self.backup_window.updating {
            Updating::No => return false,
            Updating::BackingUp => {
                ui_progress(
                    ctx,
                    &self.localization.text(MessageId::BackupUpdateProgress),
                );
                return true;
            }
            Updating::Failed(reason) => reason,
        };
        let reason = reason.text(&self.localization);
        let (mut tries_again, mut continues, mut closes) = (false, false, false);
        egui::Modal::new(egui::Id::unique("updating")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.heading(self.localization.text(MessageId::UpdatingFailedTitle));
            ui.colored_label(ui.visuals().error_fg_color, reason.as_str());
            ui.label(self.localization.text(MessageId::UpdatingWarning));
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                tries_again = ui
                    .button(self.localization.text(MessageId::ActionTryAgain))
                    .clicked();
                continues = ui
                    .button(self.localization.text(MessageId::UpdatingContinue))
                    .clicked();
                closes = ui
                    .button(self.localization.text(MessageId::UpdatingClose))
                    .clicked();
            });
        });
        if tries_again {
            self.start_catalog(ctx);
        } else if continues {
            self.open_updated_catalog(ctx);
        } else if closes {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        true
    }

    /// Open the catalog. If that fails, show the backups.
    pub(crate) fn open_catalog(&mut self, ctx: &egui::Context) {
        let path = crate::app::default_catalog();
        let result = match crate::app::previous_catalog() {
            Some(previous) => Catalog::open_or_copy(&path, &previous),
            None => Catalog::open_or_create(&path),
        };
        match result {
            Ok(catalog) => {
                self.catalog = Some(catalog);
                // What could be undone belongs to the previous catalog.
                self.library.library = lumenark_services::Library::default();
                self.library.is_outdated = true;
                self.load_export_queue(crate::app::export_queue_path());
                self.backup_window.problem = None;
                self.retry_sidecars();
                self.watch_assistants(ctx);
                self.library.shared.check();
                self.description_reader = DescriptionReader::default();
                self.check_catalog(ctx);
            }
            Err(e) => {
                let problem =
                    BackupErrorInfo::from_catalog(BackupOperation::CatalogOpenProblem, &e);
                let status = problem.with_operation(BackupOperation::CatalogOpenStatus);
                let args = status.args();
                self.show_message_error_with_args(status.message_id(), &args, &e);
                self.backup_window.problem = Some(problem);
                let is_known =
                    e.is_no_access() || matches!(e, CatalogError::UnsupportedVersion { .. });
                if is_known {
                    self.backup_window.is_open = true;
                } else {
                    self.check_unusable_catalog(ctx);
                }
            }
        }
        self.refresh_catalog_info();
    }

    pub(crate) fn open_backups(&mut self) {
        self.backup_window.is_open = true;
        self.backup_window.files = None;
    }

    /// When the user closes the app, ask whether to create a backup first.
    fn ask_before_closing(&mut self, ctx: &egui::Context) {
        if !ctx.input(|i| i.viewport().close_requested()) {
            return;
        }
        if self.hub.needs_the_app() {
            self.show_message(MessageId::BackupCloseHubRecovery, &MessageArgs::new());
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            return;
        }
        match self.backup_window.closing {
            Closing::Ready => return,
            Closing::No
                if self.export_state.is_running() || self.print_state.progress().is_some() =>
            {
                self.backup_window.closing = Closing::Working;
            }
            Closing::No => {
                // Saving again on exit reports a failure. It would then be too early to ask.
                if self.catalog.is_none() || self.save_edits().is_err() {
                    return;
                }
                // Before the question, because this changes the catalog.
                self.finish_descriptions(&[]);
                self.write_last_sidecars();
                match self.backups().is_due(&self.settings.backup) {
                    Ok(true) => self.backup_window.closing = Closing::Asking,
                    Ok(false) => return,
                    Err(e) => {
                        let info = BackupErrorInfo::from_task(BackupOperation::Closing, &e);
                        self.backup_window.closing = Closing::Failed(info);
                    }
                }
            }
            // The question is still open.
            Closing::Working
            | Closing::WaitingForWork
            | Closing::Asking
            | Closing::BackingUp
            | Closing::Failed(_) => {}
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
    }

    /// Render the question before the app closes. Returns whether it is shown.
    fn ui_closing(&mut self, ctx: &egui::Context) -> bool {
        self.ask_before_closing(ctx);
        let localization = self.localization.clone();
        let (title, text, accept, close) = match &self.backup_window.closing {
            Closing::No | Closing::Ready => return false,
            Closing::Working | Closing::WaitingForWork => {
                self.ui_closing_work(ctx);
                return true;
            }
            Closing::BackingUp => {
                ui_progress(ctx, &localization.text(MessageId::BackupProgress));
                return true;
            }
            Closing::Asking => (
                localization.text(MessageId::ClosingBackupQuestion),
                localization.text(MessageId::BackupContent),
                localization.text(MessageId::ClosingBackupAccept),
                localization.text(MessageId::ClosingBackupWithout),
            ),
            Closing::Failed(reason) => (
                localization.text(MessageId::ClosingBackupFailedTitle),
                reason.text(&localization),
                localization.text(MessageId::ActionTryAgain),
                localization.text(MessageId::ClosingBackupCloseAnyway),
            ),
        };
        let is_question = matches!(self.backup_window.closing, Closing::Asking);
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("closing")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(title.as_str());
            ui.label(text.as_str());
            if is_question {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(localization.text(MessageId::BackupAskMe));
                    ui_interval(ui, &mut self.settings.backup.interval, &localization);
                });
            }
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button(accept.as_str()).clicked() {
                    answer = Some(Closing::BackingUp);
                }
                if ui.button(close.as_str()).clicked() {
                    answer = Some(Closing::Ready);
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    .clicked()
                {
                    answer = Some(Closing::No);
                }
            });
        });
        let answer = answer.or(modal.should_close().then_some(Closing::No));
        if let Some(answer) = answer {
            match answer {
                Closing::BackingUp => {
                    self.save_settings();
                    let (backups, settings) = (self.backups(), self.settings.backup.clone());
                    let work = move || backups.create_on_exit(&settings);
                    self.tasks.run(ctx, work, TaskResult::BackedUp);
                }
                Closing::Ready => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                _ => {}
            }
            self.backup_window.closing = answer;
        }
        true
    }

    /// Ask what to do with the running export or print, or show its progress until the app closes.
    fn ui_closing_work(&mut self, ctx: &egui::Context) {
        let export = self.export_state.progress();
        let print = self.print_state.progress();
        let localization = &self.localization;
        let (question, waiting, (bar, text), hint) = if let Some(progress) = export {
            (
                localization.text(MessageId::ClosingExportTitle),
                if progress.is_cancelled() {
                    localization.text(MessageId::ClosingExportWaitingCurrent)
                } else {
                    localization.text(MessageId::ClosingExportWaiting)
                },
                progress_bar(progress, localization),
                localization.text(MessageId::ClosingExportHint),
            )
        } else if let Some(progress) = print {
            (
                localization.text(MessageId::ClosingPrintTitle),
                localization.text(MessageId::ClosingPrintWaiting),
                print_progress_bar(progress, localization),
                localization.text(MessageId::ClosingPrintHint),
            )
        } else {
            // It has ended. The next question may be about a backup.
            self.backup_window.closing = Closing::No;
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        };
        let is_waiting = matches!(self.backup_window.closing, Closing::WaitingForWork);
        let is_cancelled = export.is_none_or(|progress| progress.is_cancelled())
            && print.is_none_or(|progress| progress.is_cancelled());
        let mut answer = None;
        let modal = egui::Modal::new(egui::Id::unique("closing work")).show(ctx, |ui| {
            ui.set_width(380.0);
            ui.heading(if is_waiting { waiting } else { question });
            ui.add_space(4.0);
            ui.label(text);
            ui.add(bar.desired_height(6.0));
            ui.add_space(4.0);
            ui.label(hint);
            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if !is_waiting
                    && ui
                        .button(localization.text(MessageId::ClosingWorkFinish))
                        .clicked()
                {
                    answer = Some(Closing::WaitingForWork);
                }
                if !is_cancelled
                    && ui
                        .button(localization.text(MessageId::ClosingWorkStop))
                        .clicked()
                {
                    if let Some(progress) = export {
                        progress.cancel();
                    }
                    if let Some(progress) = print {
                        progress.cancel();
                    }
                    answer = Some(Closing::WaitingForWork);
                }
                if ui
                    .button(localization.text(MessageId::DialogCancel))
                    .on_hover_text(localization.text(MessageId::ClosingWorkCancelHint))
                    .clicked()
                {
                    answer = Some(Closing::No);
                }
            });
        });
        let answer = answer.or(modal.should_close().then_some(Closing::No));
        if let Some(answer) = answer {
            self.backup_window.closing = answer;
        }
    }

    fn show_backup_error(&mut self, info: BackupErrorInfo, error: &dyn std::error::Error) {
        let args = info.args();
        self.show_message_error_with_args(info.message_id(), &args, error);
    }

    pub(crate) fn finish_backup(
        &mut self,
        ctx: &egui::Context,
        result: Result<BackupFile, TaskError>,
    ) {
        if matches!(self.backup_window.closing, Closing::BackingUp) {
            self.backup_window.closing = match result {
                Ok(_) => {
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    Closing::Ready
                }
                Err(e) => {
                    let info = BackupErrorInfo::from_task(BackupOperation::Closing, e.as_ref());
                    Closing::Failed(info)
                }
            };
            return;
        }
        self.backup_window.is_backing_up = false;
        self.backup_window.files = None;
        match result {
            Ok(backup) => {
                let path = backup.path.display().to_string();
                let args = MessageArgs::new().with("path", path.as_str());
                self.show_message(MessageId::BackupStatusBackedUp, &args);
            }
            Err(e) => {
                let info = BackupErrorInfo::from_task(BackupOperation::Create, e.as_ref());
                self.show_backup_error(info, e.as_ref());
            }
        }
    }

    pub(crate) fn show_backup_list(&mut self, result: Result<Vec<BackupFile>, TaskError>) {
        self.backup_window.files = Some(match result {
            Ok(files) => files,
            Err(e) => {
                let info = BackupErrorInfo::from_task(BackupOperation::List, e.as_ref());
                self.show_backup_error(info, e.as_ref());
                Vec::new()
            }
        });
    }

    fn restore(&mut self, ctx: &egui::Context, question: Question) {
        if !self.may_close_session() {
            return;
        }
        // They are backed up first.
        self.save_settings();
        self.close_catalog();
        self.backup_window.is_restoring = true;
        let backups = self.backups();
        let work = move || backups.restore(&question.path, question.with_settings);
        self.tasks.run(ctx, work, TaskResult::Restored);
    }

    /// Stop everything that uses the catalog, because another file takes its place.
    fn close_catalog(&mut self) {
        self.end_publishing();
        self.close_everything();
        // Another connection must not change the catalog meanwhile.
        self.assistants.stop();
        self.library.shared = SharedProjects::default();
        self.catalog = None;
    }

    /// Open the catalog that took the place of another one.
    fn open_replaced_catalog(&mut self, ctx: &egui::Context) {
        // A photo that was opened meanwhile would not be saved.
        self.close_everything();
        self.open_catalog(ctx);
        // It belonged to the previous catalog.
        self.import.history.reload();
        self.library.thumbnails.invalidate_all();
        self.missing_files.check();
    }

    /// Whether nothing uses the catalog that would have to end before it can be replaced.
    fn can_replace_catalog(&self) -> bool {
        !self.import.is_running()
            && !self.import.is_choosing()
            && !self.watch.is_running()
            && !self.export_state.is_running()
            && !self.galleries.is_publishing()
            && !self.sidecars.is_running()
            && !self.missing_files.is_running()
            && !self.similar.is_running()
            && !self.merge.is_running()
            && !self.description_reader.is_running()
            && !self.backup_window.is_backing_up
    }

    pub(crate) fn finish_restore(
        &mut self,
        ctx: &egui::Context,
        result: Result<RestoreReport, TaskError>,
    ) {
        self.backup_window.is_restoring = false;
        self.backup_window.files = None;
        self.open_replaced_catalog(ctx);
        self.pause_restored_galleries();
        if result.is_ok() {
            self.reload_add_ons();
        }
        let settings = result.as_ref().map(|report| &report.settings);
        // A failure can leave some of them restored.
        let is_new = matches!(
            settings,
            Ok(RestoredSettings::Restored | RestoredSettings::Failed(_))
        );
        let mut problem = if is_new {
            self.reload_settings(ctx)
        } else {
            None
        };
        match result {
            Ok(_) if self.catalog.is_none() => {} // already shown
            Ok(report) => {
                if let RestoredSettings::Failed(details) = &report.settings {
                    // This payload is raw I/O diagnostic text, not a translated
                    // app-owned failure. Keep it in a named technical argument.
                    let args = MessageArgs::new().with(TECHNICAL_DETAILS, details.as_str());
                    problem = Some(StatusMessage::localized(
                        &self.localization,
                        MessageId::BackupSettingsRestoreFailed,
                        &args,
                        true,
                    ));
                }
                let damaged = report
                    .damaged
                    .as_ref()
                    .map(|path| path.display().to_string())
                    .unwrap_or_default();
                let damaged_kind = if report.damaged.is_some() {
                    "nonzero"
                } else {
                    "zero"
                };
                let settings_kind = if report.settings == RestoredSettings::Missing {
                    "missing"
                } else {
                    "other"
                };
                let added = report.add_ons.added;
                let added_kind = if added == 0 { "zero" } else { "nonzero" };
                // All optional sections and both plurals belong to this one
                // complete catalog message. No translated fragment is joined
                // or cached in Rust; `added` remains only an aggregate count.
                let args = MessageArgs::new()
                    .with("count", report.image_count)
                    .with("damaged-kind", damaged_kind)
                    .with("damaged", damaged.as_str())
                    .with("settings-kind", settings_kind)
                    .with("added-kind", added_kind)
                    .with("added", added);
                let status = StatusMessage::localized_with_problem(
                    &self.localization,
                    MessageId::BackupRestoreSummary,
                    &args,
                    problem,
                    false,
                );
                self.show_status_message(status);
                let add_ons = report.add_ons;
                let is_complete = add_ons.failed.is_empty()
                    && add_ons.other_versions.is_empty()
                    && add_ons.missing.is_empty();
                self.backup_window.add_ons = (!is_complete).then_some(add_ons);
            }
            Err(e) => {
                let info = BackupErrorInfo::from_task(BackupOperation::Restore, e.as_ref());
                self.show_backup_error(info, e.as_ref());
            }
        }
    }

    /// Render the window if it is open, or the question before the app closes.
    pub(crate) fn ui_backups(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        if self.backup_window.is_restoring {
            ui_progress(ctx, &localization.text(MessageId::BackupRestoringProgress));
            return;
        }
        if self.ui_updating(ctx) || self.ui_closing(ctx) {
            return;
        }
        if self.ui_recovery(ctx) {
            return;
        }
        if let Some(add_ons) = &self.backup_window.add_ons {
            if ui_add_on_report(ctx, add_ons, &localization) {
                self.backup_window.add_ons = None;
            }
            return;
        }
        if let Some(question) = &mut self.backup_window.question {
            // The question keeps raw identity data, so its title can be
            // rendered again after a language change without resetting it.
            let title = question_title(&localization, &question.name);
            let text = localization.text(MessageId::BackupRestoreQuestionText);
            let accept = localization.text(MessageId::BackupRestoreAccept);
            let answer =
                ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
                    ui.add_space(4.0);
                    ui.toggle(
                        &mut question.with_settings,
                        localization.text(MessageId::BackupRestoreWithSettings),
                    )
                    .on_hover_text(localization.text(MessageId::BackupRestoreWithSettingsHint));
                    ui.weak(localization.text(MessageId::BackupRestoreMissingAddOns));
                });
            if let Some(answer) = answer {
                let question = self.backup_window.question.take();
                if let Some(question) = question.filter(|_| answer) {
                    self.restore(ctx, question);
                }
            }
            return;
        }
        if !self.backup_window.is_open {
            return;
        }
        if self.backup_window.files.is_none() {
            // Shown as an empty list until it is read.
            self.backup_window.files = Some(Vec::new());
            let backups = self.backups();
            self.tasks
                .run(ctx, move || backups.list(), TaskResult::BackupList);
        }

        let folder = self.backups().folder().to_path_buf();
        let can_restore = self.can_replace_catalog();
        let mut is_open = true;
        let mut action = None;
        let mut shows_recovery = false;
        let window = egui::Window::new(localization.text(MessageId::BackupWindowTitle))
            // The title is translated, but the permanent legacy English ID
            // preserves the window's identity and open state.
            .id(egui::Id::unique("Catalog backups"))
            .open(&mut is_open)
            .collapsible(false)
            .default_width(460.0);
        centered(window, ctx).show(ctx, |ui| {
            let window = &self.backup_window;
            if let Some(problem) = &window.problem {
                let color = ui.visuals().error_fg_color;
                ui.colored_label(color, problem.text(&localization));
                ui.label(localization.text(MessageId::BackupCatalogRestoreHint));
                if window.recovery.is_damaged() {
                    let repair = localization.text(MessageId::RecoveryRepair);
                    shows_recovery = ui.button(repair).clicked();
                }
                ui.separator();
            }
            let can_back_up = self.catalog.is_some() && !window.is_backing_up;
            action = ui_settings(
                ui,
                &mut self.settings.backup,
                &folder,
                can_back_up,
                &localization,
            );
            ui.separator();
            let files = window.files.as_deref().unwrap_or_default();
            ui.add_enabled_ui(can_restore, |ui| {
                action = ui_files(ui, files, &localization).or(action.take());
            });
        });
        self.backup_window.is_open = is_open;
        if shows_recovery {
            self.backup_window.recovery.show();
        }
        if let Some(action) = action {
            self.run_backup_action(ctx, action);
        }
    }

    /// Render the page of the settings.
    pub(crate) fn ui_backup_page(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let folder = self.backups().folder().to_path_buf();
        let can_back_up = self.catalog.is_some() && !self.backup_window.is_backing_up;
        let action = ui_settings(
            ui,
            &mut self.settings.backup,
            &folder,
            can_back_up,
            &localization,
        );
        ui.add_space(4.0);
        if ui
            .button(localization.text(MessageId::BackupRestorePageButton))
            .clicked()
        {
            self.open_backups();
        }
        if let Some(action) = action {
            self.run_backup_action(ui.ctx(), action);
        }
    }

    fn run_backup_action(&mut self, ctx: &egui::Context, action: Action) {
        match action {
            Action::BackUp => {
                self.backup_window.is_backing_up = true;
                self.show_message(MessageId::BackupProgress, &MessageArgs::new());
                self.save_settings();
                let backups = self.backups();
                let work = move || backups.create(BackupKind::Manual);
                self.tasks.run(ctx, work, TaskResult::BackedUp);
            }
            Action::Refresh => self.backup_window.files = None,
            Action::ChooseFolder => {
                if let Some(folder) = rfd::FileDialog::new().pick_folder() {
                    self.settings.backup.folder = Some(folder);
                    self.backup_window.files = None;
                }
            }
            Action::ChooseFile => {
                let filter = self.localization.text(MessageId::BackupFileFilterCatalogs);
                let dialog = rfd::FileDialog::new().add_filter(filter, &["lumcat", "apcat"]);
                if let Some(path) = dialog.pick_file() {
                    let name = path.file_name().unwrap_or_default();
                    let name = name.to_string_lossy().into_owned();
                    self.backup_window.question = Some(Question {
                        path,
                        name: QuestionName::File(name),
                        with_settings: true,
                    });
                }
            }
            Action::Ask(question) => self.backup_window.question = Some(question),
        }
    }
}

/// Show that the user has to wait.
fn ui_progress(ctx: &egui::Context, text: &str) {
    egui::Modal::new(egui::Id::unique("progress")).show(ctx, |ui| {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(text);
        });
    });
}

fn interval_label(localization: &Localizer, interval: BackupInterval) -> String {
    let args = MessageArgs::new().with("interval", interval.key());
    localization.format(MessageId::BackupIntervalName, &args)
}

fn backup_kind_label(localization: &Localizer, kind: BackupKind) -> String {
    let args = MessageArgs::new().with("kind", kind.key());
    localization.format(MessageId::BackupKindName, &args)
}

fn add_on_kind_label(localization: &Localizer, kind: AddOnKind) -> String {
    let args = MessageArgs::new().with("kind", kind.key());
    localization.format(MessageId::BackupAddOnKindName, &args)
}

fn ui_interval(ui: &mut egui::Ui, interval: &mut BackupInterval, localization: &Localizer) {
    egui::ComboBox::from_id_salt("backup interval")
        .selected_text(interval_label(localization, *interval))
        .show_ui(ui, |ui| {
            for value in BackupInterval::ALL {
                ui.selectable_value(interval, value, interval_label(localization, value));
            }
        })
        .response
        .on_hover_text(localization.text(MessageId::BackupIntervalHint));
}

fn ui_settings(
    ui: &mut egui::Ui,
    settings: &mut BackupSettings,
    folder: &Path,
    can_back_up: bool,
    localization: &Localizer,
) -> Option<Action> {
    let mut action = None;
    ui.weak(localization.text(MessageId::BackupContent));
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.label(localization.text(MessageId::BackupAskWhenClosing));
        ui_interval(ui, &mut settings.interval, localization);
        ui.label(localization.text(MessageId::BackupAndKeep));
        ui.add(egui::DragValue::new(&mut settings.keep).range(BackupSettings::KEEP_RANGE))
            .on_hover_text(localization.text(MessageId::BackupKeepHint));
    });
    ui.horizontal(|ui| {
        if ui
            .button(localization.text(MessageId::BackupFolderButton))
            .on_hover_text(localization.text(MessageId::BackupFolderHint))
            .clicked()
        {
            action = Some(Action::ChooseFolder);
        }
        if settings.folder.is_some()
            && ui
                .button(localization.text(MessageId::BackupDefaultFolder))
                .clicked()
        {
            settings.folder = None;
            action = Some(Action::Refresh);
        }
        // The folder is a raw path and remains byte-identical in both places.
        let text = folder.display().to_string();
        ui.add(egui::Label::new(egui::RichText::new(&text).weak()).truncate())
            .on_hover_text(text);
    });
    ui.add_space(4.0);
    let button = egui::Button::new(localization.text(MessageId::BackupBackUpNow));
    if ui.add_enabled(can_back_up, button).clicked() {
        action = Some(Action::BackUp);
    }
    action
}

/// The list of backups, each with a button to restore it.
fn ui_files(ui: &mut egui::Ui, files: &[BackupFile], localization: &Localizer) -> Option<Action> {
    let mut action = None;
    if files.is_empty() {
        ui.weak(localization.text(MessageId::BackupNoBackups));
    }
    egui::ScrollArea::vertical()
        .max_height(260.0)
        .show(ui, |ui| {
            egui::Grid::new("backups")
                .num_columns(4)
                .striped(true)
                .spacing(egui::vec2(16.0, 6.0))
                .show(ui, |ui| {
                    for file in files {
                        // Timestamp formatting is a raw regional/technical
                        // readout, not a translated sentence.
                        let time = local_time(file.created);
                        ui.label(&time);
                        ui.label(backup_kind_label(localization, file.kind));
                        ui.weak(size_text_localized(localization, file.size));
                        if ui
                            .button(localization.text(MessageId::BackupRestoreButton))
                            .clicked()
                        {
                            action = Some(Action::Ask(Question {
                                path: file.path.clone(),
                                name: QuestionName::BackupTime(time.clone()),
                                with_settings: true,
                            }));
                        }
                        ui.end_row();
                    }
                });
        });
    ui.add_space(4.0);
    if ui
        .button(localization.text(MessageId::BackupRestoreFromFile))
        .on_hover_text(localization.text(MessageId::BackupRestoreFromFileHint))
        .clicked()
    {
        action = Some(Action::ChooseFile);
    }
    action
}

pub(crate) fn local_time(time: DateTime<Utc>) -> String {
    let time = time.with_timezone(&Local);
    time.format("%Y-%m-%d %H:%M").to_string()
}

/// Legacy raw size readout retained for out-of-scope callers.
pub(crate) fn size_text(bytes: u64) -> String {
    let kilobytes = bytes as f64 / 1000.0;
    if kilobytes < 1000.0 {
        format!("{kilobytes:.0} KB")
    } else {
        format!("{:.1} MB", kilobytes / 1000.0)
    }
}

fn size_text_localized(localization: &Localizer, bytes: u64) -> String {
    let kilobytes = bytes as f64 / 1000.0;
    if kilobytes < 1000.0 {
        let size = format!("{kilobytes:.0}");
        let args = MessageArgs::new().with("size", size.as_str());
        localization.format(MessageId::BackupSizeKilobytes, &args)
    } else {
        let size = format!("{:.1}", kilobytes / 1000.0);
        let args = MessageArgs::new().with("size", size.as_str());
        localization.format(MessageId::BackupSizeMegabytes, &args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn settings_problem(localization: &Localizer, details: &str) -> StatusMessage {
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, details);
        StatusMessage::localized(
            localization,
            MessageId::BackupSettingsRestoreFailed,
            &args,
            true,
        )
    }

    fn summary(
        localization: &Localizer,
        count: usize,
        damaged: Option<&str>,
        settings_missing: bool,
        problem: Option<StatusMessage>,
        added: usize,
    ) -> String {
        let damaged_text = damaged.unwrap_or_default().to_string();
        let args = MessageArgs::new()
            .with("count", count)
            .with(
                "damaged-kind",
                if damaged.is_some() { "nonzero" } else { "zero" },
            )
            .with("damaged", damaged_text.as_str())
            .with(
                "settings-kind",
                if settings_missing { "missing" } else { "other" },
            )
            .with("added-kind", if added == 0 { "zero" } else { "nonzero" })
            .with("added", added);
        StatusMessage::localized_with_problem(
            localization,
            MessageId::BackupRestoreSummary,
            &args,
            problem,
            false,
        )
        .text()
        .to_string()
    }

    #[test]
    fn test_size_text() {
        let localization = Localizer::bootstrap();
        assert_eq!(size_text(81_920), "82 KB");
        assert_eq!(size_text(12_345_678), "12.3 MB");
        assert_eq!(size_text_localized(&localization, 81_920), "82 KB");
        assert_eq!(size_text_localized(&localization, 12_345_678), "12.3 MB");
    }

    #[test]
    fn backup_choices_have_stable_keys_and_exact_english() {
        let localization = Localizer::bootstrap();
        for (value, key, expected) in [
            (BackupInterval::Always, "always", "Every time"),
            (BackupInterval::Daily, "daily", "Once a day"),
            (BackupInterval::Weekly, "weekly", "Once a week"),
            (BackupInterval::Never, "never", "Never"),
        ] {
            assert_eq!(value.key(), key);
            assert_eq!(value.name(), expected);
            assert_eq!(interval_label(&localization, value), expected);
        }
        for (value, key, expected) in [
            (BackupKind::OnExit, "on-exit", "When closing"),
            (BackupKind::Manual, "manual", "Manual"),
            (
                BackupKind::BeforeRestore,
                "before-restore",
                "Before restoring",
            ),
            (
                BackupKind::BeforeUpdate,
                "before-update",
                "Before an update",
            ),
        ] {
            assert_eq!(value.key(), key);
            assert_eq!(value.name(), expected);
            assert_eq!(backup_kind_label(&localization, value), expected);
        }
        for (value, key, expected) in [
            (AddOnKind::Look, "look", "Look"),
            (AddOnKind::CameraProfile, "camera-profile", "Camera profile"),
            (AddOnKind::Plugin, "plugin", "Plugin"),
        ] {
            assert_eq!(value.key(), key);
            assert_eq!(value.name(), expected);
            assert_eq!(add_on_kind_label(&localization, value), expected);
        }
    }

    #[test]
    fn restore_questions_keep_raw_names_and_exact_english() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            question_title(&localization, &QuestionName::File("client.lumcat".into())),
            "Restore client.lumcat?"
        );
        assert_eq!(
            question_title(
                &localization,
                &QuestionName::BackupTime("2026-12-29 05:44".into()),
            ),
            "Restore the backup from 2026-12-29 05:44?"
        );
    }

    #[test]
    fn restore_summary_is_complete_and_preserves_exact_english() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            summary(&localization, 1, None, false, None, 0),
            "Catalog restored, with 1 photo"
        );
        assert_eq!(
            summary(&localization, 2, Some("/tmp/damaged.lumcat"), true, None, 1,),
            "Catalog restored, with 2 photos. The damaged one is kept as /tmp/damaged.lumcat. The backup contains no settings and presets. Added 1 look, profile, or plugin"
        );
        assert_eq!(
            summary(
                &localization,
                0,
                None,
                false,
                Some(settings_problem(&localization, "disk full")),
                2,
            ),
            "Catalog restored, with 0 photos. The settings and presets were not restored: disk full. Added 2 looks, profiles, or plugins"
        );
        assert_eq!(
            summary(
                &localization,
                3,
                Some("damaged.lumcat"),
                true,
                Some(settings_problem(&localization, "ICC missing")),
                4,
            ),
            "Catalog restored, with 3 photos. The damaged one is kept as damaged.lumcat. The backup contains no settings and presets. The settings and presets were not restored: ICC missing. Added 4 looks, profiles, or plugins"
        );
    }

    #[test]
    fn backup_errors_use_structure_and_raw_technical_details() {
        let localization = Localizer::bootstrap();
        let structured = ServiceError::RestoreFromItself;
        let info = BackupErrorInfo::from_task(BackupOperation::Restore, &structured);
        assert_eq!(info.kind, "restore-from-itself");
        assert_eq!(
            info.text(&localization),
            "The catalog was not restored: This file is the catalog itself. Choose a backup"
        );

        // Even identical English text remains raw when its Rust identity is
        // an unstructured I/O error; no display-string matching is involved.
        let raw = std::io::Error::other("This file is the catalog itself. Choose a backup");
        let info = BackupErrorInfo::from_task(BackupOperation::Restore, &raw);
        assert_eq!(info.kind, "raw");
        assert_eq!(
            info.text(&localization),
            "The catalog was not restored: This file is the catalog itself. Choose a backup"
        );

        let missing = ServiceError::BackupMissing(PathBuf::from("/tmp/missing.lumcat"));
        let info = BackupErrorInfo::from_task(BackupOperation::List, &missing);
        assert_eq!(info.kind, "backup-missing");
        assert_eq!(
            info.text(&localization),
            "Failed to read the backup folder: The backup disappeared: /tmp/missing.lumcat"
        );

        let unsupported = CatalogError::UnsupportedVersion {
            found: 99,
            supported: 7,
        };
        let info = BackupErrorInfo::from_catalog(BackupOperation::CatalogOpenProblem, &unsupported);
        assert_eq!(info.kind, "catalog-unsupported-version");
        assert_eq!(
            info.text(&localization),
            "The catalog cannot be opened: Catalog schema version 99 is newer than supported version 7"
        );

        let damaged = ServiceError::Catalog(CatalogError::Damaged("bad bytes".into()));
        let info = BackupErrorInfo::from_task(BackupOperation::Update, &damaged);
        assert_eq!(info.kind, "catalog-damaged");
        assert_eq!(
            info.text(&localization),
            "The catalog is damaged: bad bytes"
        );
    }

    #[test]
    fn add_on_failure_lists_use_stable_identities_and_exact_english() {
        let localization = Localizer::bootstrap();
        let failures = vec![
            AddOnFailure::Raw("Swapped".into()),
            AddOnFailure::LookList,
            AddOnFailure::PluginDisabledList,
            AddOnFailure::Raw("lens-profiles".into()),
        ];
        assert_eq!(
            add_on_failure_list(&localization, &failures),
            "Swapped, the list of looks, the list of plugins that are switched off, lens-profiles"
        );
        let names = vec!["a".to_string(), "b".to_string()];
        assert_eq!(add_on_list(&localization, &names), "a, b");
        let empty: Vec<String> = Vec::new();
        assert_eq!(add_on_list(&localization, &empty), "");
    }
}
