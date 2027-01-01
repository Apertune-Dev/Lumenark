//! Importing photos. Settings, progress, and the result are here.
//!
//! In [`view`], the user chooses the photos, and in [`presets`] their first edits. [`duplicates`] and
//! [`group_review`] replace its grid to compare photos, and [`large_view`] to look at one. [`stacks`] shows similar ones as one in it. [`history`] lists earlier imports, and [`watch`]
//! imports from a folder while the user takes photos.

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui;
use lumenark_catalog::Catalog;
use lumenark_core::ImageRef;
use lumenark_core::ImportJobId;
use lumenark_core::{DevelopImportSummary, DevelopIssueKind};
use lumenark_services::{
    AddedByImport, FailedFile, ImportJobState, ImportProgress, ImportReport, ImportScan,
    ProjectPlace, StoredImportJob,
};
use serde::{Deserialize, Serialize};

use crate::app::{LumenarkApp, task_error_message};
use crate::import::history::ImportHistory;
use crate::import::view::ImportView;
use crate::labeled_progress::labeled_progress;
use crate::library::sidebar::ui_choose;
use crate::localization::{
    Localizer, MessageArgs, MessageId, OwnedMessageArgs, StatusMessage, TECHNICAL_DETAILS,
};
use crate::tasks::{TaskError, TaskResult};

pub mod duplicates;
pub mod file_drop;
pub mod group_review;
pub mod history;
pub mod large_view;
pub mod presets;
pub mod project_files;
pub mod similar;
pub mod stacks;
pub mod view;
pub mod watch;

/// Seconds between updates of the grid while photos are imported.
const REFRESH_SECONDS: f64 = 3.0;

/// Choices that are suggested for the next import.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ImportSettings {
    pub include_subfolders: bool,
    /// Copy files to `destination` instead of leaving them where they are.
    pub copies_files: bool,
    pub destination: String,
    pub by_date: bool,
    pub removes_source: bool,
    /// Eject memory cards after importing from them.
    pub ejects_card: bool,
    /// Hide photos that the library has already.
    pub only_new: bool,
    /// Make JPEG files a part of the RAW photo with the same name.
    pub combines_pairs: bool,
    /// Offer videos as well.
    pub includes_videos: bool,
    /// Compare how photos look with each other, and with those of the library. This was off at first under
    /// its own name, so most settings have a `false` that nobody chose.
    #[serde(rename = "groups_similar")]
    pub finds_similar: bool,
    /// Show new photos that look similar as one stack.
    pub stacks_similar: bool,
    /// Compare the faces of similar photos, also of those in the Library.
    pub finds_faces: bool,
}

impl ImportSettings {
    /// The same choices, but copying to the folder of a project. The sources stay.
    pub(crate) fn for_project(&self, project: &ProjectPlace) -> Self {
        Self {
            copies_files: true,
            destination: project.originals().display().to_string(),
            removes_source: false,
            ..self.clone()
        }
    }
}

impl Default for ImportSettings {
    fn default() -> Self {
        Self {
            include_subfolders: true,
            copies_files: false,
            destination: String::new(),
            by_date: false,
            removes_source: false,
            ejects_card: false,
            only_new: false,
            combines_pairs: true,
            includes_videos: true,
            finds_similar: true,
            stacks_similar: true,
            finds_faces: true,
        }
    }
}

/// State of importing photos.
#[derive(Default)]
pub(crate) struct Import {
    /// Open while the user chooses photos.
    pub view: Option<ImportView>,
    running: Option<Running>,
    /// Result of an import with its summary descriptor, if the user should know it.
    report: Option<(StatusMessage, ImportReport)>,
    pub history: ImportHistory,
}

struct Running {
    progress: Arc<ImportProgress>,
    /// Whether the user is asked about stopping it. It goes on until then.
    asks_to_stop: bool,
    /// When the grid was updated, and how many files were done.
    last_refresh: (f64, usize),
}

impl Import {
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// Whether the user chooses photos for an import.
    pub fn is_choosing(&self) -> bool {
        self.view.is_some()
    }

    pub fn show_report(&mut self, summary: StatusMessage, report: ImportReport) {
        self.report = Some((summary, report));
    }

