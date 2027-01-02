//! Sends and receives the files of shared projects.
//!
//! This has a thread of its own, so that changes do not wait for large files. It does one file
//! after another. The Hub says when a file is ready or somebody needs one, but nothing to the
//! other computers of the same person. So this also asks regularly.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use chrono::Utc;
use image::RgbaImage;
use lumenark_catalog::{Catalog, ReceivedChanges, SentFileRequest, SharedPhotoFile, SharedProject};
use lumenark_core::{
    ColorSpace, CustomMetadataSelection, ExportMetadata, ImageFormat, ImageId, MemberRights,
    MetadataChoice, MetadataParts, ResizeTarget, SharedFileKind,
};
use lumenark_hub::{HubClient, HubError, MAX_FILE_BYTES, MAX_PREVIEW_BYTES, OpenFileRequest};
use lumenark_image::{BitDepth, EncodeOptions, OutputColor, Renderer, decode_image};
use tokio::runtime::Handle;
use tokio::sync::mpsc::UnboundedReceiver;
use tokio_util::sync::CancellationToken;
use tracing::{debug, info, warn};
use uuid::Uuid;

use super::project_watch::{Output, Pause, SyncReport, Times};
use super::sync::SyncError;
use crate::error::ServiceError;
use crate::export::{ExportDestination, ExportRun, OverwritePolicy};

/// Long edge of previews in pixels.
const PREVIEW_SIZE: u32 = 2560;
/// Files to ask for at the same time in a project. The Hub has to store them.
pub(super) const MAX_REQUESTS: usize = 32;
/// Ask for other files first if nobody has sent one for this long. Maybe nobody has it.
const PATIENCE: chrono::Duration = chrono::Duration::hours(1);

/// What the thread for changes tells this one.
pub(super) enum FileMessage {
    /// Something could be new.
    Look,
    /// Changes were exchanged, so others could need something soon.
    Synced,
    /// The file for a request can be downloaded.
    Ready(Uuid),
    /// The connection works again, so messages could be missing.
    Online,
}

/// Where the preview of a photo is, if there is one. `files` is for all shared projects.
pub fn preview_path(files: &Path, project: Uuid, record: Uuid) -> PathBuf {
    let folder = files.join(project.to_string()).join("previews");
    folder.join(format!("{record}.jpg"))
}

/// Read a preview, with the longer side reduced to `long_edge` if there is one.
pub fn load_preview(path: &Path, long_edge: Option<u32>) -> Result<RgbaImage, ServiceError> {
    let picture = decode_image(path)?.image;
    let (width, height) = picture.dimensions();
    let scale = long_edge.map_or(1.0, |edge| f64::from(edge) / f64::from(width.max(height)));
    if scale >= 1.0 {
        return Ok(picture.to_rgba8());
    }
    let scaled = |length: u32| ((f64::from(length) * scale).round() as u32).max(1);
    Ok(picture.reduced_to(scaled(width), scaled(height)).to_rgba8())
}

/// A file that this computer can send.
struct Upload {
    project: Uuid,
    request: OpenFileRequest,
    photo: SharedPhotoFile,
}

pub(super) struct FileWorker {
    pub server: String,
    pub files: PathBuf,
    pub renderer: Arc<Renderer>,
    pub runtime: Handle,
    pub cancel: CancellationToken,
    pub times: Times,
    pub output: Output,
    pub client: HubClient,
    pub state: FileState,
}

/// What the worker knows only while it runs.
#[derive(Default)]
pub(super) struct FileState {
    /// Requests of this computer whose file could be there.
    to_fetch: VecDeque<Uuid>,
    /// When those were checked that the Hub said nothing about.
    checked: Option<Instant>,
    /// When the Hub was asked what others need.
    looked: Option<Instant>,
    /// When to do that again, if it is sooner than usual.
    look_at: Option<Instant>,
    /// When this computer last sent a file. Others then ask for the next ones.
    sent: Option<Instant>,
    uploads: Vec<Upload>,
    /// Several computers can have a file. They wait for different times, so that one sends it.
    upload_at: Option<Instant>,
    /// Requests that this computer cannot answer.
    skipped: HashSet<Uuid>,
    /// Files to ask for again later.
    later: HashMap<(Uuid, SharedFileKind), Instant>,
    pause: Pause,
}

