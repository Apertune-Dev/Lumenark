//! Running the export of the queued photos, and showing its progress and problems.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, Color32};
use lumenark_catalog::Catalog;
use lumenark_core::{ImageId, ImageRef};
use lumenark_services::{
    BatchExportReport, ExportBatch, ExportItem, ExportProgress, ExportRun, PhotoExport,
    export_names,
};

use crate::app::LumenarkApp;
use crate::export_presets::PresetDialog;
use crate::library_view::{REJECT_COLOR, photo_count};
use crate::tasks::{TaskError, TaskResult};

/// A photo in the export queue.
pub(crate) struct QueuedPhoto {
    pub id: ImageId,
    filename: String,
    /// What the user sees.
    pub label: String,
    /// Name of the exported file without extension, once the export was started.
    name: Option<String>,
    /// `None` before the first export.
    pub state: Option<PhotoExport>,
}

impl QueuedPhoto {
    pub fn new(image: &ImageRef) -> Self {
        // Virtual copies have the same file name.
        let label = match image.variant {
            0 => image.filename.clone(),
            number => format!("{}, copy {number}", image.filename),
        };
        Self {
            id: image.id,
            filename: image.filename.clone(),
            label,
            name: None,
            state: None,
        }
    }

    /// A photo that is not in the catalog. Its export fails and tells why.
    pub fn unknown(id: ImageId) -> Self {
        Self {
            id,
            filename: id.to_string(),
            label: id.to_string(),
            name: None,
            state: None,
        }
    }

    /// Whether an export was started, but has no file for this photo.
    fn needs_retry(&self) -> bool {
        matches!(
            self.state,
            Some(PhotoExport::Waiting | PhotoExport::Failed(_))
        )
    }
}

/// State of the Export module: what is queued and where it goes.
#[derive(Default)]
pub(crate) struct ExportState {
    /// Photos to export, with file names resolved at handoff.
    pub queue: Vec<QueuedPhoto>,
    /// Name of the last applied preset. The settings may have changed since.
    pub preset: Option<String>,
    pub preset_dialog: Option<PresetDialog>,
    running: Option<Arc<ExportProgress>>,
}

impl ExportState {
    /// Forget photos that are not in the library any more.
    pub fn remove(&mut self, ids: &[ImageId]) {
        self.queue.retain(|photo| !ids.contains(&photo.id));
    }

