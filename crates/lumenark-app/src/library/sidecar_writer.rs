//! Writing XMP sidecars in the background after changes, and reading them again on request.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use eframe::egui;
use lumenark_catalog::Catalog;
use lumenark_core::{CustomMetadataIssue, CustomMetadataIssueKind, DevelopIssueKind, ImageId};
use lumenark_services::{
    DevelopReimportPreviewReport, FailedFile, ReimportReport, SavedSidecars, ServiceError,
    SidecarNaming, SidecarReport, preview_develop_reimport, reimport_sidecars,
    reimport_sidecars_confirmed, save_sidecars, write_sidecars,
};

use crate::app::LumenarkApp;
use crate::import::ui_files;
use crate::library::sidebar::{ui_confirm_localized, ui_confirm_with_localized};
use crate::library::view::PhotoAction;
use crate::localization::{Localizer, MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// Several changes in a row are written together.
const INTERVAL_SECONDS: f64 = 3.0;
const RETRY_SECONDS: f64 = 60.0;
/// How long closing the app may take. The rest is written after the next start.
const CLOSING_LIMIT: Duration = Duration::from_secs(3);

#[derive(Default)]
pub(crate) struct SidecarWriter {
    /// Stops the running task when set to `true`.
    running: Option<Arc<AtomicBool>>,
    /// When to look for changes again, in seconds since the start.
    next_check: f64,
    /// What could not be written since the last try.
    failed: Vec<FailedFile>,
    /// Photos that were not found.
    missing: usize,
    /// Sidecars that contain something the library does not.
    unread: Vec<(ImageId, PathBuf)>,
    /// Whether to ask before overwriting them.
    asks_to_overwrite: bool,
    /// Photos whose sidecars the user wants to save, until the running task has ended.
    wanted: Vec<ImageId>,
    /// Those of them with unread sidecars. The user decides whether to overwrite them.
    wanted_unread: Vec<(ImageId, PathBuf)>,
    /// A foreign-develop re-import waiting for the user's informed confirmation.
    reimport_preview: Option<DevelopReimportPreviewReport>,
}

/// Render the buttons for saving and reading sidecars.
pub(crate) fn ui_sidecar_actions(
    ui: &mut egui::Ui,
    localization: &Localizer,
    action: &mut Option<PhotoAction>,
) {
    let hint = localization.text(MessageId::LibrarySaveSidecarsHint);
    if ui
        .button(localization.text(MessageId::LibrarySaveSidecars))
        .on_hover_text(hint)
        .clicked()
    {
        *action = Some(PhotoAction::SaveSidecars);
    }
    if ui
        .button(localization.text(MessageId::LibraryReimportSidecars))
        .clicked()
    {
        *action = Some(PhotoAction::AskToReimport);
    }
}

impl SidecarWriter {
    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    fn add(&mut self, report: SidecarReport) {
        // Only the latest reason for each photo.
        self.failed
            .retain(|old| report.failed.iter().all(|new| new.path != old.path));
        self.failed.extend(report.failed);
        self.missing += report.missing;
        self.unread
            .retain(|old| report.unread.iter().all(|new| new.0 != old.0));
        self.unread.extend(report.unread);
    }
}

fn ui_develop_preview(
    ui: &mut egui::Ui,
    preview: &DevelopReimportPreviewReport,
    localization: &Localizer,
) {
    for item in &preview.photos {
        ui.strong(item.path.display().to_string());
        if item.native_graph.is_some() {
            ui.label(localization.text(MessageId::LibrarySidecarNativeGraph));
        }
        for issue in &item.custom_metadata_issues {
            ui.label(custom_metadata_issue_text(issue, localization));
            // The parser's original diagnostic is not represented as translated prose.
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, issue.message.as_str());
            ui.weak(localization.format(MessageId::TechnicalDetails, &args));
        }
        for issue in &item.comment_issues {
            let args = MessageArgs::new().with("reason", issue.reason.as_str());
            ui.weak(localization.format(MessageId::LibrarySidecarCommentsNotImported, &args));
        }
        if let Some(outcome) = &item.develop {
            let report = &outcome.report;
            let provenance = &report.provenance;
            let process = match provenance.process_version.as_deref() {
                Some(version) => version.to_string(),
                None if provenance.assumed_process_2012 => {
                    localization.text(MessageId::LibrarySidecarAssumedProcess)
                }
                None => localization.text(MessageId::LibrarySidecarUnknownProcess),
            };
            let args = MessageArgs::new()
                .with("source", provenance.source.name())
                .with("mapping-version", u64::from(provenance.mapping_version))
                .with("process", process.as_str());
            ui.weak(localization.format(MessageId::LibrarySidecarMappingSummary, &args));
            for change in &report.mapped {
                // Raw property names and values; the numbers keep their format.
                ui.label(format!(
                    "{}: {:.3} → {:.3}",
                    change.property, change.before, change.after
                ));
            }
            for issue in &report.issues {
                let value = issue.value.as_deref().unwrap_or_default();
                let args = MessageArgs::new()
                    .with("property", issue.property.as_str())
                    .with("kind", develop_issue_key(issue.kind))
                    .with("value", value)
                    .with(
                        "value-kind",
                        if value.is_empty() { "zero" } else { "nonzero" },
                    );
                ui.label(localization.format(MessageId::DevelopFieldIssue, &args));
            }
        }
        ui.add_space(4.0);
    }
    let title = localization.text(MessageId::LibrarySidecarNotRead);
    ui_files(ui, &title, &preview.failed, localization);
}