impl FileWorker {
    pub fn run(mut self, catalog: &Catalog, mut messages: UnboundedReceiver<FileMessage>) {
        while self.wait(&mut messages) {
            if self.state.pause.is_active() {
                continue;
            }
            loop {
                while let Ok(message) = messages.try_recv() {
                    self.handle(&message);
                }
                match self.step(catalog) {
                    Ok(true) => self.state.pause = Pause::default(),
                    Ok(false) => break,
                    // The other thread notices a wrong key as well, and says so.
                    Err(SyncError::Cancelled | SyncError::Hub(HubError::KeyRefused)) => return,
                    Err(SyncError::Hub(e)) => {
                        debug!(error = %e, "Cannot transfer files of shared projects");
                        self.state.pause.extend(&self.times, &e);
                        break;
                    }
                    // Probably something else is using the catalog.
                    Err(SyncError::Catalog(e)) => {
                        debug!(error = %e, "Cannot read shared photos");
                        break;
                    }
                }
            }
        }
    }

    /// Wait for a message or a while. `false` at the end.
    fn wait(&mut self, messages: &mut UnboundedReceiver<FileMessage>) -> bool {
        let message = self.runtime.block_on(async {
            tokio::select! {
                () = self.cancel.cancelled() => Err(()),
                () = tokio::time::sleep(self.times.tick) => Ok(None),
                message = messages.recv() => message.map(Some).ok_or(()),
            }
        });
        if let Ok(Some(message)) = &message {
            self.handle(message);
        }
        message.is_ok()
    }

    fn handle(&mut self, message: &FileMessage) {
        match message {
            FileMessage::Look => self.state.looked = None,
            FileMessage::Synced => {
                self.state.look_at = Some(Instant::now() + self.times.files_after_sync);
            }
            FileMessage::Ready(id) => self.state.to_fetch.push_front(*id),
            FileMessage::Online => {
                self.state.looked = None;
                self.state.checked = None;
                self.state.pause = Pause::default();
            }
        }
    }

    /// Do one thing. Returns whether there could be more.
    fn step(&mut self, catalog: &Catalog) -> Result<bool, SyncError> {
        if self.cancel.is_cancelled() {
            return Err(SyncError::Cancelled);
        }
        if let Some(id) = self.state.to_fetch.pop_front() {
            if let Some(request) = catalog.sent_file_request(id)? {
                self.fetch(catalog, &request)?;
            }
            return Ok(true);
        }
        let is_older = |time: Option<Instant>, than| time.is_none_or(|t| t.elapsed() >= than);
        if is_older(self.state.checked, self.times.thorough) {
            for project in self.projects(catalog)? {
                let sent = catalog.sent_file_requests(project.id)?;
                self.state.to_fetch.extend(sent.iter().map(|r| r.id));
            }
            self.state.checked = Some(Instant::now());
            return Ok(true);
        }
        let is_time = self.state.look_at.take_if(|at| Instant::now() >= *at);
        let pause = if self.is_sending() {
            self.times.tick
        } else {
            self.times.files
        };
        if is_time.is_some() || is_older(self.state.looked, pause) {
            let projects = self.projects(catalog)?;
            for project in &projects {
                self.ask_for_files(catalog, project)?;
            }
            self.find_uploads(catalog, &projects)?;
            self.state.looked = Some(Instant::now());
        }
        if self.state.uploads.is_empty() {
            return Ok(false);
        }
        if self.state.upload_at.is_some_and(|at| Instant::now() < at) {
            return Ok(false);
        }
        if is_older(self.state.looked, self.times.tick) {
            // Another computer could have sent some of them.
            let projects = self.projects(catalog)?;
            self.find_uploads(catalog, &projects)?;
            self.state.looked = Some(Instant::now());
        }
        // Previews are small, and what everybody sees first.
        let is_preview = |upload: &Upload| upload.request.kind == SharedFileKind::Preview;
        let (previews, originals): (Vec<_>, Vec<_>) =
            (0..self.state.uploads.len()).partition(|i| is_preview(&self.state.uploads[*i]));
        let choices = if previews.is_empty() {
            originals
        } else {
            previews
        };
        if choices.is_empty() {
            return Ok(true);
        }
        // Not the same one as another computer.
        let chosen = choices[random_below(choices.len() as u64) as usize];
        let upload = self.state.uploads.swap_remove(chosen);
        self.send(catalog, &upload)?;
        Ok(true)
    }