    /// Re-render localized reports and history problems after the catalog changes.
    pub fn reload_report(&mut self, localization: &Localizer) {
        if let Some((summary, _)) = &mut self.report {
            summary.reload(localization);
        }
        self.history.reload_localization(localization);
    }

    /// Prepare for the end of the app. Imported photos stay, and the rest can be imported later.
    pub fn interrupt(&mut self) {
        if let Some(view) = self.view.take() {
            view.close();
        }
        if let Some(running) = &self.running {
            running.progress.interrupt();
        }
    }
}

impl LumenarkApp {
    /// Show the progress of an import that starts now.
    fn begin_import(&mut self, ctx: &egui::Context, id: ImportJobId) -> Arc<ImportProgress> {
        let progress = Arc::new(ImportProgress::default());
        self.import.running = Some(Running {
            progress: Arc::clone(&progress),
            asks_to_stop: false,
            last_refresh: (ctx.input(|i| i.time), 0),
        });
        self.import.history.start(id);
        self.show_message(MessageId::StatusImportingPhotos, &MessageArgs::new());
        progress
    }

    /// Continue an import that is recorded.
    pub(crate) fn continue_import(&mut self, ctx: &egui::Context, id: ImportJobId) {
        if !self.import.is_running() {
            self.run_import_job(ctx, id, None);
        }
    }

    /// Run an import that is recorded on another thread, once the source is not in use any more.
    pub(crate) fn run_import_job(
        &mut self,
        ctx: &egui::Context,
        id: ImportJobId,
        scan: Option<ImportScan>,
    ) {
        let (Some(catalog), Some(store)) = (&self.catalog, self.import_jobs()) else {
            return;
        };
        let catalog = catalog.path().to_path_buf();
        let progress = self.begin_import(ctx, id);
        let work = move || {
            if let Some(scan) = scan {
                scan.stop();
            }
            let run = store.start(&Catalog::open(&catalog)?, id)?;
            run.run_undoable(&progress).map(Box::new)
        };
        self.tasks.run(ctx, work, TaskResult::ImportStopped);
    }

    /// Render the progress in the status bar.
    pub(crate) fn ui_import_progress(&mut self, ui: &mut egui::Ui) {
        let localization = &self.localization;
        let Some(running) = &mut self.import.running else {
            return;
        };
        let (done, total) = running.progress.files();
        if running.progress.is_cancelled() {
            ui.label(localization.text(MessageId::StatusImportStopping));
        } else if ui
            .small_button(localization.text(MessageId::ImportActionStop))
            .clicked()
        {
            running.asks_to_stop = true;
        }
        if running.asks_to_stop
            && let Some(stops) = ui_ask_to_stop(ui.ctx(), localization, done, total)
        {
            running.asks_to_stop = false;
            if stops {
                running.progress.cancel();
            }
        }
        let args = MessageArgs::new().with("done", done).with("total", total);
        let text = localization.format(MessageId::ImportProgress, &args);
        labeled_progress(ui, done as f32 / total.max(1) as f32, 160.0, text);

        let now = ui.input(|i| i.time);
        let (last_time, last_done) = running.last_refresh;
        if done != last_done && now - last_time > REFRESH_SECONDS {
            running.last_refresh = (now, done);
            self.read_library(ui.ctx());
        }
        ui.ctx()
            .request_repaint_after(std::time::Duration::from_millis(200));
    }

    pub(crate) fn finish_import_job(
        &mut self,
        ctx: &egui::Context,
        result: Result<Box<(StoredImportJob, AddedByImport)>, TaskError>,
    ) {
        self.show_imported(ctx);
        match result {
            Ok(result) => {
                let (job, added) = *result;
                if let Some(catalog) = &self.catalog {
                    self.library.library.record_import(catalog, added);
                }
                let summary = job_summary(&job);
                self.show_import_result(summary, job.report());
                if let Some(problem) = &job.problem {
                    let args = MessageArgs::new()
                        .with("state", state_key(job.state))
                        .with(TECHNICAL_DETAILS, problem.as_str());
                    self.show_message_error_with_args(
                        MessageId::ImportJobProblem,
                        &args,
                        &std::io::Error::other(problem.clone()),
                    );
                }
            }
            Err(e) => {
                let (id, args) = task_error_message(MessageId::ErrorImportNotFinished, e.as_ref());
                self.show_message_error_with_args(id, &args.as_args(), e.as_ref());
                self.show_import_problem(e.as_ref());
            }
        }
    }