/// The stable app-side key of a develop issue kind for its select message.
fn custom_metadata_issue_text(issue: &CustomMetadataIssue, localization: &Localizer) -> String {
    let fallback = localization.text(MessageId::LibrarySidecarCustomMetadata);
    let field = issue.field_name.as_deref().unwrap_or(fallback.as_str());
    let args = MessageArgs::new()
        .with("field", field)
        .with("kind", custom_metadata_issue_key(issue.kind));
    localization.format(MessageId::LibrarySidecarCustomMetadataIssue, &args)
}

const fn custom_metadata_issue_key(kind: CustomMetadataIssueKind) -> &'static str {
    match kind {
        CustomMetadataIssueKind::InvalidEnvelope => "invalid-envelope",
        CustomMetadataIssueKind::UnsupportedVersion => "unsupported-version",
        CustomMetadataIssueKind::InvalidDefinition => "invalid-definition",
        CustomMetadataIssueKind::UnsupportedDefinition => "unsupported-definition",
        CustomMetadataIssueKind::DefinitionConflict => "definition-conflict",
        CustomMetadataIssueKind::DuplicateField => "duplicate-field",
        CustomMetadataIssueKind::InvalidValue => "invalid-value",
    }
}

const fn develop_issue_key(kind: DevelopIssueKind) -> &'static str {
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

impl LumenarkApp {
    /// Write the sidecars that the user asked for, and those of photos that changed.
    pub(crate) fn write_sidecars_automatically(&mut self, ctx: &egui::Context) {
        let Some(catalog) = &self.catalog else { return };
        if self.backup_window.uses_catalog() || self.sidecars.is_running() {
            return;
        }
        if !self.sidecars.wanted.is_empty() {
            let ids = std::mem::take(&mut self.sidecars.wanted);
            // Nothing cancels it, because the user asked for it.
            self.sidecars.running = Some(Arc::default());
            let (path, naming) = (catalog.path().to_path_buf(), self.settings.sidecars.naming);
            let work = move || save_sidecars(&Catalog::open(&path)?, &ids, naming);
            self.tasks.run(ctx, work, TaskResult::SidecarsSaved);
            return;
        }
        if !self.settings.sidecars.writes {
            return;
        }
        let now = ctx.input(|i| i.time);
        if now < self.sidecars.next_check {
            // A change could have caused this frame.
            let wait = Duration::from_secs_f64(self.sidecars.next_check - now);
            ctx.request_repaint_after(wait);
            return;
        }
        self.sidecars.next_check = now + INTERVAL_SECONDS;
        match catalog.pending_sidecars(1) {
            Ok(pending) if pending.is_empty() => return,
            Ok(_) => {}
            Err(e) => {
                self.sidecars.next_check = now + RETRY_SECONDS;
                return self.show_message_error(MessageId::ErrorFindSidecarChanges, &e);
            }
        }
        let is_cancelled = Arc::new(AtomicBool::new(false));
        self.sidecars.running = Some(Arc::clone(&is_cancelled));
        let (path, naming) = (catalog.path().to_path_buf(), self.settings.sidecars.naming);
        let work = move || {
            let catalog = Catalog::open(&path)?;
            write_sidecars(&catalog, naming, &is_cancelled, None)
        };
        self.tasks.run(ctx, work, TaskResult::SidecarsWritten);
    }