    pub fn clear(&mut self) {
        self.queue.clear();
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// The photos for the next export. With `is_retry` only those that have no file yet, which
    /// keep the names of the first export.
    fn start(&mut self, is_retry: bool) -> Vec<ExportItem> {
        if !is_retry {
            let names = export_names(self.queue.iter().map(|photo| photo.filename.as_str()));
            for (photo, name) in self.queue.iter_mut().zip(names) {
                photo.name = Some(name);
            }
        }
        let mut items = Vec::new();
        for photo in &mut self.queue {
            if let Some(name) = &photo.name
                && (!is_retry || photo.needs_retry())
            {
                photo.state = Some(PhotoExport::Waiting);
                items.push(ExportItem {
                    id: photo.id,
                    filename: photo.filename.clone(),
                    name: name.clone(),
                });
            }
        }
        items
    }

    fn read_changes(&mut self) {
        let changes = self.running.as_ref().map(|running| running.take_changes());
        for (id, state) in changes.unwrap_or_default() {
            if let Some(photo) = self.queue.iter_mut().find(|photo| photo.id == id) {
                photo.state = Some(state);
            }
        }
    }

    /// `error` is why the export ended early, if it did.
    fn finish(&mut self, error: Option<&str>) {
        self.read_changes();
        self.running = None;
        for photo in &mut self.queue {
            if photo.state == Some(PhotoExport::Running) {
                let reason = error.unwrap_or("The export was interrupted");
                photo.state = Some(PhotoExport::Failed(reason.to_string()));
            }
        }
    }
}

/// Text, color, and details for the state of a photo.
pub(crate) fn describe(
    state: &PhotoExport,
    is_running: bool,
) -> (&'static str, Color32, Option<String>) {
    let weak = Color32::from_gray(180);
    match state {
        PhotoExport::Waiting if is_running => ("Waiting", weak, None),
        PhotoExport::Waiting => ("Not exported", weak, Some("The export was stopped".into())),
        PhotoExport::Running => ("Exporting…", Color32::from_rgb(255, 170, 70), None),
        PhotoExport::Written(path) => {
            let green = Color32::from_rgb(120, 210, 120);
            ("Exported", green, Some(path.display().to_string()))
        }
        PhotoExport::Skipped(path) => {
            let details = format!("The file exists: {}", path.display());
            ("Skipped", Color32::WHITE, Some(details))
        }
        PhotoExport::Failed(reason) => ("Failed", REJECT_COLOR, Some(reason.clone())),
    }
}

fn summary(report: &BatchExportReport) -> String {
    match (&report.written[..], &report.skipped[..], &report.failed[..]) {
        ([path], [], []) if report.remaining == 0 => {
            return format!("Exported: {}", path.display());
        }
        ([], [path], []) if report.remaining == 0 => {
            return format!("Not exported, file exists: {}", path.display());
        }
        _ => {}
    }
    let mut parts = vec![format!("{} exported", report.written.len())];
    for (count, text) in [
        (report.skipped.len(), "skipped"),
        (report.failed.len(), "failed"),
        (report.remaining, "not exported"),
    ] {
        if count > 0 {
            parts.push(format!("{count} {text}"));
        }
    }
    let start = if report.remaining > 0 {
        "Export stopped"
    } else {
        "Export finished"
    };
    format!("{start}: {}", parts.join(", "))
}

fn progress_bar(progress: &ExportProgress) -> egui::ProgressBar {
    let (done, total) = progress.photos();
    egui::ProgressBar::new(done as f32 / total.max(1) as f32).text(format!("{done} of {total}"))
}

impl LumenarkApp {
    /// Export the queued photos on another thread. With `is_retry` only those that failed or
    /// were not started.
    pub(crate) fn run_export(&mut self, ctx: &egui::Context, is_retry: bool) {
        let Some(folder) = self.settings.export_folder.clone() else {
            return;
        };
        if self.export_state.is_running() {
            return;
        }
        // It is remembered, so its drive may not be connected any more.
        if !folder.is_dir() {
            let path = folder.display();
            self.show_error(
                "Export failed",
                &std::io::Error::other(format!(
                    "the folder {path} was not found. Connect its drive or choose another"
                )),
            );
            return;
        }
        let run = ExportRun {
            options: self.settings.encode_options(),
            format: self.settings.export_format,
            resize: self.settings.export_resize,
            output_sharpening: self.settings.output_sharpening(),
            overwrite_policy: self.settings.export_overwrite_policy,
            watermark: self.current_watermark(),
            metadata: self.settings.export_metadata,
        };
        let items = self.export_state.start(is_retry);
        let count = items.len();
        let mut batch = ExportBatch::new(items, &folder, run);
        if let Some(session) = &self.session
            && let Err(e) = batch.use_session(self.catalog.as_ref(), session)
        {
            self.show_error("Export failed", &e);
            return;
        }

        let progress = Arc::new(ExportProgress::default());
        self.export_state.running = Some(Arc::clone(&progress));
        self.show_status(format!("Exporting {}…", photo_count(count)));
        let catalog = self.catalog.as_ref().map(|c| c.path().to_path_buf());
        let renderer = Arc::clone(&self.renderer);
        let work = move || {
            let catalog = catalog.map(|path| Catalog::open(&path)).transpose()?;
            Ok(batch.run(catalog.as_ref(), &renderer, &progress))
        };
        self.tasks.run(ctx, work, TaskResult::Exported);
    }

    pub(crate) fn finish_export(&mut self, result: Result<BatchExportReport, TaskError>) {
        let error = result.as_ref().err().map(ToString::to_string);
        self.export_state.finish(error.as_deref());
        match result {
            Ok(report) => self.show_status(summary(&report)),
            Err(e) => self.show_error("Export failed", e.as_ref()),
        }
    }