    /// Show the photos that an import has added.
    fn show_imported(&mut self, ctx: &egui::Context) {
        self.import.running = None;
        self.import.history.finish();
        self.reopen_replaced(ctx);
        self.refresh_catalog_info();
        self.library.thumbnails.invalidate_all();
        self.missing_files.check();
    }

    fn show_import_result(&mut self, summary: OwnedMessageArgs, report: ImportReport) {
        let is_complete = report.failed.is_empty()
            && report.not_removed.is_empty()
            && report.not_ejected.is_empty()
            && report.failed_sidecars.is_empty()
            && report.comment_issues.is_empty()
            && report.foreign_edits.is_empty()
            && report.develop.iter().all(|result| result.issues.is_empty());
        let status = summary_status(&self.localization, &summary, &report);
        self.import.report = (!is_complete).then(|| (status.clone(), report));
        self.show_status_message(status);
    }

    /// Open the photo again if it was open before its file was replaced.
    fn reopen_replaced(&mut self, ctx: &egui::Context) {
        let (Some(session), Some(catalog)) = (&self.session, &self.catalog) else {
            return;
        };
        let open = session.image_ref();
        let (id, path) = (open.id, open.path.clone());
        let is_replaced = |(image, _): &(ImageRef, _)| image.path != path;
        if catalog.get_image(id).is_ok_and(|image| is_replaced(&image)) {
            self.reopen_found(ctx, &[id]);
        }
    }

    /// List the files that had problems.
    pub(crate) fn ui_import_report(&mut self, ctx: &egui::Context) {
        let localization = &self.localization;
        let Some((summary, report)) = &self.import.report else {
            return;
        };
        let mut is_open = true;
        egui::Window::new(localization.text(MessageId::ImportReportTitle))
            .id(egui::Id::unique("Import report"))
            .open(&mut is_open)
            .collapsible(false)
            .default_width(480.0)
            .show(ctx, |ui| {
                ui.label(summary.text());
                egui::ScrollArea::vertical()
                    .max_height(320.0)
                    .show(ui, |ui| {
                        let title = localization.text(MessageId::ImportReportNotImported);
                        ui_files(ui, &title, &report.failed, localization);
                        let title = localization.text(MessageId::ImportReportNotRemoved);
                        ui_files(ui, &title, &report.not_removed, localization);
                        let title = localization.text(MessageId::ImportReportNotEjected);
                        ui_files(ui, &title, &report.not_ejected, localization);
                        let title = localization.text(MessageId::ImportReportFailedSidecars);
                        ui_files(ui, &title, &report.failed_sidecars, localization);
                        let title = localization.text(MessageId::ImportReportCommentIssues);
                        ui_files(ui, &title, &report.comment_issues, localization);
                        ui_foreign_edits(ui, localization, &report.foreign_edits);
                        ui_develop_reports(ui, localization, &report.develop);
                    });
            });
        if !is_open {
            self.import.report = None;
        }
    }
}

/// Ask before an import stops, which could be a mistake that costs much time.
fn ui_ask_to_stop(
    ctx: &egui::Context,
    localization: &Localizer,
    done: usize,
    total: usize,
) -> Option<bool> {
    let title = localization.text(MessageId::ImportStopQuestion);
    let args = MessageArgs::new().with("done", done).with("total", total);
    let text = localization.format(MessageId::ImportStopText, &args);
    let stop = localization.text(MessageId::ImportActionStop);
    let go_on = localization.text(MessageId::ImportStopDecline);
    ui_choose(ctx, &title, &text, &stop, &go_on)
}

pub(crate) fn ui_files(
    ui: &mut egui::Ui,
    title: &str,
    files: &[FailedFile],
    localization: &Localizer,
) {
    if files.is_empty() {
        return;
    }
    ui.add_space(6.0);
    ui.strong(title);
    for file in files {
        ui.label(file.path.display().to_string());
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, file.reason.as_str());
        ui.weak(localization.format(MessageId::TechnicalDetails, &args));
    }
}