    pub(crate) fn finish_sidecars(
        &mut self,
        ctx: &egui::Context,
        result: Result<SidecarReport, TaskError>,
    ) {
        self.sidecars.running = None;
        let report = match result {
            Ok(report) => report,
            Err(e) => {
                self.sidecars.next_check = ctx.input(|i| i.time) + RETRY_SECONDS;
                return self.show_task_error(MessageId::ErrorWriteSidecars, e.as_ref());
            }
        };
        if let Some(first) = report.failed.first() {
            let args = MessageArgs::new()
                .with("count", report.failed.len())
                .with("details-kind", "nonzero")
                .with(TECHNICAL_DETAILS, first.reason.as_str());
            let error = std::io::Error::other(first.reason.clone());
            self.show_message_error_with_args(MessageId::StatusSidecarsNotWritten, &args, &error);
        }
        if !report.unread.is_empty() && report.failed.is_empty() {
            let args = MessageArgs::new().with("count", report.unread.len());
            self.show_message(MessageId::StatusSidecarsUnread, &args);
        }
        self.sidecars.add(report);
    }

    /// Save the edits and metadata of photos to sidecars, even if this is off in the settings.
    pub(crate) fn save_sidecars(&mut self, ctx: &egui::Context, ids: Vec<ImageId>) {
        // What the user sees, not only what is in the catalog already.
        self.finish_descriptions(&[]);
        if let Err(e) = self.save_edits() {
            return self.show_service_error(MessageId::ErrorSidecarsSaveEdits, &e);
        }
        self.show_message(MessageId::StatusSavingSidecars, &MessageArgs::new());
        self.sidecars.wanted.extend(ids);
        // The next frame starts the task.
        ctx.request_repaint();
    }

    pub(crate) fn finish_saving_sidecars(&mut self, result: Result<SavedSidecars, TaskError>) {
        self.sidecars.running = None;
        let report = match result {
            Ok(report) => report,
            Err(e) => return self.show_task_error(MessageId::ErrorSaveSidecars, e.as_ref()),
        };
        let is_open = |id: &ImageId| !report.saved.contains(id);
        self.sidecars.unread.retain(|(id, _)| is_open(id));
        match report.failed.first() {
            Some(first) => {
                let name = first.path.file_name().unwrap_or_default().display();
                let details = format!("{name}: {}", first.reason);
                let args = saved_args(&report, Some(&details));
                let error = std::io::Error::other(details.clone());
                self.show_message_error_with_args(MessageId::StatusSidecarsSaved, &args, &error);
            }
            None => {
                let args = saved_args(&report, None);
                self.show_message(MessageId::StatusSidecarsSaved, &args);
            }
        }
        self.sidecars.wanted_unread = report.unread;
    }