    /// Render the progress in the status bar, which is visible in all modules.
    pub(crate) fn ui_export_status(&mut self, ui: &mut egui::Ui) {
        self.export_state.read_changes();
        let Some(progress) = &self.export_state.running else {
            return;
        };
        if progress.is_cancelled() {
            ui.label("Stopping…");
        } else if ui.small_button("Stop export").clicked() {
            progress.cancel();
        }
        ui.add(progress_bar(progress).desired_width(160.0));
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }

    /// Render the progress instead of the export button.
    pub(crate) fn ui_running_export(&mut self, ui: &mut egui::Ui) {
        let Some(progress) = &self.export_state.running else {
            return;
        };
        ui.add(progress_bar(progress));
        ui.add_space(4.0);
        if progress.is_cancelled() {
            ui.weak("Stopping after the current photo…");
        } else if ui
            .button("Cancel")
            .on_hover_text("Stop after the current photo. Files that are exported already stay")
            .clicked()
        {
            progress.cancel();
        }
    }

    /// List the photos without a file, and offer to export them again.
    pub(crate) fn ui_export_problems(&mut self, ui: &mut egui::Ui, is_ready: bool) {
        let queue = &self.export_state.queue;
        let count = queue.iter().filter(|photo| photo.needs_retry()).count();
        if count == 0 {
            return;
        }
        let mut failed = Vec::new();
        for photo in queue {
            if let Some(PhotoExport::Failed(reason)) = &photo.state {
                failed.push((&photo.label, reason));
            }
        }
        let text = if failed.len() == count {
            format!("Retry {count} failed")
        } else {
            format!("Export the remaining {count}")
        };
        ui.add_space(4.0);
        let is_clicked = ui
            .add_enabled(is_ready, egui::Button::new(text))
            .on_hover_text("Leaves out the photos that are finished. Uses the settings above")
            .clicked();
        if !failed.is_empty() {
            ui.add_space(8.0);
            ui.strong("Failed");
            for (label, reason) in failed {
                ui.label(label);
                ui.weak(reason);
            }
        }
        if is_clicked {
            self.run_export(ui.ctx(), true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state(states: &[Option<PhotoExport>]) -> ExportState {
        let photo = |state: &Option<PhotoExport>| QueuedPhoto {
            filename: "a.jpg".into(),
            state: state.clone(),
            ..QueuedPhoto::unknown(ImageId::new())
        };
        ExportState {
            queue: states.iter().map(photo).collect(),
            ..Default::default()
        }
    }

    #[test]
    fn test_retry_keeps_names_and_leaves_out_finished_photos() {
        let mut state = state(&[None, None, None]);
        let names = |items: Vec<ExportItem>| -> Vec<String> {
            items.into_iter().map(|item| item.name).collect()
        };
        assert_eq!(names(state.start(false)), ["a", "a_1", "a_2"]);

        // The first photo is finished, the second failed, and the third was not started.
        state.queue[0].state = Some(PhotoExport::Written("a.jpg".into()));
        state.queue[1].state = Some(PhotoExport::Failed("Disk full".into()));
        state.queue.remove(0);
        assert_eq!(names(state.start(true)), ["a_1", "a_2"]);
        assert_eq!(names(state.start(false)), ["a", "a_1"]);
    }

    #[test]
    fn test_photo_fails_if_the_export_ends_early() {
        let mut state = state(&[Some(PhotoExport::Running), Some(PhotoExport::Waiting)]);
        state.finish(Some("Crash"));
        let failed = PhotoExport::Failed("Crash".into());
        assert_eq!(state.queue[0].state, Some(failed));
        assert!(state.queue.iter().all(QueuedPhoto::needs_retry));
    }

    #[test]
    fn test_summary() {
        let mut report = BatchExportReport {
            written: vec!["a.jpg".into()],
            ..Default::default()
        };
        assert_eq!(summary(&report), "Exported: a.jpg");
        report.failed = vec!["Disk full".into()];
        assert_eq!(summary(&report), "Export finished: 1 exported, 1 failed");
        report.remaining = 3;
        let expected = "Export stopped: 1 exported, 1 failed, 3 not exported";
        assert_eq!(summary(&report), expected);
    }
}
