//! What the user can do about a damaged catalog: try to repair it, restore the latest good backup,
//! or start with an empty library. The damaged file is always kept.

use std::path::PathBuf;

use eframe::egui;
use lumenark_catalog::RepairReport;
use lumenark_services::{RepairOutcome, UsableBackup};

use super::{BackupErrorInfo, Question, QuestionName, Updating, local_time, ui_progress};
use crate::app::LumenarkApp;
use crate::library::sidebar::ui_confirm_localized;
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};

/// How many files of lost photos to show. All of them can be copied.
const SHOWN_FILES: usize = 100;

#[derive(Default)]
pub(super) struct Recovery {
    step: Step,
    /// What is wrong with the catalog.
    damage: Option<String>,
    /// Number of the latest check. The result of an older one is about another catalog.
    check: u64,
}

#[derive(Default)]
enum Step {
    #[default]
    No,
    /// The catalog cannot be used, but not everything that causes this is damage. If it was found
    /// before an update, it failed for this reason.
    Checking {
        failed_backup: Option<BackupErrorInfo>,
    },
    /// Ask whether to repair it.
    Damaged,
    Repairing,
    /// The user decides whether that is enough.
    Incomplete {
        report: RepairReport,
        backup: Option<UsableBackup>,
    },
    Failed {
        reason: String,
        backup: Option<UsableBackup>,
        /// Whether to ask before the library is empty.
        asks: bool,
    },
    /// The repaired or empty catalog is put in place.
    Replacing,
}

impl Recovery {
    pub fn is_active(&self) -> bool {
        !matches!(self.step, Step::No)
    }

    pub fn is_damaged(&self) -> bool {
        self.damage.is_some()
    }

    /// Ask again what to do.
    pub fn show(&mut self) {
        self.step = Step::Damaged;
    }
}

/// What the user chose.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Repair,
    UseRepaired,
    RestoreLatest,
    ShowBackups,
    AskToStartEmpty,
    StartEmpty,
    Back,
    NotNow,
    Close,
}

impl LumenarkApp {
    /// Read the whole catalog in the background, because opening it only finds some damage.
    pub(super) fn check_catalog(&mut self, ctx: &egui::Context) {
        let recovery = &mut self.backup_window.recovery;
        recovery.step = Step::No;
        recovery.damage = None;
        self.start_check(ctx);
    }

    /// Find out whether the catalog cannot be opened because it is damaged.
    pub(super) fn check_unusable_catalog(&mut self, ctx: &egui::Context) {
        let step = Step::Checking {
            failed_backup: None,
        };
        self.backup_window.recovery.step = step;
        self.start_check(ctx);
    }

    /// Find out whether the backup before an update failed because the catalog is damaged.
    pub(super) fn check_after_failed_backup(
        &mut self,
        ctx: &egui::Context,
        reason: BackupErrorInfo,
    ) {
        self.backup_window.updating = Updating::No;
        let failed_backup = Some(reason);
        self.backup_window.recovery.step = Step::Checking { failed_backup };
        self.start_check(ctx);
    }

    fn start_check(&mut self, ctx: &egui::Context) {
        let recovery = &mut self.backup_window.recovery;
        recovery.check += 1;
        let number = recovery.check;
        let backups = self.backups();
        let to_result = move |result| TaskResult::CatalogChecked { number, result };
        self.tasks.run(ctx, move || backups.damage(), to_result);
    }

    pub(crate) fn finish_catalog_check(
        &mut self,
        number: u64,
        result: Result<Option<String>, TaskError>,
    ) {
        let window = &mut self.backup_window;
        if number != window.recovery.check {
            return;
        }
        let damage = result.unwrap_or_else(|e| {
            tracing::warn!(error = %e, "Failed to check the catalog");
            None
        });
        let step = std::mem::take(&mut window.recovery.step);
        if let Some(damage) = damage {
            tracing::error!(%damage, "The catalog is damaged");
            window.recovery.damage = Some(damage);
            window.recovery.step = Step::Damaged;
        } else if let Step::Checking { failed_backup } = step {
            match failed_backup {
                Some(reason) => window.updating = Updating::Failed(reason),
                // The window shows why it cannot be opened.
                None => window.is_open = true,
            }
        }
    }