fn ui_foreign_edits(ui: &mut egui::Ui, localization: &Localizer, edits: &BTreeMap<String, usize>) {
    if edits.is_empty() {
        return;
    }
    ui.add_space(6.0);
    ui.strong(localization.text(MessageId::ImportReportForeignEditsTitle));
    ui.weak(localization.text(MessageId::ImportReportForeignEditsDescription));
    for (name, count) in edits {
        let args = MessageArgs::new()
            .with("name", name.as_str())
            .with("count", *count);
        ui.label(localization.format(MessageId::ImportReportForeignEditCount, &args));
    }
}

fn ui_develop_reports(
    ui: &mut egui::Ui,
    localization: &Localizer,
    reports: &[DevelopImportSummary],
) {
    if reports.is_empty() {
        return;
    }
    ui.add_space(6.0);
    ui.strong(localization.text(MessageId::ImportReportDevelopTitle));
    for result in reports {
        let provenance = &result.provenance;
        let (process_kind, process) = match provenance.process_version.as_deref() {
            Some(version) => ("version", version),
            None if provenance.assumed_process_2012 => ("assumed-2012", ""),
            None => ("unknown", ""),
        };
        let image = result.image_id.to_string();
        let args = MessageArgs::new()
            .with("image", image.as_str())
            .with("source", provenance.source.name())
            .with("mapping-version", u64::from(provenance.mapping_version))
            .with("process-kind", process_kind)
            .with("process", process);
        ui.label(localization.format(MessageId::ImportReportDevelopSummary, &args));
        let applied = if result.applied {
            "applied"
        } else {
            "not-applied"
        };
        let args = MessageArgs::new()
            .with("mapped", result.mapped)
            .with("changed", result.changed)
            .with("applied", applied);
        ui.weak(localization.format(MessageId::ImportReportDevelopCounts, &args));
        for issue in &result.issues {
            let value = issue.value.as_deref().unwrap_or_default();
            let value_kind = if value.is_empty() { "zero" } else { "nonzero" };
            let args = MessageArgs::new()
                .with("property", issue.property.as_str())
                .with("kind", develop_issue_key(issue.kind))
                .with("value", value)
                .with("value-kind", value_kind);
            ui.label(localization.format(MessageId::DevelopFieldIssue, &args));
        }
    }
}

/// Stable select key for a foreign develop issue, independent of its English label.
fn develop_issue_key(kind: DevelopIssueKind) -> &'static str {
    match kind {
        DevelopIssueKind::UnsupportedField => "unsupported-field",
        DevelopIssueKind::InvalidValue => "invalid-value",
        DevelopIssueKind::OutOfRange => "out-of-range",
        DevelopIssueKind::DuplicateProperty => "duplicate-property",
        DevelopIssueKind::UnsupportedProcessVersion => "unsupported-process-version",
        DevelopIssueKind::MissingProcessVersion => "missing-process-version",
        DevelopIssueKind::ConflictingSettings => "conflicting-settings",
        DevelopIssueKind::NativeGraphPresent => "native-graph-present",
        DevelopIssueKind::CatalogConflict => "catalog-conflict",
    }
}

/// Stable select key for a recorded import state.
fn state_key(state: ImportJobState) -> &'static str {
    match state {
        ImportJobState::Pending => "pending",
        ImportJobState::Running => "running",
        ImportJobState::Interrupted => "interrupted",
        ImportJobState::Completed => "completed",
        ImportJobState::Failed => "failed",
        ImportJobState::Cancelled => "cancelled",
    }
}

/// Select key for an optional section of the complete import summary.
fn presence(count: usize) -> &'static str {
    if count == 0 { "zero" } else { "nonzero" }
}

