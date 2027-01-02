//! Running the export of the queued photos, and showing its progress and problems.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use eframe::egui::{self, Color32};
use lumenark_catalog::Catalog;
use lumenark_core::{FolderId, ImageFormat, ImageId, ImageRef};
use lumenark_services::{
    BatchExportReport, ExportBatch, ExportDestination, ExportFiles, ExportItem, ExportProgress,
    ExportQueueFile, ExportRun, ExportTargets, PhotoExport, StoredPhoto, StoredQueue,
    has_credentials, prepare_new_files,
};
use tracing::error;

use crate::app::{LumenarkApp, Module};
use crate::export::presets::PresetDialog;
use crate::export::watermark::WatermarkOwner;
use crate::library::view::REJECT_COLOR;
use crate::localization::{Localizer, MessageArgs, MessageId, OwnedMessageArgs};
use crate::tasks::{TaskError, TaskResult};

/// A photo in the export queue.
pub(crate) struct QueuedPhoto {
    pub id: ImageId,
    /// The file name, raw. Also a status argument in the queue messages.
    pub(crate) filename: String,
    /// The virtual copy number, 0 for the first copy. Also a status argument.
    pub(crate) variant: u32,
    /// Name of the exported file without extension, once the export was started.
    name: Option<String>,
    /// `None` before the first export.
    pub state: Option<PhotoExport>,
}

impl QueuedPhoto {
    pub fn new(image: &ImageRef) -> Self {
        Self {
            id: image.id,
            filename: image.filename.clone(),
            variant: image.variant,
            name: None,
            state: None,
        }
    }

    /// A photo that is not in the catalog. Its export fails and tells why.
    pub fn unknown(id: ImageId) -> Self {
        Self {
            id,
            filename: id.to_string(),
            variant: 0,
            name: None,
            state: None,
        }
    }

    /// What the user sees: the file name, with the copy number for virtual copies.
    pub fn display_label(&self, localization: &Localizer) -> String {
        if self.variant == 0 {
            self.filename.clone()
        } else {
            let args = MessageArgs::new()
                .with("filename", self.filename.as_str())
                .with("number", self.variant as u64);
            localization.format(MessageId::ExportQueuePhotoLabelCopy, &args)
        }
    }

    /// The legacy English label, byte-identical to what earlier versions composed.
    ///
    /// This feeds the gallery photo labels that `publish_photos` persists in the
    /// catalog (through [`ExportState::next_photos`]), so it must stay
    /// byte-identical and is never shown in the UI.
    pub fn stored_label(&self) -> String {
        if self.variant == 0 {
            self.filename.clone()
        } else {
            format!("{}, copy {number}", self.filename, number = self.variant)
        }
    }

    /// A photo that was left over when the app closed.
    fn left_over(image: &ImageRef, stored: StoredPhoto) -> Self {
        let state = match (&stored.name, stored.problem) {
            (_, Some(problem)) => Some(PhotoExport::Failed(problem)),
            (Some(_), None) => Some(PhotoExport::Waiting),
            (None, None) => None,
        };
        Self {
            name: stored.name,
            state,
            ..Self::new(image)
        }
    }

    /// What to keep until the next start. `None` if the photo has a file.
    fn to_stored(&self) -> Option<StoredPhoto> {
        let problem = match &self.state {
            Some(PhotoExport::Written(_) | PhotoExport::Skipped(_)) => return None,
            Some(PhotoExport::Failed(reason)) => Some(reason.clone()),
            // It is exported again from the start.
            Some(PhotoExport::Running | PhotoExport::Waiting) | None => None,
        };
        Some(StoredPhoto {
            id: self.id,
            name: self.name.clone(),
            problem,
        })
    }

    /// Whether the last export has a file for this photo.
    fn is_finished(&self) -> bool {
        matches!(
            self.state,
            Some(PhotoExport::Written(_) | PhotoExport::Skipped(_))
        )
    }

    /// Whether an export was started, but has no file for this photo.
    fn needs_retry(&self) -> bool {
        matches!(
            self.state,
            Some(PhotoExport::Waiting | PhotoExport::Failed(_))
        )
    }
}

/// Where photos are queued from.
#[derive(Debug, Clone, Default)]
pub(crate) struct QueueOrigin {
    /// The project whose watermark and folder on disk are used.
    pub project: Option<FolderId>,
    /// The virtual folder.
    pub place: Option<FolderId>,
    /// Where the files go, if the project has a folder on disk.
    pub files: Option<ExportFiles>,
}