    pub(crate) fn finish_repair(
        &mut self,
        ctx: &egui::Context,
        result: Result<RepairOutcome, TaskError>,
    ) {
        let step = match result {
            Ok(RepairOutcome::Repaired { report, damaged }) => {
                self.open_replaced_catalog(ctx);
                if self.catalog.is_some() {
                    let damaged = path_text(damaged);
                    let args = MessageArgs::new()
                        .with("count", report.photos)
                        .with("path", damaged.as_str());
                    self.show_message(MessageId::RecoveryStatusRepaired, &args);
                }
                return;
            }
            Ok(RepairOutcome::Incomplete { report, backup }) => Step::Incomplete { report, backup },
            Ok(RepairOutcome::Failed { reason, backup }) => failed(reason, backup),
            Err(e) => failed(e.to_string(), None),
        };
        self.backup_window.recovery.step = step;
    }

    pub(crate) fn finish_replacing(
        &mut self,
        ctx: &egui::Context,
        result: Result<Option<PathBuf>, TaskError>,
    ) {
        match result {
            Ok(damaged) => {
                self.open_replaced_catalog(ctx);
                self.pause_restored_galleries();
                if self.catalog.is_some() {
                    let damaged = path_text(damaged);
                    let args = MessageArgs::new().with("path", damaged.as_str());
                    self.show_message(MessageId::RecoveryStatusReplaced, &args);
                }
            }
            Err(e) => self.backup_window.recovery.step = failed(e.to_string(), None),
        }
    }

    /// Render the question about a damaged catalog. Returns whether it is shown.
    pub(super) fn ui_recovery(&mut self, ctx: &egui::Context) -> bool {
        let localization = &self.localization;
        let is_open = self.catalog.is_some();
        let choice = match &self.backup_window.recovery.step {
            Step::No => return false,
            Step::Checking { .. } => {
                ui_progress(ctx, &localization.text(MessageId::RecoveryChecking));
                return true;
            }
            Step::Repairing => {
                ui_progress(ctx, &localization.text(MessageId::RecoveryRepairing));
                return true;
            }
            Step::Replacing => {
                ui_progress(ctx, &localization.text(MessageId::RecoveryReplacing));
                return true;
            }
            Step::Damaged => {
                let damage = self.backup_window.recovery.damage.as_deref();
                let can_repair = self.can_replace_catalog();
                ui_damaged(ctx, localization, damage, can_repair, is_open)
            }
            Step::Incomplete { report, backup } => {
                ui_incomplete(ctx, localization, report, backup.as_ref())
            }
            Step::Failed { asks: true, .. } => ui_confirm_localized(
                ctx,
                localization,
                &localization.text(MessageId::RecoveryEmptyTitle),
                &localization.text(MessageId::RecoveryEmptyText),
                &localization.text(MessageId::RecoveryEmptyAccept),
            )
            .map(|answer| {
                if answer {
                    Choice::StartEmpty
                } else {
                    Choice::Back
                }
            }),
            Step::Failed { reason, backup, .. } => {
                ui_failed(ctx, localization, reason, backup.as_ref())
            }
        };
        if let Some(choice) = choice {
            self.choose_recovery(ctx, choice);
        }
        true
    }