/// Presentation-neutral arguments for what a recorded import did.
fn summary_args(
    state: ImportJobState,
    done: usize,
    total: usize,
    report: &ImportReport,
) -> MessageArgs<'static> {
    let developed = report
        .develop
        .iter()
        .filter(|result| result.applied)
        .count();
    let failed = report.failed.len();
    let not_removed = report.not_removed.len();
    let left = total.saturating_sub(done);
    MessageArgs::new()
        .with("state", state_key(state))
        .with("added", report.added)
        .with("combined", report.combined)
        .with("combined-kind", presence(report.combined))
        .with("duplicates", report.duplicates)
        .with("duplicates-kind", presence(report.duplicates))
        .with("found-again", report.found_again)
        .with("found-again-kind", presence(report.found_again))
        .with("replaced", report.replaced)
        .with("replaced-kind", presence(report.replaced))
        .with("with-sidecar", report.with_sidecar)
        .with("with-sidecar-kind", presence(report.with_sidecar))
        .with("unsupported", report.unsupported)
        .with("unsupported-kind", presence(report.unsupported))
        .with("failed", failed)
        .with("failed-kind", presence(failed))
        .with("not-removed", not_removed)
        .with("not-removed-kind", presence(not_removed))
        .with("developed", developed)
        .with("developed-kind", presence(developed))
        .with("left", left)
        .with("left-kind", presence(left))
}

/// The summary of an import, and whether the user can take out the memory card.
pub(crate) fn summary_status(
    localization: &Localizer,
    summary: &OwnedMessageArgs,
    report: &ImportReport,
) -> StatusMessage {
    let id = MessageId::ImportSummary;
    let status = StatusMessage::localized(localization, id, &summary.as_args(), false);
    let card = match (report.ejected.is_empty(), report.not_ejected.is_empty()) {
        (_, false) => "not-ejected",
        (false, true) => "ejected",
        (true, true) => return status,
    };
    let args = MessageArgs::new().with("card", card);
    let id = MessageId::ImportSummaryWithCard;
    StatusMessage::localized_with_problem(localization, id, &args, Some(status), false)
}