/// State of the Export module: what is queued and where it goes.
#[derive(Default)]
pub(crate) struct ExportState {
    /// Photos to export, with file names resolved at handoff.
    queue: Vec<QueuedPhoto>,
    /// The project whose watermark is used.
    pub project: Option<FolderId>,
    /// The virtual folder that the photos were queued from.
    place: Option<FolderId>,
    /// Where the files go. It starts with the folder on disk of the project, and is not remembered
    /// for other exports. `None` uses what is remembered.
    files: Option<ExportFiles>,
    /// Name of the last applied preset. The settings may have changed since.
    pub preset: Option<String>,
    pub preset_dialog: Option<PresetDialog>,
    running: Option<Arc<ExportProgress>>,
    /// Where the queue is kept. `None` without a catalog.
    file: Option<ExportQueueFile>,
    /// Whether the queue changed since it was written.
    is_changed: bool,
    saved_at: f64,
    /// Whether the queue is from the last time the app ran, and the user did not see it yet.
    is_left_over: bool,
    /// Whether an export ended, and the user did not see its result in the module yet.
    has_new_result: bool,
    /// The check of the queued photos for Content Credentials: the photos and
    /// format it ran for, and how many of them have credentials.
    pub credentials_check: Option<(Vec<ImageId>, ImageFormat, usize)>,
    /// A check is running for these photos and this format.
    pub credentials_loading: Option<(Vec<ImageId>, ImageFormat)>,
}

impl ExportState {
    /// Forget photos that are not in the library any more.
    pub fn remove(&mut self, ids: &[ImageId]) {
        let ids: HashSet<_> = ids.iter().collect();
        self.queue.retain(|photo| !ids.contains(&photo.id));
        self.is_changed = true;
    }

    pub fn clear(&mut self) {
        self.set_queue(Vec::new(), QueueOrigin::default());
    }

    pub fn queue(&self) -> &[QueuedPhoto] {
        &self.queue
    }

    pub fn set_queue(&mut self, queue: Vec<QueuedPhoto>, origin: QueueOrigin) {
        self.queue = queue;
        self.set_origin(origin);
        self.is_changed = true;
        self.is_left_over = false;
        self.has_new_result = false;
    }

    fn set_origin(&mut self, origin: QueueOrigin) {
        self.project = origin.project;
        self.place = origin.place;
        self.files = origin.files;
    }

    /// Use another folder on disk of the project, unless its files are written already.
    pub fn change_files(&mut self, project: FolderId, files: Option<ExportFiles>) {
        let is_started = self.queue.iter().any(|photo| photo.state.is_some());
        if self.project == Some(project) && !is_started {
            self.files = files;
            self.is_changed = true;
        }
    }

    /// Add a photo behind the others, also while an export runs. Photos that are finished make
    /// room for it. Returns `false` if it is waiting in the queue already.
    ///
    /// Its origin counts only if no other photo is waiting.
    pub fn add(&mut self, photo: QueuedPhoto, origin: QueueOrigin) -> bool {
        let is_running = self.is_running();
        // A running export still shows what it did.
        self.queue
            .retain(|other| !other.is_finished() || (is_running && other.id != photo.id));
        if self.queue.iter().any(|other| other.id == photo.id) {
            return false;
        }
        if self.queue.is_empty() && !is_running {
            self.set_origin(origin);
        }
        self.queue.push(photo);
        self.is_changed = true;
        self.is_left_over = false;
        true
    }

    /// The photos that have no file yet.
    pub fn unfinished(&self) -> impl Iterator<Item = &QueuedPhoto> {
        self.queue.iter().filter(|photo| !photo.is_finished())
    }

    /// The photos that the next export contains, with their stored labels.
    ///
    /// The labels are persisted into the catalog by `publish_photos`, so they
    /// come from [`QueuedPhoto::stored_label`] and must stay byte-identical.
    pub fn next_photos(&self) -> Vec<(ImageId, String)> {
        let has_added = self.queue.iter().any(|photo| photo.state.is_none());
        let photos = self.queue.iter();
        let photos = photos.filter(|photo| !has_added || !photo.is_finished());
        photos
            .map(|photo| (photo.id, photo.stored_label()))
            .collect()
    }

    /// Whether nothing waits, and the user knows the result of the last export.
    pub fn is_done(&self) -> bool {
        !self.is_running() && !self.has_new_result && self.unfinished().next().is_none()
    }

    pub fn remove_at(&mut self, index: usize) {
        self.queue.remove(index);
        self.is_changed = true;
    }

    /// The progress of a running export.
    pub fn progress(&self) -> Option<&ExportProgress> {
        self.running.as_deref()
    }

    /// Number of photos that are left from the last time and that the user did not see yet.
    pub fn left_over(&self) -> usize {
        if self.is_left_over {
            self.queue.len()
        } else {
            0
        }
    }

    /// The user sees the queue.
    pub fn show(&mut self) {
        self.is_left_over = false;
        self.has_new_result = false;
    }

    /// Read the queue of the last time. Photos that `image` does not find are left out.
    fn load(&mut self, file: PathBuf, image: impl Fn(ImageId) -> Option<ImageRef>) {
        let (file, stored) = ExportQueueFile::load(file);
        let photos = stored.photos.into_iter();
        let photos = photos.filter_map(|photo| Some((image(photo.id)?, photo)));
        self.queue = photos
            .map(|(image, photo)| QueuedPhoto::left_over(&image, photo))
            .collect();
        self.project = stored.project;
        self.place = stored.place;
        self.files = stored.files;
        self.is_left_over = !self.queue.is_empty();
        self.is_changed = true;
        self.file = Some(file);
    }

