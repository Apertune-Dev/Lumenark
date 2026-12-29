//! Imports of the last time: offers to continue those that were interrupted, and lists the others.

use eframe::egui;
use lumenark_core::ImportJobId;
use lumenark_services::{
    FailedFile, ImportJobState, ImportJobStore, LoadedImportJobs, ServiceError, StoredImportJob,
};

use crate::app::{LumenarkApp, service_error_message, task_error_message};
use crate::backup_window::local_time;
use crate::import::{job_summary, ui_files};
use crate::localization::{
    Localizer, MessageArgs, MessageId, OwnedMessageArgs, StatusMessage, TECHNICAL_DETAILS,
};
use crate::settings::window::centered;
use crate::tasks::{TaskError, TaskResult};

/// How many finished imports are kept.
const KEPT: usize = 20;

/// The imports that are recorded on this computer.
#[derive(Default)]
pub(crate) struct ImportHistory {
    /// `None` until they are read, and after they changed.
    entries: Option<Vec<Entry>>,
    unreadable: Vec<FailedFile>,
    is_loading: bool,
    /// The import that this window runs now. Its entry is from before.
    running: Option<ImportJobId>,
    is_open: bool,
    /// The user saw that an import was interrupted.
    is_seen: bool,
    /// Why the last action did not work, retained for re-rendering.
    problem: Option<StatusMessage>,
}

/// An import, with texts that would take too long to create for every frame.
struct Entry {
    job: StoredImportJob,
    source: String,
    summary: OwnedMessageArgs,
    rendered_summary: String,
    summary_language: String,
    has_failed_files: bool,
}

impl Entry {
    fn new(job: StoredImportJob) -> Self {
        Self {
            source: job.options.source.to_string(),
            summary: job_summary(&job),
            rendered_summary: String::new(),
            summary_language: String::new(),
            has_failed_files: job.has_failed_files(),
            job,
        }
    }

    /// Render the owned summary again only when the active language changes.
    fn summary(&mut self, localization: &Localizer) -> &str {
        if self.summary_language != localization.active_tag() {
            self.rendered_summary =
                localization.format(MessageId::ImportSummary, &self.summary.as_args());
            self.summary_language = localization.active_tag().to_string();
        }
        &self.rendered_summary
    }

    /// Whether the user probably wants to continue it.
    fn is_left_over(&self) -> bool {
        matches!(
            self.job.state,
            ImportJobState::Interrupted | ImportJobState::Pending
        )
    }

    /// Whether there are files that the import did not handle yet.
    fn can_continue(&self) -> bool {
        !matches!(
            self.job.state,
            ImportJobState::Running | ImportJobState::Completed
        )
    }
}

/// What the user wants to do with an import.
enum Action {
    Continue(ImportJobId),
    /// Import the failed files again, and the rest if there is one.
    Retry(ImportJobId),
    ShowReport(ImportJobId),
    Remove(ImportJobId),
}

impl ImportHistory {
    /// Read the imports again before they are shown.
    pub fn reload(&mut self) {
        self.entries = None;
    }

    /// Re-render a visible action problem after the active catalog changes.
    pub(super) fn reload_localization(&mut self, localization: &Localizer) {
        if let Some(problem) = &mut self.problem {
            problem.reload(localization);
        }
    }

    pub fn open(&mut self) {
        self.is_open = true;
        self.is_seen = true;
        self.reload();
    }

    /// Another import starts.
    pub fn start(&mut self, id: ImportJobId) {
        self.running = Some(id);
        self.problem = None;
    }

    /// The import has ended.
    pub fn finish(&mut self) {
        self.running = None;
        self.reload();
    }

    /// The imports that the user did not finish and did not see yet, starting with the latest one.
    fn left_over(&self) -> impl Iterator<Item = &Entry> {
        let entries = self.entries.iter().flatten();
        entries.filter(|entry| !self.is_seen && entry.is_left_over())
    }

    fn show(&mut self, loaded: LoadedImportJobs) {
        self.entries = Some(loaded.jobs.into_iter().map(Entry::new).collect());
        self.unreadable = loaded.unreadable;
    }
}

/// Read the imports, and forget old ones.
fn load(store: &ImportJobStore) -> Result<LoadedImportJobs, ServiceError> {
    store.remove_old(KEPT)?;
    store.load()
}