    /// Ask whether to replace sidecars that contain something the library does not.
    fn ui_unread_question(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        let args = MessageArgs::new().with("count", self.sidecars.wanted_unread.len());
        let title = localization.format(MessageId::LibraryOverwriteQuestion, &args);
        let text = localization.text(MessageId::LibraryOverwriteText);
        let accept = localization.text(MessageId::ActionOverwrite);
        let unread = &self.sidecars.wanted_unread;
        let answer = ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .max_height(120.0)
                .show(ui, |ui| {
                    for (_, path) in unread {
                        ui.weak(path.display().to_string());
                    }
                });
        });
        let Some(is_confirmed) = answer else { return };
        let unread = std::mem::take(&mut self.sidecars.wanted_unread);
        let (true, Some(catalog)) = (is_confirmed, &self.catalog) else {
            return;
        };
        let ids: Vec<_> = unread.into_iter().map(|(id, _)| id).collect();
        match catalog.allow_overwriting_sidecars(&ids) {
            Ok(()) => self.save_sidecars(ctx, ids),
            Err(e) => self.show_message_error(MessageId::ErrorOverwriteSidecars, &e),
        }
    }

    /// Ask before metadata is replaced or files are overwritten.
    pub(crate) fn ui_sidecar_questions(&mut self, ctx: &egui::Context) {
        let localization = self.localization.clone();
        if self.sidecars.asks_to_overwrite {
            let text = localization.text(MessageId::LibraryOverwriteSidecarsText);
            let title = localization.text(MessageId::LibraryOverwriteSidecarsQuestion);
            let accept = localization.text(MessageId::ActionOverwrite);
            if let Some(answer) = ui_confirm_localized(ctx, &localization, &title, &text, &accept) {
                self.sidecars.asks_to_overwrite = false;
                if answer {
                    self.overwrite_sidecars();
                }
            }
        } else if !self.sidecars.wanted_unread.is_empty() {
            self.ui_unread_question(ctx);
        } else if self.sidecars.reimport_preview.is_some() {
            self.ui_reimport_preview(ctx);
        } else if !self.library.photos_to_reimport.is_empty() {
            let text = localization.text(MessageId::LibraryReimportText);
            let title = localization.text(MessageId::LibraryReimportQuestion);
            let accept = localization.text(MessageId::ActionReimport);
            if let Some(answer) = ui_confirm_localized(ctx, &localization, &title, &text, &accept) {
                let ids = std::mem::take(&mut self.library.photos_to_reimport);
                if answer {
                    self.reimport(ctx, &ids);
                }
            }
        }
    }

    /// Show the exact foreign changes and issues before confirming them.
    fn ui_reimport_preview(&mut self, ctx: &egui::Context) {
        let Some(preview) = self.sidecars.reimport_preview.take() else {
            return;
        };
        let localization = self.localization.clone();
        let args = MessageArgs::new().with("count", preview.photos.len());
        let title = localization.format(MessageId::LibraryReimportPreviewQuestion, &args);
        let text = localization.text(MessageId::LibraryReimportPreviewText);
        let accept = localization.text(MessageId::ActionReimport);
        let answer = ui_confirm_with_localized(ctx, &localization, &title, &text, &accept, |ui| {
            egui::ScrollArea::vertical()
                .max_height(280.0)
                .show(ui, |ui| ui_develop_preview(ui, &preview, &localization));
        });
        match answer {
            Some(true) => self.reimport_confirmed(ctx, &preview),
            Some(false) => {}
            None => self.sidecars.reimport_preview = Some(preview),
        }
    }

    fn overwrite_sidecars(&mut self) {
        let Some(catalog) = &self.catalog else { return };
        let unread = std::mem::take(&mut self.sidecars.unread);
        let ids: Vec<_> = unread.iter().map(|(id, _)| *id).collect();
        match catalog.allow_overwriting_sidecars(&ids) {
            Ok(()) => self.sidecars.next_check = 0.0,
            Err(e) => {
                self.sidecars.unread = unread;
                self.show_message_error(MessageId::ErrorOverwriteSidecars, &e);
            }
        }
    }

    /// Read a preview before asking to replace catalog state.
    pub(crate) fn ask_to_reimport(&mut self, ids: Vec<ImageId>) {
        // Save the open session first, so the preview contains the graph the
        // user actually sees rather than an older catalog value.
        if !self.may_close_session() {
            return;
        }
        self.sidecars.reimport_preview = None;
        self.library.photos_to_reimport.clear();
        let Some(catalog) = &self.catalog else { return };
        match preview_develop_reimport(catalog, &ids) {
            Ok(preview) => {
                let needs_details = preview.photos.iter().any(|item| {
                    item.develop.is_some()
                        || !item.custom_metadata_issues.is_empty()
                        || !item.comment_issues.is_empty()
                });
                if needs_details {
                    self.sidecars.reimport_preview = Some(preview);
                } else {
                    // No settings that need a detailed review: retain the shorter
                    // native metadata confirmation and its existing behavior.
                    self.library.photos_to_reimport = ids;
                }
            }
            Err(error) => self.show_service_error(MessageId::ErrorPreviewReimport, &error),
        }
    }

    fn reimport(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        if !self.may_close_session() {
            return;
        }
        let Some(catalog) = &self.catalog else { return };
        let result = reimport_sidecars(catalog, ids);
        self.finish_reimport(ctx, result);
    }

    fn reimport_confirmed(&mut self, ctx: &egui::Context, preview: &DevelopReimportPreviewReport) {
        if !self.may_close_session() {
            return;
        }
        let Some(catalog) = &self.catalog else { return };
        let result = reimport_sidecars_confirmed(catalog, preview);
        self.finish_reimport(ctx, result);
    }

    fn finish_reimport(
        &mut self,
        ctx: &egui::Context,
        result: Result<ReimportReport, ServiceError>,
    ) {
        self.refresh_catalog_info();
        self.show_changed_edits(ctx);
        let report = match result {
            Ok(report) => report,
            Err(e) => return self.show_service_error(MessageId::ErrorReimport, &e),
        };
        for id in &report.replaced {
            self.library.thumbnails.invalidate(*id);
        }
        let is_open = |id: &ImageId| !report.replaced.contains(id);
        self.sidecars.unread.retain(|(id, _)| is_open(id));
        let first_issue = report
            .failed
            .first()
            .or_else(|| report.comment_issues.first());
        match first_issue {
            Some(first) => {
                let name = first.path.file_name().unwrap_or_default().display();
                let details = format!("{name}: {}", first.reason);
                let args = reimport_args(&report, Some(&details));
                let error = std::io::Error::other(details.clone());
                self.show_message_error_with_args(MessageId::StatusReimport, &args, &error);
            }
            None => {
                let args = reimport_args(&report, None);
                self.show_message(MessageId::StatusReimport, &args);
            }
        }
    }

    /// Open the photo again if its edits changed in the catalog.
    pub(crate) fn show_changed_edits(&mut self, ctx: &egui::Context) {
        let (Some(catalog), Some(session)) = (&self.catalog, &self.session) else {
            return;
        };
        let (id, path) = (session.image_ref().id, session.image_ref().path.clone());
        let stored = catalog.get_image(id);
        if stored.is_ok_and(|(_, graph)| graph == *session.graph()) {
            return;
        }
        self.close_removed_photo(&[id]);
        if self.module == crate::app::Module::Develop {
            self.open(ctx, path, Some(id));
        }
    }

    /// Write the latest changes before the app closes.
    pub(crate) fn write_last_sidecars(&mut self) {
        let Some(catalog) = self
            .catalog
            .as_ref()
            .filter(|_| self.settings.sidecars.writes)
        else {
            return;
        };
        if let Some(running) = &self.sidecars.running {
            running.store(true, Ordering::Relaxed);
        }
        let deadline = Some(Instant::now() + CLOSING_LIMIT);
        let naming = self.settings.sidecars.naming;
        match write_sidecars(catalog, naming, &AtomicBool::new(false), deadline) {
            Ok(report) => self.sidecars.add(report),
            Err(e) => self.show_service_error(MessageId::ErrorWriteSidecars, &e),
        }
    }

    /// Try everything again that could not be written.
    pub(crate) fn retry_sidecars(&mut self) {
        let Some(catalog) = self
            .catalog
            .as_ref()
            .filter(|_| self.settings.sidecars.writes)
        else {
            return;
        };
        self.sidecars.failed.clear();
        self.sidecars.missing = 0;
        self.sidecars.unread.clear();
        self.sidecars.next_check = 0.0;
        if let Err(e) = catalog.retry_sidecars() {
            self.show_message_error(MessageId::ErrorFindSidecarChanges, &e);
        }
    }

    /// Render the settings of sidecars.
    pub(crate) fn ui_sidecar_settings(&mut self, ui: &mut egui::Ui) {
        let localization = self.localization.clone();
        let settings = &mut self.settings.sidecars;
        let text = localization.text(MessageId::LibrarySidecarSettingsText);
        let is_changed = ui.toggle(&mut settings.writes, text).changed();
        ui.weak(localization.text(MessageId::LibrarySidecarSettingsHint));
        // Also used if the user saves sidecars by hand.
        let naming_name = |naming| match naming {
            SidecarNaming::WithExtension => {
                localization.text(MessageId::LibrarySidecarNamingWithExtension)
            }
            SidecarNaming::WithoutExtension => {
                localization.text(MessageId::LibrarySidecarNamingWithoutExtension)
            }
        };
        ui.horizontal(|ui| {
            ui.label(localization.text(MessageId::LibrarySidecarNaming));
            egui::ComboBox::from_id_salt("sidecar naming")
                .selected_text(naming_name(settings.naming))
                .width(230.0)
                .show_ui(ui, |ui| {
                    for naming in SidecarNaming::ALL {
                        ui.selectable_value(&mut settings.naming, naming, naming_name(naming));
                    }
                });
        });
        if is_changed {
            if !self.settings.sidecars.writes
                && let Some(running) = &self.sidecars.running
            {
                running.store(true, Ordering::Relaxed);
            }
            self.retry_sidecars();
        }
        if !self.settings.sidecars.writes {
            return;
        }
        if self.sidecars.is_running() {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(localization.text(MessageId::LibrarySidecarWriting));
            });
        }
        let (failed, missing) = (&self.sidecars.failed, self.sidecars.missing);
        let unread = &self.sidecars.unread;
        if failed.is_empty() && missing == 0 && unread.is_empty() {
            return;
        }
        if missing > 0 {
            let args = MessageArgs::new().with("count", missing);
            ui.label(localization.format(MessageId::LibrarySidecarMissingPhotos, &args));
        }
        egui::ScrollArea::vertical()
            .id_salt("failed sidecars")
            .max_height(160.0)
            .show(ui, |ui| {
                let title = localization.text(MessageId::LibrarySidecarNotWritten);
                ui_files(ui, &title, failed, &localization);
                if !unread.is_empty() {
                    ui.add_space(6.0);
                    ui.strong(localization.text(MessageId::LibrarySidecarUnreadTitle));
                    ui.weak(localization.text(MessageId::LibrarySidecarUnreadHint));
                    for (_, path) in unread {
                        ui.label(path.display().to_string());
                    }
                }
            });
        let mut asks_to_overwrite = false;
        let mut tries_again = false;
        ui.horizontal(|ui| {
            tries_again = ui
                .button(localization.text(MessageId::ActionTryAgain))
                .clicked();
            if !unread.is_empty() {
                asks_to_overwrite = ui
                    .button(localization.text(MessageId::LibrarySidecarOverwrite))
                    .clicked();
            }
        });
        self.sidecars.asks_to_overwrite |= asks_to_overwrite;
        if tries_again {
            self.retry_sidecars();
        }
    }
}