    fn save(&mut self) -> std::io::Result<()> {
        self.is_changed = false;
        let Some(file) = &mut self.file else {
            return Ok(());
        };
        file.save(StoredQueue {
            project: self.project,
            place: self.place,
            files: self.files.clone(),
            photos: self
                .queue
                .iter()
                .filter_map(QueuedPhoto::to_stored)
                .collect(),
        })
    }

    /// Whether an export was started, and all photos of the queue are left of it.
    fn is_rest(&self) -> bool {
        self.queue.iter().all(QueuedPhoto::needs_retry)
    }

    pub fn is_running(&self) -> bool {
        self.running.is_some()
    }

    /// The photos for the next export. With `is_retry` only those that have no file yet, which
    /// keep the names of the first export if they are still free. Photos that were added after an
    /// export are exported without those that it finished.
    fn start(&mut self, is_retry: bool, mut targets: ExportTargets<'_>) -> Vec<ExportItem> {
        // The names of finished photos must not be used again, which could replace their files.
        let is_retry = is_retry || self.is_rest();
        self.is_changed = true;
        self.is_left_over = false;
        let has_added = !is_retry && self.queue.iter().any(|photo| photo.state.is_none());
        if is_retry || has_added {
            for photo in &self.queue {
                if let Some(PhotoExport::Written(path) | PhotoExport::Skipped(path)) = &photo.state
                {
                    targets.reserve(path);
                }
            }
        }
        if has_added {
            self.queue.retain(|photo| !photo.is_finished());
        }
        let mut items = Vec::new();
        for photo in &mut self.queue {
            if is_retry && !photo.needs_retry() {
                continue;
            }
            let old_name = photo.name.as_deref().filter(|_| is_retry);
            let (folder, name) = targets.find(photo.id, &photo.filename, old_name);
            photo.name = Some(name.clone());
            photo.state = Some(PhotoExport::Waiting);
            items.push(ExportItem {
                id: photo.id,
                filename: photo.filename.clone(),
                folder,
                name,
            });
        }
        items
    }

    fn read_changes(&mut self) {
        let changes = self.running.as_ref().map(|running| running.take_changes());
        for (id, state) in changes.unwrap_or_default() {
            if let Some(photo) = self.queue.iter_mut().find(|photo| photo.id == id) {
                photo.state = Some(state);
                self.is_changed = true;
            }
        }
    }