impl LumenarkApp {
    pub(crate) fn import_jobs(&self) -> Option<ImportJobStore> {
        let catalog = self.catalog.as_ref()?;
        Some(ImportJobStore::next_to(catalog.path()))
    }

    /// Read the imports if they changed.
    pub(crate) fn update_import_history(&mut self, ctx: &egui::Context) {
        let history = &self.import.history;
        // A running import changes them again when it ends.
        if history.entries.is_some() || history.is_loading {
            return;
        }
        if let Some(store) = self.import_jobs() {
            self.import.history.is_loading = true;
            let work = move || load(&store);
            self.tasks.run(ctx, work, TaskResult::ImportJobs);
        }
    }

    pub(crate) fn show_import_jobs(&mut self, result: Result<LoadedImportJobs, TaskError>) {
        self.import.history.is_loading = false;
        let loaded = result.unwrap_or_else(|e| {
            let (id, args) = task_error_message(MessageId::ErrorImportHistoryRead, e.as_ref());
            self.show_message_error_with_args(id, &args.as_args(), e.as_ref());
            LoadedImportJobs::default()
        });
        self.import.history.show(loaded);
    }

    /// Offer to continue an import that was interrupted. From right to left, like the status bar.
    pub(crate) fn ui_interrupted_import(&mut self, ui: &mut egui::Ui) {
        if self.import.is_running() || self.import.is_choosing() {
            return;
        }
        let localization = &self.localization;
        let mut entries = self.import.history.left_over();
        let Some(entry) = entries.next() else {
            return;
        };
        let (id, others) = (entry.job.id, entries.count());
        let text = match entry.job.progress() {
            (_, 0) => localization.text(MessageId::ImportInterrupted),
            (done, total) => {
                let args = MessageArgs::new().with("count", total - done);
                localization.format(MessageId::ImportLeftToImport, &args)
            }
        };
        let source = entry.source.clone();
        let shows = ui
            .small_button(localization.text(MessageId::ImportActionShow))
            .clicked();
        let continues = others == 0
            && ui
                .small_button(localization.text(MessageId::ImportActionContinueImport))
                .on_hover_text(localization.text(MessageId::ImportContinueHint))
                .clicked();
        if others == 0 {
            ui.label(text).on_hover_text(source);
        } else {
            let args = MessageArgs::new().with("count", others + 1);
            ui.label(localization.format(MessageId::ImportInterruptedCount, &args));
        }
        if shows {
            self.import.history.open();
        } else if continues {
            self.continue_import(ui.ctx(), id);
        }
    }

    /// Render the window with the imports if it is open.
    pub(crate) fn ui_import_history(&mut self, ctx: &egui::Context) {
        if !self.import.history.is_open {
            return;
        }
        let is_running = self.import.is_running();
        let can_start = !is_running && !self.import.is_choosing() && self.catalog.is_some();
        let localization = &self.localization;
        let history = &mut self.import.history;
        let (mut is_open, mut action) = (true, None);
        let window = egui::Window::new(localization.text(MessageId::ImportHistoryTitle))
            .id(egui::Id::unique("Import history"))
            .open(&mut is_open)
            .collapsible(false)
            .default_width(520.0);
        centered(window, ctx).show(ctx, |ui| {
            ui.weak(localization.text(MessageId::ImportHistoryPreserved));
            if let Some(problem) = &history.problem {
                ui.add_space(4.0);
                ui.colored_label(ui.visuals().error_fg_color, problem.text());
            }
            ui.separator();
            let Some(entries) = &mut history.entries else {
                ui.spinner();
                return;
            };
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if entries.is_empty() && history.unreadable.is_empty() {
                        ui.label(localization.text(MessageId::ImportHistoryEmpty));
                    }
                    for entry in entries.iter_mut() {
                        if history.running == Some(entry.job.id) {
                            ui_title(ui, entry);
                            ui.label(localization.text(MessageId::ImportHistoryRunning));
                            ui.separator();
                            continue;
                        }
                        ui.push_id(entry.job.id, |ui| {
                            action = ui_entry(ui, entry, can_start, localization).or(action.take());
                        });
                        ui.separator();
                    }
                    let title = localization.text(MessageId::ImportHistoryUnreadable);
                    ui_files(ui, &title, &history.unreadable, localization);
                });
        });
        self.import.history.is_open = is_open;
        if let Some(action) = action {
            self.run_history_action(ctx, action);
        }
    }

    fn run_history_action(&mut self, ctx: &egui::Context, action: Action) {
        self.import.history.problem = None;
        let Some(store) = self.import_jobs() else {
            return;
        };
        let result = match action {
            Action::Continue(id) => {
                self.continue_import(ctx, id);
                Ok(())
            }
            Action::Retry(id) => {
                let result = store.retry_failed(id);
                if result.is_ok() {
                    self.continue_import(ctx, id);
                }
                result.map(|_| ())
            }
            Action::ShowReport(id) => {
                let entries = self.import.history.entries.iter().flatten();
                let entry = entries.into_iter().find(|entry| entry.job.id == id);
                let report = entry.map(|entry| (entry.summary.clone(), entry.job.report()));
                if let Some((summary, report)) = report {
                    let summary = StatusMessage::localized(
                        &self.localization,
                        MessageId::ImportSummary,
                        &summary.as_args(),
                        false,
                    );
                    self.import.show_report(summary, report);
                }
                Ok(())
            }
            Action::Remove(id) => {
                self.import.history.reload();
                store.remove(id)
            }
        };
        self.import.history.problem = result.err().map(|e| {
            let (id, args) = service_error_message(MessageId::ErrorImportHistory, &e);
            StatusMessage::localized(&self.localization, id, &args.as_args(), true)
        });
    }

    /// Tell the user in the window as well, because the status bar is easy to miss.
    pub(crate) fn show_import_problem(
        &mut self,
        error: &(dyn std::error::Error + Send + Sync + 'static),
    ) {
        let (id, args) = task_error_message(MessageId::ErrorImportNotFinished, error);
        self.import.history.problem = Some(StatusMessage::localized(
            &self.localization,
            id,
            &args.as_args(),
            true,
        ));
    }
}