/// The arguments of the saved-sidecars status. `details` is the raw reason of
/// the first file that could not be written, if any.
fn saved_args<'a>(report: &SavedSidecars, details: Option<&'a str>) -> MessageArgs<'a> {
    let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
    MessageArgs::new()
        .with("saved", report.saved.len())
        .with("empty-kind", kind(report.empty))
        .with("empty", report.empty)
        .with("copies-kind", kind(report.copies))
        .with("copies", report.copies)
        .with("unread-kind", kind(report.unread.len()))
        .with("unread", report.unread.len())
        .with("failed-kind", kind(report.failed.len()))
        .with("failed", report.failed.len())
        .with(
            "details-kind",
            if details.is_some() { "nonzero" } else { "zero" },
        )
        .with(TECHNICAL_DETAILS, details.unwrap_or(""))
}

/// The arguments of the re-import status. `details` is the raw reason of the
/// first failed file or comment issue, if any.
fn reimport_args<'a>(report: &ReimportReport, details: Option<&'a str>) -> MessageArgs<'a> {
    let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
    let developed = report
        .develop
        .iter()
        .filter(|result| result.applied)
        .count();
    MessageArgs::new()
        .with("replaced", report.replaced.len())
        .with("without-kind", kind(report.without_sidecar))
        .with("without", report.without_sidecar)
        .with("orphaned-kind", kind(report.edits_of_others))
        .with("orphaned", report.edits_of_others)
        .with("developed-kind", kind(developed))
        .with("developed", developed)
        .with("comments-kind", kind(report.comment_issues.len()))
        .with("comments", report.comment_issues.len())
        .with("failed-kind", kind(report.failed.len()))
        .with("failed", report.failed.len())
        .with(
            "details-kind",
            if details.is_some() { "nonzero" } else { "zero" },
        )
        .with(TECHNICAL_DETAILS, details.unwrap_or(""))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_saved_text() {
        let localization = Localizer::bootstrap();
        let text = |report: &SavedSidecars, details: Option<&str>| {
            let args = saved_args(report, details);
            localization.format(MessageId::StatusSidecarsSaved, &args)
        };
        let mut report = SavedSidecars {
            saved: vec![ImageId::new(), ImageId::new()],
            ..Default::default()
        };
        assert_eq!(text(&report, None), "Sidecars: 2 saved");
        report.empty = 1;
        let expected = "Sidecars: 2 saved, 1 without anything to save";
        assert_eq!(text(&report, None), expected);
        report.copies = 2;
        report.failed.push(FailedFile {
            path: "/photos/a.dng".into(),
            reason: "disk failure".into(),
        });
        let expected = "Sidecars: 2 saved, 1 without anything to save, 2 not saved, because \
                        virtual copies have no sidecar, 1 failed: a.dng: disk failure";
        assert_eq!(text(&report, Some("a.dng: disk failure")), expected);
    }

    #[test]
    fn test_reimport_text() {
        let localization = Localizer::bootstrap();
        let text = |report: &ReimportReport, details: Option<&str>| {
            let args = reimport_args(report, details);
            localization.format(MessageId::StatusReimport, &args)
        };
        let mut report = ReimportReport {
            replaced: vec![ImageId::new()],
            ..Default::default()
        };
        assert_eq!(text(&report, None), "Metadata: 1 re-imported");
        report.without_sidecar = 2;
        report.edits_of_others = 1;
        report.comment_issues.push(FailedFile {
            path: "/photos/a.dng".into(),
            reason: "unreadable envelope".into(),
        });
        let expected = "Metadata: 1 re-imported, 2 without a sidecar, 1 without edits, which \
                        belong to a removed copy, 1 with comments not imported: a.dng: unreadable \
                        envelope";
        assert_eq!(text(&report, Some("a.dng: unreadable envelope")), expected);
    }

    #[test]
    fn custom_metadata_issues_use_stable_localized_kinds() {
        let localization = Localizer::bootstrap();
        let cases = [
            (
                CustomMetadataIssueKind::InvalidEnvelope,
                "Invalid custom-metadata envelope",
            ),
            (
                CustomMetadataIssueKind::UnsupportedVersion,
                "Unsupported custom-metadata version",
            ),
            (
                CustomMetadataIssueKind::InvalidDefinition,
                "Invalid custom-field definition",
            ),
            (
                CustomMetadataIssueKind::UnsupportedDefinition,
                "Unsupported custom-field definition",
            ),
            (
                CustomMetadataIssueKind::DefinitionConflict,
                "Conflicting custom-field definition",
            ),
            (
                CustomMetadataIssueKind::DuplicateField,
                "Duplicate custom field",
            ),
            (
                CustomMetadataIssueKind::InvalidValue,
                "Invalid custom-field value",
            ),
        ];
        for (kind, expected) in cases {
            let issue = CustomMetadataIssue::new(kind, None, "raw diagnostic");
            assert_eq!(
                custom_metadata_issue_text(&issue, &localization),
                format!("Custom metadata: {expected}")
            );
        }
    }
}