    /// `error` is why the export ended early, if it did.
    fn finish(&mut self, error: Option<&str>) {
        self.read_changes();
        self.running = None;
        self.is_changed = true;
        self.has_new_result = true;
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
    localization: &Localizer,
) -> (String, Color32, Option<String>) {
    let weak = Color32::from_gray(180);
    match state {
        PhotoExport::Waiting if is_running => {
            (localization.text(MessageId::ExportStateWaiting), weak, None)
        }
        PhotoExport::Waiting => (
            localization.text(MessageId::ExportStateNotExported),
            weak,
            Some(localization.text(MessageId::ExportStateStoppedHint)),
        ),
        PhotoExport::Running => (
            localization.text(MessageId::ExportStateExporting),
            Color32::from_rgb(255, 170, 70),
            None,
        ),
        PhotoExport::Written(path) => {
            let green = Color32::from_rgb(120, 210, 120);
            (
                localization.text(MessageId::ExportStateExported),
                green,
                Some(path.display().to_string()),
            )
        }
        PhotoExport::Skipped(path) => {
            let path = path.display().to_string();
            let args = MessageArgs::new().with("path", path.as_str());
            let details = localization.format(MessageId::ExportStateSkippedHint, &args);
            (
                localization.text(MessageId::ExportStateSkipped),
                Color32::WHITE,
                Some(details),
            )
        }
        PhotoExport::Failed(reason) => (
            localization.text(MessageId::ExportStateFailed),
            REJECT_COLOR,
            Some(reason.clone()),
        ),
    }
}

/// Whether an export in this format keeps the Content Credentials of the
/// photo: DNG exports are unchanged copies of the original.
pub(crate) fn export_keeps_credentials(format: ImageFormat) -> bool {
    format == ImageFormat::Dng
}

/// How many of these photos had Content Credentials that an export in this
/// format does not keep.
fn count_credentials_lost(paths: &[PathBuf], format: ImageFormat) -> usize {
    if export_keeps_credentials(format) {
        0
    } else {
        paths.iter().filter(|path| has_credentials(path)).count()
    }
}

/// The message and arguments for the result of an export.
///
/// Formatting happens at the call site, so that a cached status renders again
/// if the active catalog changes.
fn summary(report: &BatchExportReport, credentials_lost: usize) -> (MessageId, OwnedMessageArgs) {
    match (&report.written[..], &report.skipped[..], &report.failed[..]) {
        ([path], [], []) if report.remaining == 0 && credentials_lost == 0 => {
            let path = path.display().to_string();
            let args = MessageArgs::new().with("path", path.as_str());
            return (MessageId::ExportStatusExportedFile, args.to_owned());
        }
        ([], [path], []) if report.remaining == 0 && credentials_lost == 0 => {
            let path = path.display().to_string();
            let args = MessageArgs::new().with("path", path.as_str());
            return (MessageId::ExportStatusSkippedFile, args.to_owned());
        }
        _ => {}
    }
    let kind = |count: usize| if count == 0 { "zero" } else { "nonzero" };
    let start = if report.remaining > 0 {
        "stopped"
    } else {
        "finished"
    };
    let args = MessageArgs::new()
        .with("start", start)
        .with("written", report.written.len())
        .with("skipped-kind", kind(report.skipped.len()))
        .with("skipped", report.skipped.len())
        .with("failed-kind", kind(report.failed.len()))
        .with("failed", report.failed.len())
        .with("remaining-kind", kind(report.remaining))
        .with("remaining", report.remaining);
    if credentials_lost > 0 {
        // The report says again what the Export tab said before the export.
        let args = args
            .with("credentials-kind", kind(credentials_lost))
            .with("credentials", credentials_lost);
        return (
            MessageId::ExportStatusSummaryCredentialsLost,
            args.to_owned(),
        );
    }
    (MessageId::ExportStatusSummary, args.to_owned())
}

/// The bar and text for the progress of an export.
pub(crate) fn progress_bar(
    progress: &ExportProgress,
    localization: &Localizer,
) -> (egui::ProgressBar, String) {
    let (done, total) = progress.photos();
    let part = progress.part();
    let args = MessageArgs::new().with("done", done).with("total", total);
    let text = if part > 0.0 {
        let percent = format!("{:.0}", part * 100.0);
        let args = args.with("percent", percent.as_str());
        localization.format(MessageId::ExportProgressEnlarging, &args)
    } else {
        localization.format(MessageId::ExportProgressPhotos, &args)
    };
    let bar = egui::ProgressBar::new((done as f32 + part) / total.max(1) as f32);
    (bar, text)
}

impl LumenarkApp {
    /// Starts the background check of the queued photos for Content
    /// Credentials, if it has not run for the current queue and format yet.
    /// No check is needed for DNG (unchanged copies keep the credentials)
    /// and an empty queue. The paths are looked up here; the reading runs on
    /// another thread.
    pub(crate) fn ensure_credentials_check(&mut self, ctx: &egui::Context) {
        let format = self.settings.export_format;
        if export_keeps_credentials(format) {
            return;
        }
        let ids: Vec<ImageId> = self
            .export_state
            .queue()
            .iter()
            .map(|photo| photo.id)
            .collect();
        if ids.is_empty() {
            return;
        }
        let matches = self.export_state.credentials_check.as_ref().is_some_and(
            |(checked, checked_format, _)| *checked == ids && *checked_format == format,
        );
        let loading =
            self.export_state.credentials_loading.as_ref().is_some_and(
                |(loading, loading_format)| *loading == ids && *loading_format == format,
            );
        if matches || loading {
            return;
        }
        let paths: Vec<PathBuf> = ids
            .iter()
            .filter_map(|id| {
                self.library
                    .library
                    .image(*id)
                    .map(|image| image.path.clone())
            })
            .collect();
        self.export_state.credentials_loading = Some((ids.clone(), format));
        let check_ids = ids.clone();
        self.tasks.run(
            ctx,
            move || Ok(paths.iter().filter(|path| has_credentials(path)).count()),
            move |result| TaskResult::ExportCredentialsChecked {
                ids: check_ids,
                format,
                with: result.unwrap_or(0),
            },
        );
    }

    /// Whether the check for Content Credentials has a final result for the
    /// current queue and format, so that an export can start with the warning
    /// shown. No check is needed for DNG and an empty queue.
    pub(crate) fn credentials_check_final(&self) -> bool {
        let format = self.settings.export_format;
        if export_keeps_credentials(format) {
            return true;
        }
        let ids: Vec<ImageId> = self
            .export_state
            .queue()
            .iter()
            .map(|photo| photo.id)
            .collect();
        if ids.is_empty() {
            return true;
        }
        self.export_state
            .credentials_check
            .as_ref()
            .is_some_and(|(checked, checked_format, _)| {
                *checked == ids && *checked_format == format
            })
    }

    /// Stores the result of the check of the queued photos for Content
    /// Credentials. A result for a queue that changed meanwhile is kept, but
    /// the module only shows it when it still matches.
    pub(crate) fn finish_export_credentials_check(
        &mut self,
        ids: Vec<ImageId>,
        format: ImageFormat,
        with: usize,
    ) {
        if self.export_state.credentials_loading.as_ref() == Some(&(ids.clone(), format)) {
            self.export_state.credentials_loading = None;
        }
        self.export_state.credentials_check = Some((ids, format, with));
    }

