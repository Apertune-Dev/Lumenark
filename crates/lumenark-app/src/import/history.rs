//! Imports of the last time: offers to continue those that were interrupted, and lists the others.

use eframe::egui;
use lumenark_core::ImportJobId;
use lumenark_services::{
    FailedFile, ImportJobState, ImportJobStore, LoadedImportJobs, ServiceError, StoredImportJob,
};

use crate::app::LumenarkApp;
use crate::backup_window::local_time;
use crate::import::{job_summary, ui_files};
use crate::library::view::photo_count;
use crate::localization::StatusMessage;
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
    /// Why the last action did not work.
    problem: Option<String>,
}

/// An import, with texts that would take too long to create for every frame.
struct Entry {
    job: StoredImportJob,
    source: String,
    summary: String,
    has_failed_files: bool,
}

impl Entry {
    fn new(job: StoredImportJob) -> Self {
        Self {
            source: job.options.source.to_string(),
            summary: job_summary(&job),
            has_failed_files: job.has_failed_files(),
            job,
        }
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
            self.show_error("Failed to read the last imports", e.as_ref());
            LoadedImportJobs::default()
        });
        self.import.history.show(loaded);
    }

    /// Offer to continue an import that was interrupted. From right to left, like the status bar.
    pub(crate) fn ui_interrupted_import(&mut self, ui: &mut egui::Ui) {
        if self.import.is_running() || self.import.is_choosing() {
            return;
        }
        let mut entries = self.import.history.left_over();
        let Some(entry) = entries.next() else {
            return;
        };
        let (id, others) = (entry.job.id, entries.count());
        let text = match entry.job.progress() {
            (_, 0) => "An import was interrupted".to_string(),
            (done, total) => format!("{} left to import", photo_count(total - done)),
        };
        let source = entry.source.clone();
        let shows = ui.small_button("Show").clicked();
        let continues = others == 0
            && ui
                .small_button("Continue import")
                .on_hover_text("Import the rest with the same choices")
                .clicked();
        if others == 0 {
            ui.label(text).on_hover_text(source);
        } else {
            ui.label(format!("{} imports were interrupted", others + 1));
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
        let history = &self.import.history;
        let (mut is_open, mut action) = (true, None);
        let window = egui::Window::new("Import history")
            .open(&mut is_open)
            .collapsible(false)
            .default_width(520.0);
        centered(window, ctx).show(ctx, |ui| {
            ui.weak("Photos stay in the library if you remove an import from this list.");
            if let Some(problem) = &history.problem {
                ui.add_space(4.0);
                ui.colored_label(ui.visuals().error_fg_color, problem);
            }
            ui.separator();
            let Some(entries) = &history.entries else {
                ui.spinner();
                return;
            };
            egui::ScrollArea::vertical()
                .max_height(420.0)
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    if entries.is_empty() && history.unreadable.is_empty() {
                        ui.label("No imports yet");
                    }
                    for entry in entries {
                        if history.running == Some(entry.job.id) {
                            ui_title(ui, entry);
                            ui.label("Importing now. The status bar shows the progress");
                            ui.separator();
                            continue;
                        }
                        ui.push_id(entry.job.id, |ui| {
                            action = ui_entry(ui, entry, can_start).or(action.take());
                        });
                        ui.separator();
                    }
                    ui_files(ui, "These cannot be read", &history.unreadable);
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
                    // Import-job summaries remain legacy until that area is migrated.
                    let summary = StatusMessage::legacy(&self.localization, summary, false);
                    self.import.show_report(summary, report);
                }
                Ok(())
            }
            Action::Remove(id) => {
                self.import.history.reload();
                store.remove(id)
            }
        };
        self.import.history.problem = result.err().map(|e| e.to_string());
    }

    /// Tell the user in the window as well, because the status bar is easy to miss.
    pub(crate) fn show_import_problem(&mut self, problem: String) {
        self.import.history.problem = Some(problem);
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

fn ui_entry(ui: &mut egui::Ui, entry: &Entry, can_start: bool) -> Option<Action> {
    let job = &entry.job;
    let mut action = None;
    ui_title(ui, entry);
    ui.label(&entry.summary);
    if let Some(problem) = &job.problem {
        ui.weak(problem);
    }
    ui.horizontal(|ui| {
        let mut button = |text: &str, hint: &str, is_enabled: bool| {
            let button = ui.add_enabled(is_enabled, egui::Button::new(text).small());
            button
                .on_hover_text(hint)
                .on_disabled_hover_text("Wait until the current import is finished")
                .clicked()
        };
        if entry.can_continue()
            && button(
                "Continue",
                "Import the rest with the same choices",
                can_start,
            )
        {
            action = Some(Action::Continue(job.id));
        }
        let hint = "Import the failed files again, for example after you made space on the disk";
        if entry.has_failed_files
            && job.state != ImportJobState::Running
            && button("Try failed files again", hint, can_start)
        {
            action = Some(Action::Retry(job.id));
        }
        if job.progress().0 > 0 && button("Show report", "List the files with problems", true) {
            action = Some(Action::ShowReport(job.id));
        }
        if job.state != ImportJobState::Running
            && button(
                "Remove",
                "Forget this import. Photos stay in the library",
                true,
            )
        {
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
        let entries = history.entries.as_ref().unwrap();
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
        assert_eq!(entries[0].summary, "Import finished: 0 added, 1 failed");
        assert_eq!(entries[1].summary, "Import stopped: 0 added");

        // Once the user saw it, the status bar is free for other things.
        history.open();
        history.show(load(&store).unwrap());
        assert_eq!(history.left_over().count(), 0);
    }
}