    fn choose_recovery(&mut self, ctx: &egui::Context, choice: Choice) {
        match choice {
            Choice::Repair => {
                if !self.may_close_session() {
                    return;
                }
                self.close_catalog();
                self.backup_window.recovery.step = Step::Repairing;
                let backups = self.backups();
                let work = move || Ok(backups.repair());
                self.tasks.run(ctx, work, TaskResult::CatalogRepaired);
            }
            Choice::UseRepaired => {
                let step =
                    std::mem::replace(&mut self.backup_window.recovery.step, Step::Replacing);
                let Step::Incomplete { report, .. } = step else {
                    return;
                };
                let backups = self.backups();
                let work = move || backups.use_repaired(&report);
                self.tasks.run(ctx, work, TaskResult::DamagedReplaced);
            }
            Choice::StartEmpty => {
                self.backup_window.recovery.step = Step::Replacing;
                let backups = self.backups();
                let work = move || backups.start_empty();
                self.tasks.run(ctx, work, TaskResult::DamagedReplaced);
            }
            Choice::RestoreLatest => {
                let step = std::mem::take(&mut self.backup_window.recovery.step);
                let (Step::Incomplete { backup, .. } | Step::Failed { backup, .. }) = step else {
                    return;
                };
                if let Some(backup) = backup {
                    let question = Question {
                        name: QuestionName::BackupTime(local_time(backup.file.created)),
                        path: backup.file.path,
                        // They are not in the damaged file.
                        with_settings: false,
                    };
                    self.restore(ctx, question);
                }
            }
            Choice::ShowBackups => {
                let window = &mut self.backup_window;
                window.recovery.step = Step::No;
                window.problem = window
                    .recovery
                    .damage
                    .clone()
                    .map(BackupErrorInfo::from_check);
                self.open_backups();
            }
            Choice::AskToStartEmpty | Choice::Back => {
                if let Step::Failed { asks, .. } = &mut self.backup_window.recovery.step {
                    *asks = choice == Choice::AskToStartEmpty;
                }
            }
            Choice::NotNow => self.backup_window.recovery.step = Step::No,
            Choice::Close => {
                self.backups().discard_repaired();
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
        }
    }
}

fn failed(reason: String, backup: Option<UsableBackup>) -> Step {
    Step::Failed {
        reason,
        backup,
        asks: false,
    }
}

fn path_text(path: Option<PathBuf>) -> String {
    path.map_or_else(|| "–".into(), |path| path.display().to_string())
}

/// Render a question with buttons below it.
fn ui_question(
    ctx: &egui::Context,
    localization: &Localizer,
    title: MessageId,
    choices: &[(MessageId, Choice, bool)],
    ui_text: impl FnOnce(&mut egui::Ui),
) -> Option<Choice> {
    let mut chosen = None;
    egui::Modal::new(egui::Id::unique("recovery")).show(ctx, |ui| {
        ui.set_width(460.0);
        ui.heading(localization.text(title));
        ui.add_space(4.0);
        ui_text(ui);
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for (text, choice, is_enabled) in choices {
                let button = egui::Button::new(localization.text(*text));
                if ui.add_enabled(*is_enabled, button).clicked() {
                    chosen = Some(*choice);
                }
            }
        });
    });
    chosen
}

fn ui_reason(ui: &mut egui::Ui, localization: &Localizer, reason: &str) {
    let args = MessageArgs::new().with(TECHNICAL_DETAILS, reason);
    ui.weak(localization.format(MessageId::RecoveryReason, &args));
}

fn ui_damaged(
    ctx: &egui::Context,
    localization: &Localizer,
    damage: Option<&str>,
    can_repair: bool,
    is_open: bool,
) -> Option<Choice> {
    let last = if is_open {
        (MessageId::RecoveryNotNow, Choice::NotNow, true)
    } else {
        (MessageId::RecoveryClose, Choice::Close, true)
    };
    let choices = [
        (MessageId::RecoveryRepair, Choice::Repair, can_repair),
        (MessageId::RecoveryShowBackups, Choice::ShowBackups, true),
        last,
    ];
    let title = MessageId::RecoveryDamagedTitle;
    ui_question(ctx, localization, title, &choices, |ui| {
        ui.label(localization.text(MessageId::RecoveryDamagedText));
        if is_open {
            ui.label(localization.text(MessageId::RecoveryDamagedOpen));
        }
        if !can_repair {
            let color = ui.visuals().warn_fg_color;
            ui.colored_label(color, localization.text(MessageId::RecoveryWait));
        }
        ui_reason(ui, localization, damage.unwrap_or_default());
    })
}