    /// Export the queued photos on another thread. With `is_retry` only those that failed or
    /// were not started.
    pub(crate) fn run_export(&mut self, ctx: &egui::Context, is_retry: bool) {
        let files = self.export_files();
        // Photos would still get the old logo during a copy.
        let is_copying_logo = self.is_copying_logo(WatermarkOwner::Settings);
        if self.export_state.is_running() || !files.is_complete() || is_copying_logo {
            return;
        }
        let destination = files.destination;
        let folder = files.folder.unwrap_or_default();
        if destination.needs_folder()
            && let Some(catalog) = &self.catalog
            && let Err(e) = prepare_new_files(catalog, &folder)
        {
            self.show_service_error(MessageId::ErrorExportFailed, &e);
            return;
        }
        // It is remembered, so its drive may not be connected any more.
        if destination.needs_folder() && !folder.is_dir() {
            let path = folder.display().to_string();
            let io_error = std::io::Error::other(format!(
                "the folder {path} was not found. Connect its drive or choose another"
            ));
            let args = MessageArgs::new().with("path", path.as_str());
            self.show_message_error_with_args(
                MessageId::ErrorExportFolderMissing,
                &args,
                &io_error,
            );
            return;
        }
        let options = match self.settings.encode_options() {
            Ok(options) => options,
            Err(e) => {
                self.show_message_error(MessageId::ErrorExportFailed, &e);
                return;
            }
        };
        let open = self.session.as_ref().map(|session| session.image_ref());
        let targets = ExportTargets::new(
            &self.library.library,
            open,
            destination,
            &folder,
            self.export_state.place,
            self.settings.export_format,
        );
        let items = self.export_state.start(is_retry, targets);
        // The paths of the photos that are exported. They are read on the
        // export thread, never here, to count the Content Credentials that
        // the exported files do not keep.
        let paths: Vec<PathBuf> = items
            .iter()
            .filter_map(|item| {
                self.library
                    .library
                    .image(item.id)
                    .map(|image| image.path.clone())
            })
            .collect();
        let run = ExportRun {
            destination,
            folder,
            options,
            format: self.settings.export_format,
            uses_camera_jpeg: self.settings.export_camera_jpeg,
            resize: self.settings.export_resize,
            enlarges: self.settings.export_enlarges,
            output_sharpening: self.settings.output_sharpening(),
            overwrite_policy: self.settings.export_overwrite_policy,
            watermark: self.export_watermark(),
            metadata: self.settings.export_metadata.clone(),
        };
        let count = items.len();
        let format = run.format;
        let mut batch = ExportBatch::new(items, run);
        if let Some(session) = &self.session
            && let Err(e) = batch.use_session(self.catalog.as_ref(), session)
        {
            self.show_message_error(MessageId::ErrorExportFailed, &e);
            return;
        }

        let progress = Arc::new(ExportProgress::default());
        self.export_state.running = Some(Arc::clone(&progress));
        let args = MessageArgs::new().with("count", count);
        self.show_message(MessageId::ExportStatusExporting, &args);
        let catalog = self.catalog.as_ref().map(|c| c.path().to_path_buf());
        let renderer = Arc::clone(&self.renderer);
        let work = move || {
            let catalog = catalog.map(|path| Catalog::open(&path)).transpose()?;
            // Counted here, on the export thread, so that the report can
            // always say how many photos had Content Credentials that the
            // files do not keep, also when the check of the Export tab did
            // not run or the queue changed meanwhile.
            let credentials_lost = count_credentials_lost(&paths, format);
            let report = batch.run(catalog.as_ref(), &renderer, &progress);
            Ok((report, credentials_lost))
        };
        self.tasks.run(ctx, work, TaskResult::Exported);
    }

    /// Where the next export saves its files.
    pub(crate) fn export_files(&self) -> ExportFiles {
        let files = self.export_state.files.clone();
        files.unwrap_or_else(|| self.settings.export_files())
    }

    /// Choose where files are saved: for photos of a project with a folder on disk only this time,
    /// and for others also the next time.
    pub(crate) fn set_export_files(&mut self, files: ExportFiles) {
        let state = &mut self.export_state;
        if let Some(chosen) = &mut state.files {
            state.is_changed |= *chosen != files;
            *chosen = files;
        } else {
            self.settings.export_destination = files.destination;
            self.settings.export_folder = files.folder;
        }
    }

    /// Whether what [`Self::set_export_files`] stores is only for this export.
    pub(crate) fn has_files_of_project(&self) -> bool {
        self.export_state.files.is_some()
    }

    /// Do something with the choices that are remembered, whatever the queue uses.
    pub(crate) fn with_remembered_files(&mut self, work: impl FnOnce(&mut Self)) {
        let files = self.export_state.files.take();
        work(self);
        self.export_state.files = files;
    }

    /// What a project suggests for its exports. The structure of the library is kept if the user
    /// always wants that.
    pub(crate) fn project_export_files(&self, project: FolderId) -> Option<ExportFiles> {
        let catalog = self.catalog.as_ref()?;
        let place = self.library.library.project_place(catalog, Some(project));
        let place = place.unwrap_or_else(|error| {
            tracing::warn!(%error, "Failed to read the folder on disk of a project");
            None
        })?;
        let destination = match self.settings.export_destination {
            ExportDestination::Originals => ExportDestination::Folder,
            other => other,
        };
        Some(ExportFiles {
            destination,
            folder: Some(place.exports()),
        })
    }