fn ui_title(ui: &mut egui::Ui, entry: &Entry) {
    let job = &entry.job;
    ui.horizontal(|ui| {
        ui.strong(local_time(job.started_at.unwrap_or(job.created_at)));
        ui.add(egui::Label::new(&entry.source).truncate())
            .on_hover_text(&entry.source);
    });
}

fn ui_entry(
    ui: &mut egui::Ui,
    entry: &mut Entry,
    can_start: bool,
    localization: &Localizer,
) -> Option<Action> {
    let mut action = None;
    let summary = entry.summary(localization).to_string();
    ui_title(ui, entry);
    ui.label(summary);
    let job = &entry.job;
    if let Some(problem) = &job.problem {
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, problem.as_str());
        ui.weak(localization.format(MessageId::TechnicalDetails, &args));
    }
    let continue_text = localization.text(MessageId::ImportActionContinue);
    let continue_hint = localization.text(MessageId::ImportContinueHint);
    let retry_text = localization.text(MessageId::ImportActionRetryFailed);
    let retry_hint = localization.text(MessageId::ImportRetryHint);
    let report_text = localization.text(MessageId::ImportActionShowReport);
    let report_hint = localization.text(MessageId::ImportReportHint);
    let remove_text = localization.text(MessageId::ImportActionRemove);
    let remove_hint = localization.text(MessageId::ImportRemoveHint);
    let wait = localization.text(MessageId::ImportWaitFinished);
    ui.horizontal(|ui| {
        let mut button = |text: &str, hint: &str, is_enabled: bool| {
            let button = ui.add_enabled(is_enabled, egui::Button::new(text).small());
            button
                .on_hover_text(hint)
                .on_disabled_hover_text(wait.as_str())
                .clicked()
        };
        if entry.can_continue() && button(&continue_text, &continue_hint, can_start) {
            action = Some(Action::Continue(job.id));
        }
        if entry.has_failed_files
            && job.state != ImportJobState::Running
            && button(&retry_text, &retry_hint, can_start)
        {
            action = Some(Action::Retry(job.id));
        }
        if job.progress().0 > 0 && button(&report_text, &report_hint, true) {
            action = Some(Action::ShowReport(job.id));
        }
        if job.state != ImportJobState::Running && button(&remove_text, &remove_hint, true) {
            action = Some(Action::Remove(job.id));
        }
    });
    action
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use lumenark_catalog::Catalog;
    use lumenark_services::{ImportOptions, ImportProgress, ImportSource};

    use super::*;
    use crate::localization::{
        CatalogEntry, CatalogMetadata, CatalogRegistry, Direction, Origin, Review, Technical,
        app_message_registry,
    };

    fn options(source: &Path) -> ImportOptions {
        ImportOptions {
            source: ImportSource::Folder(source.to_path_buf()),
            include_subfolders: true,
            selection: None,
            destination: None,
            folder: None,
            new_folder: None,
            recreate_folders: false,
            custom_template: None,
            template: Default::default(),
            combines_pairs: true,
            adjustments: None,
            keywords: Vec::new(),
            duplicates: Default::default(),
            comparison: Default::default(),
        }
    }

    #[test]
    fn test_only_interrupted_imports_are_offered() {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
        let store = ImportJobStore::next_to(catalog.path());
        let source = dir.path().join("photos");
        std::fs::create_dir(&source).unwrap();
        std::fs::write(source.join("damaged.png"), "").unwrap();
        let run = |stop: fn(&ImportProgress)| {
            let id = store.create(&options(&source)).unwrap().id;
            let progress = ImportProgress::default();
            stop(&progress);
            let run = store.start(&catalog, id).unwrap();
            run.run(&progress).unwrap().id
        };
        let interrupted = run(ImportProgress::interrupt);
        let cancelled = run(ImportProgress::cancel);
        let completed = run(|_| {});

        let mut history = ImportHistory::default();
        assert_eq!(history.left_over().count(), 0);
        history.show(load(&store).unwrap());
        let left: Vec<_> = history.left_over().map(|entry| entry.job.id).collect();
        assert_eq!(left, [interrupted]);
        let entries = history.entries.as_mut().unwrap();
        let states: Vec<_> = entries
            .iter()
            .map(|entry| (entry.job.id, entry.can_continue(), entry.has_failed_files))
            .collect();
        let expected = [
            (completed, false, true),
            (cancelled, true, false),
            (interrupted, true, false),
        ];
        assert_eq!(states, expected);
        let localization = Localizer::bootstrap();
        assert_eq!(
            entries[0].summary(&localization),
            "Import finished: 0 added, 1 failed"
        );
        assert_eq!(entries[0].summary_language, "en");
        assert_eq!(entries[1].summary(&localization), "Import stopped: 0 added");

        let german_source = r#"# lumenark: tag = de
# lumenark: autonym = Deutsch
# lumenark: script = Latn
# lumenark: direction = ltr
# lumenark: origin = ai-assisted
# lumenark: review = unreviewed
# lumenark: technical = validated

import-summary = { $failed-kind ->
    [zero] { "" }
   *[nonzero] { $failed } fehlgeschlagen{ "; " }
}{ $state ->
    [pending] Import nicht gestartet
    [running] Import läuft
    [interrupted] Import unterbrochen
    [failed] Import fehlgeschlagen
    [cancelled] Import angehalten
   *[completed] Import abgeschlossen
}: { $added } hinzugefügt{ $combined-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $combined } JPEG mit RAW kombiniert
}{ $duplicates-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $duplicates } bereits in der Bibliothek
}{ $found-again-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $found-again } wiedergefunden
}{ $replaced-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $replaced } ersetzt
}{ $with-sidecar-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $with-sidecar } mit XMP-Sidecar
}{ $unsupported-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $unsupported } in anderen Formaten übersprungen
}{ $not-removed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $not-removed } nicht von der Quelle entfernt
}{ $developed-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $developed } mit fremden Develop-Zuordnungen
}{ $left-kind ->
    [zero] { "" }
   *[nonzero] { ", " }{ $left } übrig
}
"#;
        let catalog =
            |tag: &'static str, autonym: &'static str, origin: Origin, source: &'static str| {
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
            };
        let registry = CatalogRegistry::new(vec![
            catalog(
                "en",
                "English",
                Origin::EnglishSource,
                include_str!("../locales/en.ftl"),
            ),
            catalog("de", "Deutsch", Origin::AiAssisted, german_source),
        ])
        .unwrap();
        let german = Localizer::load(&registry, app_message_registry(), &["de"]);
        assert_eq!(
            entries[0].summary(&german),
            "1 fehlgeschlagen; Import abgeschlossen: 0 hinzugefügt"
        );
        assert_eq!(entries[0].summary_language, "de");

        // Once the user saw it, the status bar is free for other things.
        history.open();
        history.show(load(&store).unwrap());
        assert_eq!(history.left_over().count(), 0);
    }
}