/// Say which backup could be restored.
fn ui_backup(ui: &mut egui::Ui, localization: &Localizer, backup: Option<&UsableBackup>) {
    let text = match backup {
        Some(backup) => {
            let time = local_time(backup.file.created);
            let args = MessageArgs::new()
                .with("time", time.as_str())
                .with("count", backup.image_count);
            localization.format(MessageId::RecoveryBackup, &args)
        }
        None => localization.text(MessageId::RecoveryNoBackup),
    };
    ui.label(text);
}

fn ui_incomplete(
    ctx: &egui::Context,
    localization: &Localizer,
    report: &RepairReport,
    backup: Option<&UsableBackup>,
) -> Option<Choice> {
    let mut choices = vec![(MessageId::RecoveryUseRepaired, Choice::UseRepaired, true)];
    if backup.is_some() {
        choices.push((MessageId::RecoveryRestore, Choice::RestoreLatest, true));
    }
    choices.push((MessageId::RecoveryShowBackups, Choice::ShowBackups, true));
    choices.push((MessageId::RecoveryClose, Choice::Close, true));
    let title = MessageId::RecoveryIncompleteTitle;
    ui_question(ctx, localization, title, &choices, |ui| {
        let ui_count = |ui: &mut egui::Ui, id, count: usize| {
            ui.label(localization.format(id, &MessageArgs::new().with("count", count)));
        };
        ui_count(ui, MessageId::RecoverySavedPhotos, report.photos);
        for (id, count) in [
            (MessageId::RecoveryLostPhotos, report.lost_photos),
            (MessageId::RecoveryLostEdits, report.lost_edits),
            (MessageId::RecoveryLostOthers, report.lost_others),
        ] {
            if count > 0 {
                ui_count(ui, id, count);
            }
        }
        if report.has_left_projects {
            ui.label(localization.text(MessageId::RecoveryLeftProjects));
        }
        if !report.lost_files.is_empty() {
            ui_lost_files(ui, localization, &report.lost_files);
        }
        ui.add_space(4.0);
        ui_backup(ui, localization, backup);
        ui.label(localization.text(MessageId::RecoveryKept));
    })
}

fn ui_lost_files(ui: &mut egui::Ui, localization: &Localizer, files: &[PathBuf]) {
    let title = localization.text(MessageId::RecoveryLostFiles);
    ui.collapsing(title, |ui| {
        if ui
            .button(localization.text(MessageId::RecoveryCopyFiles))
            .clicked()
        {
            let paths: Vec<_> = files
                .iter()
                .map(|file| file.display().to_string())
                .collect();
            ui.ctx().copy_text(paths.join("\n"));
        }
        let area = egui::ScrollArea::vertical().max_height(140.0);
        area.show(ui, |ui| {
            for file in files.iter().take(SHOWN_FILES) {
                ui.weak(file.display().to_string());
            }
            if files.len() > SHOWN_FILES {
                ui.weak("…");
            }
        });
    });
}

fn ui_failed(
    ctx: &egui::Context,
    localization: &Localizer,
    reason: &str,
    backup: Option<&UsableBackup>,
) -> Option<Choice> {
    // An empty library is only for those without a backup.
    let first = if backup.is_some() {
        (MessageId::RecoveryRestore, Choice::RestoreLatest, true)
    } else {
        (MessageId::RecoveryEmpty, Choice::AskToStartEmpty, true)
    };
    let choices = [
        first,
        (MessageId::RecoveryShowBackups, Choice::ShowBackups, true),
        (MessageId::RecoveryTryAgain, Choice::Repair, true),
        (MessageId::RecoveryClose, Choice::Close, true),
    ];
    let title = MessageId::RecoveryFailedTitle;
    ui_question(ctx, localization, title, &choices, |ui| {
        ui_backup(ui, localization, backup);
        ui.label(localization.text(MessageId::RecoveryKept));
        ui_reason(ui, localization, reason);
    })
}