    pub(crate) fn finish_export(&mut self, result: Result<(BatchExportReport, usize), TaskError>) {
        let error = result.as_ref().err().map(ToString::to_string);
        self.export_state.finish(error.as_deref());
        match result {
            Ok((report, credentials_lost)) => {
                let (id, args) = summary(&report, credentials_lost);
                self.show_message(id, &args.as_args());
            }
            Err(e) => self.show_task_error(MessageId::ErrorExportFailed, e.as_ref()),
        }
    }

    /// Render the progress in the status bar, which is visible in all modules.
    pub(crate) fn ui_export_status(&mut self, ui: &mut egui::Ui) {
        self.export_state.read_changes();
        let Some(progress) = &self.export_state.running else {
            return self.ui_left_over(ui);
        };
        if progress.is_cancelled() {
            ui.label(self.localization.text(MessageId::ExportStopping));
        } else if ui
            .small_button(self.localization.text(MessageId::ExportStop))
            .clicked()
        {
            progress.cancel();
        }
        let (bar, text) = progress_bar(progress, &self.localization);
        ui.add(bar.desired_width(160.0));
        ui.label(text);
        ui.ctx().request_repaint_after(Duration::from_millis(200));
    }

    /// Offer to continue the export of the last time. From right to left.
    fn ui_left_over(&mut self, ui: &mut egui::Ui) {
        if !self.export_state.is_left_over {
            return;
        }
        // The check runs here too, because the Export tab may never have
        // been shown since the queue was restored, and the export starts
        // from this bar in every module.
        self.ensure_credentials_check(ui.ctx());
        let state = &self.export_state;
        let count = state.queue.len();
        let can_continue =
            state.is_rest() && self.export_files().is_complete() && self.credentials_check_final();
        let can_continue = can_continue && !self.is_copying_logo(WatermarkOwner::Settings);
        if ui
            .small_button(self.localization.text(MessageId::ExportShow))
            .clicked()
        {
            self.set_module(Module::Export);
        }
        if can_continue
            && ui
                .small_button(self.localization.text(MessageId::ExportContinue))
                .on_hover_text(self.localization.text(MessageId::ExportContinueHint))
                .clicked()
        {
            self.run_export(ui.ctx(), true);
        }
        let args = MessageArgs::new().with("count", count);
        ui.label(
            self.localization
                .format(MessageId::ExportLeftToExport, &args),
        );
    }

    /// Read the photos that were left over when the app closed. Needs the catalog.
    pub(crate) fn load_export_queue(&mut self, file: PathBuf) {
        // It is read once. Restoring a backup clears it.
        if self.export_state.file.is_none()
            && let Some(catalog) = &self.catalog
        {
            self.export_state.load(file, |id| catalog.image(id).ok());
        }
    }

    /// Write the queue after changes, so that it is not lost if the app crashes.
    pub(crate) fn save_export_queue(&mut self, ctx: &egui::Context) {
        let now = ctx.input(|i| i.time);
        let state = &mut self.export_state;
        let is_too_soon = state.is_running() && now < state.saved_at + 1.0;
        if !state.is_changed || is_too_soon {
            return;
        }
        state.saved_at = now;
        if let Err(e) = state.save() {
            self.show_message_error(MessageId::ErrorExportQueueSave, &e);
        }
    }

    /// Write the queue before the app ends at once. A photo that is running is exported again.
    pub(crate) fn save_last_export_queue(&mut self) {
        self.export_state.read_changes();
        if let Err(e) = self.export_state.save() {
            error!(error = %e, "Failed to keep the export queue");
        }
    }

    /// Stop a running export and wait for the current photo. Its state would be unknown
    /// otherwise.
    pub(crate) fn end_export(&mut self) {
        if let Some(progress) = &self.export_state.running {
            progress.cancel();
            // The task has another one until it ends, no matter how.
            while Arc::strong_count(progress) > 1 {
                std::thread::sleep(Duration::from_millis(20));
            }
        }
        self.save_last_export_queue();
    }

    /// Render the progress instead of the export button.
    pub(crate) fn ui_running_export(&mut self, ui: &mut egui::Ui) {
        let Some(progress) = &self.export_state.running else {
            return;
        };
        let (bar, text) = progress_bar(progress, &self.localization);
        ui.label(text);
        ui.add(bar.desired_height(6.0));
        ui.add_space(4.0);
        if progress.is_cancelled() {
            ui.weak(
                self.localization
                    .text(MessageId::ExportStoppingAfterCurrent),
            );
        } else if ui
            .button(self.localization.text(MessageId::DialogCancel))
            .on_hover_text(self.localization.text(MessageId::ExportCancelHint))
            .clicked()
        {
            progress.cancel();
        }
    }