    /// Whether this computer is probably in the middle of sending many files.
    fn is_sending(&self) -> bool {
        let sent = self.state.sent;
        sent.is_some_and(|time| time.elapsed() < self.times.files)
    }

    fn projects(&self, catalog: &Catalog) -> Result<Vec<SharedProject>, SyncError> {
        let mut projects = catalog.shared_projects()?;
        projects.retain(|project| project.server == self.server && !project.has_ended);
        Ok(projects)
    }

    fn ask<T>(
        &self,
        request: impl Future<Output = Result<T, HubError>>,
    ) -> Result<Result<T, HubError>, SyncError> {
        self.runtime
            .block_on(self.cancel.run_until_cancelled(request))
            .ok_or(SyncError::Cancelled)
    }

    /// Ask the others for files that are not here, and take back what is not needed any more.
    fn ask_for_files(
        &mut self,
        catalog: &Catalog,
        project: &SharedProject,
    ) -> Result<(), SyncError> {
        let mut sent = Vec::new();
        for request in catalog.sent_file_requests(project.id)? {
            if catalog.is_file_needed(&request)? {
                sent.push(request);
            } else {
                self.take_back(catalog, &request)?;
            }
        }
        let now = Instant::now();
        self.state.later.retain(|_, time| now < *time);
        let mut needed = catalog.files_to_ask_for(project.id)?;
        needed.retain(|file| !self.state.later.contains_key(file));
        let mut free = MAX_REQUESTS.saturating_sub(sent.len());
        if needed.len() > free {
            let old = sent.iter().filter(|r| Utc::now() - r.asked_at > PATIENCE);
            for request in old {
                self.take_back(catalog, request)?;
                let again = now + PATIENCE.to_std().unwrap_or_default();
                self.state
                    .later
                    .insert((request.record, request.kind), again);
                free += 1;
            }
        }
        for (record, kind) in needed.into_iter().take(free) {
            match self.ask(self.client.request_file(project.id, record, kind))? {
                Ok(id) => catalog.add_file_request(id, project.id, record, kind)?,
                Err(e) if is_about_one(&e) => {
                    debug!(error = %e, project = %project.id, "Cannot ask for files");
                    return Ok(());
                }
                Err(e) => return Err(e.into()),
            }
        }
        Ok(())
    }

    fn take_back(&self, catalog: &Catalog, request: &SentFileRequest) -> Result<(), SyncError> {
        match self.ask(self.client.cancel_file_request(request.id))? {
            Err(e) if !is_about_one(&e) => Err(e.into()),
            _ => Ok(catalog.forget_file_request(request.id)?),
        }
    }

    /// Find out what others need of what this computer has.
    fn find_uploads(
        &mut self,
        catalog: &Catalog,
        projects: &[SharedProject],
    ) -> Result<(), SyncError> {
        let mut uploads = Vec::new();
        for project in projects {
            if !matches!(project.rights, MemberRights::Owner | MemberRights::Edit) {
                continue;
            }
            let requests = self.client.file_requests(project.id, project.cursor);
            let requests = match self.ask(requests)? {
                Ok(requests) => requests,
                Err(e) if is_about_one(&e) => continue,
                Err(e) => return Err(e.into()),
            };
            for request in requests.open {
                let is_allowed = match request.kind {
                    SharedFileKind::Original => project.has_originals,
                    // It would show old edits otherwise.
                    SharedFileKind::Preview => !requests.has_changes,
                };
                if !is_allowed || self.state.skipped.contains(&request.id) {
                    continue;
                }
                let Some(photo) = catalog.shared_photo_file(project.id, request.record)? else {
                    continue;
                };
                let can_send = match request.kind {
                    SharedFileKind::Original => true,
                    SharedFileKind::Preview => {
                        photo.has_agreed_edits && !photo.image.format.is_video()
                    }
                };
                // The drive could be connected later.
                if can_send && photo.image.path.is_file() {
                    uploads.push(Upload {
                        project: project.id,
                        request,
                        photo,
                    });
                }
            }
        }
        if self.state.uploads.is_empty() && !uploads.is_empty() && !self.is_sending() {
            let wait = random_below(self.times.upload_wait.as_millis() as u64 + 1);
            self.state.upload_at = Some(Instant::now() + Duration::from_millis(wait));
        }
        self.state.uploads = uploads;
        Ok(())
    }