/// What a recorded import did, in all attempts together, retained for re-rendering.
pub(crate) fn job_summary(job: &StoredImportJob) -> OwnedMessageArgs {
    let (done, total) = job.progress();
    summary_args(job.state, done, total, &job.report()).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::{
        CatalogEntry, CatalogMetadata, CatalogRegistry, Direction, Origin, Review, Technical,
        app_message_registry,
    };
    use lumenark_core::{DevelopImportProvenance, DevelopSource, ImageId};

    fn render(state: ImportJobState, done: usize, total: usize, report: &ImportReport) -> String {
        let localization = Localizer::bootstrap();
        let args = summary_args(state, done, total, report);
        localization.format(MessageId::ImportSummary, &args)
    }

    #[test]
    fn test_summary() {
        let mut report = ImportReport {
            added: 3,
            ..Default::default()
        };
        assert_eq!(
            render(ImportJobState::Completed, 3, 3, &report),
            "Import finished: 3 added"
        );
        report.duplicates = 2;
        assert_eq!(
            render(ImportJobState::Cancelled, 3, 3, &report),
            "Import stopped: 3 added, 2 already in the library"
        );
        assert_eq!(
            render(ImportJobState::Running, 2, 5, &report),
            "Import running: 3 added, 2 already in the library, 3 left"
        );
    }

    #[test]
    fn summary_and_job_problem_cover_every_state() {
        let localization = Localizer::bootstrap();
        let states = [
            (ImportJobState::Pending, "Import not started"),
            (ImportJobState::Running, "Import running"),
            (ImportJobState::Interrupted, "Import interrupted"),
            (ImportJobState::Completed, "Import finished"),
            (ImportJobState::Failed, "Import failed"),
            (ImportJobState::Cancelled, "Import stopped"),
        ];
        for (state, label) in states {
            assert_eq!(
                render(state, 0, 0, &ImportReport::default()),
                format!("{label}: 0 added")
            );
            let args = MessageArgs::new()
                .with("state", state_key(state))
                .with(TECHNICAL_DETAILS, "raw problem");
            assert_eq!(
                localization.format(MessageId::ImportJobProblem, &args),
                format!("{label}: raw problem")
            );
        }
    }

    #[test]
    fn summary_covers_every_optional_section_in_order() {
        let failure = || FailedFile {
            path: "photo.jpg".into(),
            reason: "raw reason".to_string(),
        };
        let develop = DevelopImportSummary {
            image_id: ImageId::new(),
            provenance: DevelopImportProvenance {
                source: DevelopSource::LightroomCameraRaw,
                mapping_version: 1,
                process_version: None,
                application_version: None,
                assumed_process_2012: false,
            },
            mapped: 0,
            changed: 0,
            applied: true,
            issues: Vec::new(),
        };
        let report = ImportReport {
            added: 1,
            combined: 2,
            duplicates: 3,
            found_again: 4,
            replaced: 5,
            with_sidecar: 6,
            unsupported: 7,
            failed: vec![failure()],
            not_removed: vec![failure()],
            develop: vec![develop],
            ..Default::default()
        };
        assert_eq!(
            render(ImportJobState::Completed, 3, 5, &report),
            "Import finished: 1 added, 2 JPEG combined with RAW, 3 already in the library, 4 found again, 5 replaced, 6 with an XMP sidecar, 7 in other formats skipped, 1 failed, 1 not removed from the source, 1 with foreign develop mappings, 2 left"
        );
    }

    #[test]
    fn summary_says_whether_the_card_can_be_taken_out() {
        let localization = Localizer::bootstrap();
        let text = |report: &ImportReport| {
            let summary = summary_args(ImportJobState::Completed, 3, 3, report).to_owned();
            let status = summary_status(&localization, &summary, report);
            // It is replaced when the next card is chosen.
            let has_card = !report.ejected.is_empty() || !report.not_ejected.is_empty();
            assert_eq!(status.shows(MessageId::ImportSummaryWithCard), has_card);
            status.text().to_string()
        };
        let mut report = ImportReport {
            added: 3,
            ..Default::default()
        };
        assert_eq!(text(&report), "Import finished: 3 added");
        report.ejected.push("/media/a".into());
        assert_eq!(
            text(&report),
            "Import finished: 3 added. You can remove the memory card now"
        );
        report.not_ejected.push(FailedFile {
            path: "/media/b".into(),
            reason: "busy".into(),
        });
        assert_eq!(
            text(&report),
            "Import finished: 3 added. The memory card was not ejected"
        );
    }

    fn catalog(
        tag: &'static str,
        autonym: &'static str,
        origin: Origin,
        source: &'static str,
    ) -> CatalogEntry {
        let review = match origin {
            Origin::EnglishSource => Review::Reviewed,
            _ => Review::Unreviewed,
        };
        CatalogEntry {
            metadata: CatalogMetadata {
                tag: tag.to_string(),
                autonym: autonym.to_string(),
                script: "Latn".to_string(),
                variant: None,
                direction: Direction::Ltr,
                origin,
                review,
                technical: Technical::Validated,
            },
            aliases: &[],
            source: source.as_bytes().into(),
        }
    }

    #[test]
    fn report_translation_reorders_arguments_and_rerenders_owned_status() {
        const GERMAN: &str = r#"# lumenark: tag = de
# lumenark: autonym = Deutsch
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

import-report-develop-summary = { $source }: { $image }; Mapping { $mapping-version }; Prozess { $process-kind ->
    [version] { $process }
    [assumed-2012] angenommener Process 2012
   *[unknown] unbekannt
}
"#;
        let registry = CatalogRegistry::new(vec![
            catalog(
                "en",
                "English",
                Origin::EnglishSource,
                include_str!("locales/en.ftl"),
            ),
            catalog("de", "Deutsch", Origin::AiAssisted, GERMAN),
        ])
        .unwrap();
        let english = Localizer::load(&registry, app_message_registry(), &["en"]);
        let german = Localizer::load(&registry, app_message_registry(), &["de"]);
        let args = MessageArgs::new()
            .with("image", "image-1")
            .with("source", "Lightroom or Camera Raw")
            .with("mapping-version", 7_u64)
            .with("process-kind", "version")
            .with("process", "13");
        let mut status = StatusMessage::localized(
            &english,
            MessageId::ImportReportDevelopSummary,
            &args,
            false,
        );
        assert_eq!(
            status.text(),
            "image-1 — Lightroom or Camera Raw (mapping v7, process 13)"
        );

        status.reload(&german);
        assert_eq!(
            status.text(),
            "Lightroom or Camera Raw: image-1; Mapping 7; Prozess 13"
        );
    }
}