    /// List the photos without a file, and offer to export them again.
    pub(crate) fn ui_export_problems(&mut self, ui: &mut egui::Ui, is_ready: bool) {
        // Another export starts only once the check for the current queue
        // and format is final, so that the warning above the export button
        // was shown. The Export tab starts the check before this is drawn.
        let is_ready = is_ready && self.credentials_check_final();
        let queue = &self.export_state.queue;
        let count = queue.iter().filter(|photo| photo.needs_retry()).count();
        if count == 0 {
            return;
        }
        let mut failed = Vec::new();
        for photo in queue {
            if let Some(PhotoExport::Failed(reason)) = &photo.state {
                let label = photo.display_label(&self.localization);
                failed.push((label, reason));
            }
        }
        let localization = &self.localization;
        let text = if failed.len() == count {
            let args = MessageArgs::new().with("count", count);
            localization.format(MessageId::ExportRetryFailed, &args)
        } else {
            let args = MessageArgs::new().with("count", count);
            localization.format(MessageId::ExportRetryRemaining, &args)
        };
        ui.add_space(4.0);
        let is_clicked = ui
            .add_enabled(is_ready, egui::Button::new(text))
            .on_hover_text(localization.text(MessageId::ExportRetryHint))
            .clicked();
        if !failed.is_empty() {
            ui.add_space(8.0);
            ui.strong(localization.text(MessageId::ExportStateFailed));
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
    use lumenark_core::ImageFormat;
    use lumenark_services::Library;

    use super::*;

    fn targets(library: &Library) -> ExportTargets<'_> {
        let (destination, format) = (ExportDestination::Folder, ImageFormat::Jpeg);
        ExportTargets::new(library, None, destination, "".as_ref(), None, format)
    }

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
        let library = Library::default();
        let names = |items: Vec<ExportItem>| -> Vec<String> {
            items.into_iter().map(|item| item.name).collect()
        };
        assert_eq!(
            names(state.start(false, targets(&library))),
            ["a", "a_1", "a_2"]
        );

        // The first photo is finished, the second failed, and the third was not started.
        state.queue[0].state = Some(PhotoExport::Written("a.jpg".into()));
        state.queue[1].state = Some(PhotoExport::Failed("Disk full".into()));
        state.queue.remove(0);
        assert_eq!(names(state.start(true, targets(&library))), ["a_1", "a_2"]);
        // "a" is taken, even though its photo is not in the queue any more.
        assert_eq!(names(state.start(false, targets(&library))), ["a_1", "a_2"]);
        state.queue[0].state = Some(PhotoExport::Written("a_1.jpg".into()));
        assert_eq!(names(state.start(false, targets(&library))), ["a", "a_1"]);
    }

    #[test]
    fn test_retry_in_another_folder_replaces_no_finished_photo() {
        // They were exported to different folders at first, so they had the same name.
        let mut state = state(&[
            Some(PhotoExport::Written("a.jpg".into())),
            Some(PhotoExport::Failed("Disk full".into())),
        ]);
        for photo in &mut state.queue {
            photo.name = Some("a".into());
        }
        let library = Library::default();
        let items = state.start(true, targets(&library));
        assert_eq!((items.len(), items[0].name.as_str()), (1, "a_1"));
    }

    #[test]
    fn test_add_photos() {
        let photo = |id| QueuedPhoto {
            filename: "a.jpg".into(),
            ..QueuedPhoto::unknown(id)
        };
        let ids = [0; 3].map(|_| ImageId::new());
        let [first, second] = [Some(FolderId(1)), Some(FolderId(2))];
        let origin = |project| QueueOrigin {
            project,
            place: project,
            files: None,
        };
        let library = Library::default();
        let mut state = ExportState::default();
        assert!(state.is_done());
        assert!(state.add(photo(ids[0]), origin(first)));
        assert!(state.add(photo(ids[1]), origin(second)));
        assert!(!state.add(photo(ids[0]), origin(first)));
        assert_eq!((state.queue.len(), state.project), (2, first));
        assert!(!state.is_done());

        // Another photo is added while they are exported.
        assert_eq!(state.start(false, targets(&library)).len(), 2);
        state.running = Some(Arc::default());
        state.queue[0].state = Some(PhotoExport::Written("a.jpg".into()));
        assert!(!state.add(photo(ids[1]), origin(first)));
        assert!(state.add(photo(ids[2]), origin(first)));
        assert_eq!(state.queue.len(), 3);
        state.queue[1].state = Some(PhotoExport::Written("a_1.jpg".into()));
        state.finish(None);

        // Only this one is exported next, and it replaces no file.
        let items = state.start(false, targets(&library));
        assert_eq!((items.len(), items[0].id), (1, ids[2]));
        assert_eq!(items[0].name, "a_2");

        // The queue counts as empty once the user saw the result.
        state.queue[0].state = Some(PhotoExport::Written("a_2.jpg".into()));
        assert!(!state.is_done());
        state.show();
        assert!(state.is_done());
        assert!(state.add(photo(ids[2]), origin(second)));
        assert_eq!((state.queue.len(), state.project), (1, second));
        assert!(state.queue[0].state.is_none());
    }

    #[test]
    fn test_queue_survives_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("queue.json");
        let image =
            |name: &str| ImageRef::new(name.into(), 60, 40, ImageFormat::Jpeg, String::new());
        let images: Vec<_> = ["1/a.jpg", "2/a.jpg", "3/a.jpg", "4/a.jpg", "5/a.jpg"]
            .map(image)
            .into();
        let find = |id| images.iter().find(|image| image.id == id).cloned();