    fn send(&mut self, catalog: &Catalog, upload: &Upload) -> Result<(), SyncError> {
        let image = &upload.photo.image;
        let id = upload.request.id;
        let file = match upload.request.kind {
            SharedFileKind::Original => read_original(&image.path, &image.file_hash),
            SharedFileKind::Preview => self.render_preview(catalog, image.id),
        };
        let bytes = match file {
            Ok(Some(bytes)) => bytes,
            Ok(None) => {
                self.refuse_large(upload);
                return Ok(());
            }
            Err(ServiceError::Cancelled) => return Err(SyncError::Cancelled),
            Err(e) => {
                warn!(error = %e, path = %image.path.display(), "Cannot send the file of a shared photo");
                self.state.skipped.insert(id);
                return Ok(());
            }
        };
        match self.ask(self.client.send_file(id, bytes))? {
            Ok(()) => {
                info!(path = %image.path.display(), "Sent the file of a shared photo");
                self.state.sent = Some(Instant::now());
            }
            Err(HubError::TooLarge) => self.refuse_large(upload),
            Err(e) if is_about_one(&e) => {
                debug!(error = %e, "The file of a shared photo was not accepted");
                self.state.skipped.insert(id);
            }
            Err(e) => return Err(e.into()),
        }
        Ok(())
    }

    fn refuse_large(&mut self, upload: &Upload) {
        self.state.skipped.insert(upload.request.id);
        self.output.change_status(|status| {
            let photos = status.too_large.entry(upload.project).or_default();
            photos.insert(upload.photo.image.id);
        });
    }

    /// The photo with its edits as they are now.
    fn render_preview(
        &self,
        catalog: &Catalog,
        photo: ImageId,
    ) -> Result<Option<Vec<u8>>, ServiceError> {
        let run = ExportRun {
            destination: ExportDestination::Folder,
            folder: PathBuf::new(),
            overwrite_policy: OverwritePolicy::Error,
            options: EncodeOptions {
                color: OutputColor::Standard(ColorSpace::Srgb),
                jpeg_quality: 85,
                is_lossless: false,
                bit_depth: BitDepth::Eight,
                is_hdr: false,
            },
            format: ImageFormat::Jpeg,
            uses_camera_jpeg: false,
            resize: Some(ResizeTarget::LongEdge(PREVIEW_SIZE)),
            enlarges: false,
            output_sharpening: None,
            watermark: None,
            // The others get it with the changes.
            metadata: ExportMetadata {
                choice: MetadataChoice::None,
                custom: MetadataParts::NONE,
                custom_fields: CustomMetadataSelection {
                    include: false,
                    ..CustomMetadataSelection::default()
                },
            },
        };
        let goes_on = || !self.cancel.is_cancelled();
        let (picture, _) = run.picture(catalog, &self.renderer, photo, &goes_on)?;
        Ok(Some(picture.bytes))
    }

    /// Download a file if it is ready.
    fn fetch(&mut self, catalog: &Catalog, request: &SentFileRequest) -> Result<(), SyncError> {
        let result = self.download(catalog, request);
        let images = match result {
            Ok(images) => images,
            Err(SyncError::Hub(HubError::NotReady)) => return Ok(()),
            Err(SyncError::Hub(e)) if matches!(e, HubError::Local(_)) || is_about_one(&e) => {
                // The Hub has no copy any more, so it has to be sent again.
                warn!(error = %e, record = %request.record, "A file of a shared photo is not usable");
                catalog.forget_file_request(request.id)?;
                let again = Instant::now() + self.times.ask_again;
                (self.state.later).insert((request.record, request.kind), again);
                if let HubError::Local(problem) = e {
                    let problem = Some(problem);
                    self.output
                        .change_status(|status| status.file_problem = problem);
                }
                return Ok(());
            }
            Err(e) => {
                self.state.to_fetch.push_back(request.id);
                return Err(e);
            }
        };
        self.output
            .change_status(|status| status.file_problem = None);
        self.state.looked = None;
        self.output.report(SyncReport {
            project: request.project,
            changes: ReceivedChanges {
                images: images.iter().map(|image| image.0).collect(),
                has_folders: false,
            },
            has_ended: false,
            deleted: Vec::new(),
            is_files: true,
        });
        Ok(())
    }