        let library = Library::default();
        let mut state = ExportState::default();
        state.load(path.clone(), find);
        assert!(!state.is_left_over);
        let project = Some(FolderId(2));
        let place = Some(FolderId(3));
        let files = Some(ExportFiles {
            destination: ExportDestination::Folder,
            folder: Some("/smith/Exports".into()),
        });
        state.set_queue(
            images.iter().map(QueuedPhoto::new).collect(),
            QueueOrigin {
                project,
                place,
                files: files.clone(),
            },
        );
        state.save().unwrap();

        // It was not started.
        let mut state = ExportState::default();
        state.load(path.clone(), find);
        assert!(state.is_left_over && !state.is_rest());
        assert_eq!((state.queue.len(), state.project), (5, project));
        assert_eq!((state.place, &state.files), (place, &files));
        // Another folder of the project counts as long as no file was written.
        state.change_files(FolderId(9), None);
        assert_eq!(state.files, files);

        assert_eq!(state.start(false, targets(&library)).len(), 5);
        let failed = PhotoExport::Failed("Disk full".into());
        state.queue[0].state = Some(PhotoExport::Written("a.jpg".into()));
        state.queue[1].state = Some(failed.clone());
        state.queue[2].state = Some(PhotoExport::Running);
        state.save().unwrap();

        // The last photo was removed from the library in the meantime.
        let find = |id| find(id).filter(|image| image.id != images[4].id);
        let mut state = ExportState::default();
        state.load(path, find);
        let states: Vec<_> = state
            .queue
            .iter()
            .map(|photo| photo.state.clone())
            .collect();
        let waiting = Some(PhotoExport::Waiting);
        assert_eq!(states, [Some(failed), waiting.clone(), waiting]);
        let names: Vec<_> = state
            .start(false, targets(&library))
            .into_iter()
            .map(|item| item.name)
            .collect();
        assert_eq!(names, ["a_1", "a_2", "a_3"]);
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
        let localization = Localizer::bootstrap();
        let text = |report: &BatchExportReport, credentials_lost: usize| {
            let (id, args) = summary(report, credentials_lost);
            localization.format(id, &args.as_args())
        };
        let mut report = BatchExportReport {
            written: vec!["a.jpg".into()],
            ..Default::default()
        };
        assert_eq!(text(&report, 0), "Exported: a.jpg");
        // A single exported file whose credentials were not kept says so
        // instead of naming the file.
        assert_eq!(
            text(&report, 1),
            "Export finished: 1 exported, Content Credentials not kept (1)"
        );
        report.failed = vec!["Disk full".into()];
        assert_eq!(text(&report, 0), "Export finished: 1 exported, 1 failed");
        report.remaining = 3;
        let expected = "Export stopped: 1 exported, 1 failed, 3 not exported";
        assert_eq!(text(&report, 0), expected);
    }

    #[test]
    fn test_dng_exports_keep_credentials() {
        // DNG exports are unchanged copies; every other format re-encodes.
        assert!(export_keeps_credentials(ImageFormat::Dng));
        for format in [
            ImageFormat::Jpeg,
            ImageFormat::Png,
            ImageFormat::Tiff,
            ImageFormat::Webp,
            ImageFormat::Avif,
        ] {
            assert!(!export_keeps_credentials(format), "{format:?}");
        }
        // A file that can be opened but not parsed counts as having
        // credentials, so that the warning errs toward saying too much.
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("plain.jpg");
        std::fs::write(&path, b"no photo").expect("test file");
        let paths = vec![path];
        assert_eq!(count_credentials_lost(&paths, ImageFormat::Jpeg), 1);
        // The DNG exemption wins even over a positive count.
        assert_eq!(count_credentials_lost(&paths, ImageFormat::Dng), 0);
    }

    #[test]
    fn test_credentials_lost_warning_plural() {
        let localization = Localizer::bootstrap();
        let text = |count: usize| {
            let args = MessageArgs::new().with("count", count);
            localization.format(MessageId::ExportCredentialsLost, &args)
        };
        assert_eq!(
            text(1),
            "This export does not keep the Content Credentials of one photo"
        );
        assert_eq!(
            text(3),
            "This export does not keep the Content Credentials of 3 photos"
        );
    }

    #[test]
    fn test_folder_of_the_project_changes_before_the_export() {
        let files = |folder: &str| {
            Some(ExportFiles {
                destination: ExportDestination::Folder,
                folder: Some(folder.into()),
            })
        };
        let mut state = state(&[None, None]);
        state.project = Some(FolderId(1));
        state.files = files("/old");
        state.change_files(FolderId(1), files("/new"));
        assert_eq!(state.files, files("/new"));

        // The other files are next to those that exist.
        state.queue[0].state = Some(PhotoExport::Written("a.jpg".into()));
        state.change_files(FolderId(1), None);
        assert_eq!(state.files, files("/new"));

        // The next photos have nothing to do with it.
        state.clear();
        assert_eq!(state.files, None);
    }
}