    fn download(
        &self,
        catalog: &Catalog,
        request: &SentFileRequest,
    ) -> Result<Vec<ImageId>, SyncError> {
        let preview = preview_path(&self.files, request.project, request.record);
        let local = |e: std::io::Error| HubError::Local(format!("Cannot store a file: {e}"));
        let folder = preview.parent().unwrap_or(&self.files);
        std::fs::create_dir_all(folder).map_err(local)?;
        // In the same folder tree, so that moving it does not copy it.
        let mut file = tempfile::NamedTempFile::new_in(folder).map_err(local)?;
        let limit = match request.kind {
            SharedFileKind::Original => MAX_FILE_BYTES,
            SharedFileKind::Preview => MAX_PREVIEW_BYTES,
        };
        self.ask(self.client.receive_file(request.id, limit, &mut file))??;
        let damaged = || HubError::Refused("Its content is not the expected one".into());
        match request.kind {
            SharedFileKind::Preview => {
                if !is_preview(file.path()) {
                    return Err(damaged().into());
                }
                file.persist(&preview).map_err(|e| local(e.error))?;
                Ok(catalog.finish_preview(request)?.into_iter().collect())
            }
            SharedFileKind::Original => {
                let hash = lumenark_core::compute_file_hash(file.path()).map_err(local)?;
                let Some(photo) = catalog.awaited_file(request)? else {
                    // It was removed meanwhile.
                    catalog.forget_file_request(request.id)?;
                    return Ok(Vec::new());
                };
                if hash != photo.file_hash {
                    return Err(damaged().into());
                }
                if let Some(folder) = photo.path.parent() {
                    std::fs::create_dir_all(folder).map_err(local)?;
                }
                if let Err(e) = file.persist_noclobber(&photo.path) {
                    // From an attempt that was interrupted. Other files are never replaced.
                    let existing = lumenark_core::compute_file_hash(&photo.path);
                    if existing.ok().as_ref() != Some(&hash) {
                        return Err(local(e.error).into());
                    }
                }
                let images = catalog.finish_original(request)?;
                // The original shows more.
                let _ = std::fs::remove_file(&preview);
                Ok(images)
            }
        }
    }
}

/// Whether only one request or project has the problem, and not the connection.
fn is_about_one(e: &HubError) -> bool {
    matches!(
        e,
        HubError::NotFound
            | HubError::AccessEnded
            | HubError::NotAllowed
            | HubError::Refused(_)
            | HubError::TooLarge
    )
}

/// `None` if it is too large. Fails if it is not the file that everybody knows.
fn read_original(path: &Path, hash: &str) -> Result<Option<Vec<u8>>, ServiceError> {
    if std::fs::metadata(path)?.len() > MAX_FILE_BYTES {
        return Ok(None);
    }
    let bytes = std::fs::read(path)?;
    if blake3::hash(&bytes).to_hex().as_str() != hash {
        let text = "The file was changed after it was added to the library";
        return Err(std::io::Error::other(text).into());
    }
    Ok(Some(bytes))
}

/// Whether a file that somebody else sent can be shown as a preview.
fn is_preview(path: &Path) -> bool {
    let reader = image::ImageReader::open(path).and_then(|reader| reader.with_guessed_format());
    let Ok(reader) = reader else {
        return false;
    };
    reader.format() == Some(image::ImageFormat::Jpeg)
        && (reader.into_dimensions())
            .is_ok_and(|(width, height)| width.max(height) <= PREVIEW_SIZE && width.min(height) > 0)
}

/// A random number below `end`, or 0 if there is none.
fn random_below(end: u64) -> u64 {
    let mut bytes = [0; 8];
    // Without random numbers, computers only do some work twice.
    let _ = getrandom::fill(&mut bytes);
    u64::from_le_bytes(bytes) % end.max(1)
}
