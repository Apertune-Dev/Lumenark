//! Keeps shared projects in sync while the app is open.
//!
//! A thread looks for changes in the catalog, which the app or the MCP server made, and the Hub
//! says when others changed something. Both only start a sync, so nothing is lost if one of them
//! is missed.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use lumenark_catalog::{
    Catalog, CatalogError, ReceiveOptions, ReceivedChanges, SharedProject, SharedSettings,
};
use lumenark_core::ImageId;
use lumenark_hub::{HubClient, HubError, HubEvent, HubProject};
use lumenark_image::Renderer;
use tokio::runtime::Handle;
use tokio::sync::mpsc::{UnboundedReceiver, UnboundedSender, unbounded_channel};
use tokio_util::sync::CancellationToken;
use tracing::{debug, warn};
use uuid::Uuid;

use super::MAX_BUSY;
use super::connection::HubConnection;
use super::received_files::{DeletedPhotos, delete_received};
use super::shared_files::{FileMessage, FileState, FileWorker};
use super::sync::{HubExchange, SyncError, sync_project};
use crate::error::ServiceError;
use crate::library::{SystemTrash, TrashMover, TrashProblem};

/// How the thread waits. Tests are faster.
#[derive(Clone, Copy)]
pub(super) struct Times {
    /// How often to look for changes in the catalog. They are sent when there was no other one for
    /// this long.
    pub tick: Duration,
    /// Send changes after this time even if there are always new ones.
    longest_wait: Duration,
    /// Longest break after sending. It is longer the longer sending took, so that not every stroke
    /// of a large mask is sent, with all of the others before it.
    longest_break: Duration,
    /// How often to ask while the Hub does not say when there is something new.
    without_events: Duration,
    /// How often to ask anyway, and also for changes that could have been missed.
    pub thorough: Duration,
    /// Between tries after a problem. The first one, and the longest.
    retry: [Duration; 2],
    /// How often to ask what files others need.
    pub files: Duration,
    /// How long after a sync others probably need files, for example because of new edits.
    pub files_after_sync: Duration,
    /// Longest time before sending a file that other computers could send as well.
    pub upload_wait: Duration,
    /// Before asking for a file again that was lost or damaged.
    pub ask_again: Duration,
}

const TIMES: Times = Times {
    tick: Duration::from_secs(1),
    longest_wait: Duration::from_secs(10),
    longest_break: Duration::from_secs(30),
    without_events: Duration::from_secs(60),
    thorough: Duration::from_secs(10 * 60),
    retry: [Duration::from_secs(2), Duration::from_secs(60)],
    files: Duration::from_secs(10),
    files_after_sync: Duration::from_secs(3),
    upload_wait: Duration::from_secs(3),
    ask_again: Duration::from_secs(60),
};

/// What happens with a project.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ProjectState {
    /// Nothing was exchanged yet.
    #[default]
    Waiting,
    Syncing,
    Synced,
    /// It is tried again.
    Failed(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WatchStatus {
    /// Different whenever something else is.
    pub revision: u64,
    pub projects: HashMap<Uuid, ProjectState>,
    /// Why the Hub cannot be used at the moment.
    pub problem: Option<HubError>,
    /// Whether the user has to do something about the problem. Nothing is tried again then.
    pub has_stopped: bool,
    /// Why files that others sent cannot be stored.
    pub file_problem: Option<String>,
    /// Why files that somebody removed for everyone are not in the trash, by project.
    pub trash_problems: HashMap<Uuid, TrashProblem>,
    /// Photos by project whose files the Hub does not take.
    pub too_large: HashMap<Uuid, HashSet<ImageId>>,
}

/// What visitors of galleries did since the last time.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FeedbackNews {
    /// Something could have been missed, because there was no connection.
    pub is_unknown: bool,
    /// Links of galleries with something new.
    pub shares: HashSet<Uuid>,
}

/// What others changed in a project.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncReport {
    pub project: Uuid,
    pub changes: ReceivedChanges,
    /// Whether the user has no access any more.
    pub has_ended: bool,
    /// Whether files of the photos arrived, and not changes.
    pub is_files: bool,
    /// Received photos that somebody else has removed for everyone, also here.
    pub deleted: Vec<ImageId>,
}

#[derive(Default)]
struct Shared {
    status: Mutex<WatchStatus>,
    editing: Mutex<Option<ImageId>>,
    feedback: Mutex<FeedbackNews>,
    /// The user does not want to wait.
    syncs_now: AtomicBool,
}

fn lock<T>(value: &Mutex<T>) -> MutexGuard<'_, T> {
    // The values are always complete.
    value.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Where both threads tell what is new.
#[derive(Clone)]
pub(super) struct Output {
    shared: Arc<Shared>,
    reports: mpsc::Sender<SyncReport>,
    on_change: Arc<dyn Fn() + Send + Sync>,
}

impl Output {
    pub fn change_status(&self, change: impl FnOnce(&mut WatchStatus)) {
        let mut status = lock(&self.shared.status);
        let before = status.clone();
        change(&mut status);
        let has_changed = *status != before;
        if has_changed {
            status.revision += 1;
        }
        drop(status);
        if has_changed {
            (self.on_change)();
        }
    }

    pub fn report(&self, report: SyncReport) {
        // Fails only if the app is closing.
        let _ = self.reports.send(report);
        (self.on_change)();
    }

    fn tell_feedback(&self, change: impl FnOnce(&mut FeedbackNews)) {
        change(&mut lock(&self.shared.feedback));
        (self.on_change)();
    }
}

/// Syncs the shared projects of one catalog with one Hub until it is dropped. Also tells when
/// visitors of galleries did something, because the Hub says both on the same connection.
pub struct ProjectWatch {
    shared: Arc<Shared>,
    reports: mpsc::Receiver<SyncReport>,
    cancel: CancellationToken,
    thread: Option<JoinHandle<()>>,
}

impl ProjectWatch {
    /// `files` is for photos of others, and `renderer` for previews of the user's own. Calls
    /// `on_change` from other threads when there is a new status or report.
    pub fn start(
        catalog: &Catalog,
        connection: HubConnection,
        files: PathBuf,
        renderer: Arc<Renderer>,
        runtime: Handle,
        on_change: impl Fn() + Send + Sync + 'static,
    ) -> Result<Self, ServiceError> {
        let extras = (TIMES, Box::new(SystemTrash) as Box<_>);
        Self::start_with(
            catalog, connection, files, renderer, runtime, on_change, extras,
        )
    }

    fn start_with(
        catalog: &Catalog,
        connection: HubConnection,
        files: PathBuf,
        renderer: Arc<Renderer>,
        runtime: Handle,
        on_change: impl Fn() + Send + Sync + 'static,
        (times, trash): (Times, Box<dyn TrashMover + Send>),
    ) -> Result<Self, ServiceError> {
        let path = catalog.path().to_path_buf();
        let shared = Arc::new(Shared::default());
        let cancel = CancellationToken::new();
        let (sender, reports) = mpsc::channel();
        let output = Output {
            shared: Arc::clone(&shared),
            reports: sender,
            on_change: Arc::new(on_change),
        };
        let worker = Worker {
            server: connection.server().to_string(),
            files,
            runtime,
            cancel: cancel.clone(),
            times,
            output,
            renderer,
            trash,
            file_messages: None,
            syncs: HashMap::new(),
            is_online: false,
            asks_for_rights: true,
            pause: Pause::default(),
        };
        let work = move || {
            let opened = Catalog::open(&path).and_then(|catalog| {
                catalog.set_patient()?;
                Ok(catalog)
            });
            match opened {
                Ok(catalog) => worker.run(&catalog, &connection),
                Err(e) => worker.stop_with(HubError::Local(e.to_string())),
            }
        };
        let thread = std::thread::Builder::new()
            .name("shared projects".into())
            .spawn(work)?;
        Ok(Self {
            shared,
            reports,
            cancel,
            thread: Some(thread),
        })
    }

    pub fn status(&self) -> WatchStatus {
        lock(&self.shared.status).clone()
    }

    /// The next report that was not returned yet.
    pub fn next_report(&self) -> Option<SyncReport> {
        self.reports.try_recv().ok()
    }

    /// What visitors of galleries did since the last call.
    pub fn take_feedback_news(&self) -> FeedbackNews {
        std::mem::take(&mut lock(&self.shared.feedback))
    }

    /// Do not replace the edits of this photo, because the user is changing it. Edits of others
    /// become a conflict meanwhile.
    pub fn set_editing(&self, photo: Option<ImageId>) {
        *lock(&self.shared.editing) = photo;
    }

    /// Ask the Hub about all projects now, also after problems.
    pub fn sync_now(&self) {
        self.shared.syncs_now.store(true, Ordering::Relaxed);
    }
}

impl Drop for ProjectWatch {
    /// Waits until the catalog is closed, because it may be replaced next.
    fn drop(&mut self) {
        self.cancel.cancel();
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// What the connection for events says.
enum Message {
    Online,
    Offline(HubError),
    Event(HubEvent),
}

/// Waiting after problems of the connection.
#[derive(Default)]
pub(super) struct Pause {
    until: Option<Instant>,
    failures: u32,
}

impl Pause {
    pub fn extend(&mut self, times: &Times, e: &HubError) {
        let wait = wait_after(times, self.failures, e);
        self.failures += 1;
        self.until = Some(Instant::now() + wait);
    }

    pub fn is_active(&self) -> bool {
        self.until.is_some_and(|until| Instant::now() < until)
    }
}

fn longer_wait(times: &Times, failures: u32) -> Duration {
    let [first, longest] = times.retry;
    first.saturating_mul(1 << failures.min(10)).min(longest)
}

/// How long to wait after a problem. A Hub that answers 429 asks for a pause with `Retry-After`,
/// but never longer than `MAX_BUSY`, so that a malicious Hub cannot stop the syncing or overflow
/// the instant that the pause ends at.
fn wait_after(times: &Times, failures: u32, e: &HubError) -> Duration {
    let wait = longer_wait(times, failures);
    match e {
        HubError::Busy(asked) => wait.max((*asked).min(MAX_BUSY)),
        _ => wait,
    }
}

/// When a project was synced, and why it should be again.
#[derive(Default)]
struct ProjectSync {
    /// Others changed something, or the user tried again.
    is_wanted: bool,
    asked: Option<Instant>,
    thorough: Option<Instant>,
    failures: u32,
    retry_at: Option<Instant>,
    /// The catalog when changes were left that could not be sent. They wait until it changes.
    left_at: Option<i64>,
    /// Own changes are not sent before this.
    break_until: Option<Instant>,
}

struct Worker {
    server: String,
    files: PathBuf,
    runtime: Handle,
    cancel: CancellationToken,
    times: Times,
    output: Output,
    renderer: Arc<Renderer>,
    trash: Box<dyn TrashMover + Send>,
    /// To the thread for files.
    file_messages: Option<UnboundedSender<FileMessage>>,
    syncs: HashMap<Uuid, ProjectSync>,
    /// Whether the Hub says when there is something new.
    is_online: bool,
    /// Whether the user could have other rights than the catalog says.
    asks_for_rights: bool,
    pause: Pause,
}

impl Worker {
    fn run(mut self, catalog: &Catalog, connection: &HubConnection) {
        let client = match self.runtime.block_on(connection.client()) {
            Ok(client) => client,
            Err(e) => return self.stop_with(e),
        };
        let files = self.start_files(catalog, &client);
        self.follow_all(catalog, client);
        // It uses the catalog as well.
        if let Some(files) = files {
            let _ = files.join();
        }
    }

    /// Sync until the end, and then stop the other thread, too.
    fn follow_all(&mut self, catalog: &Catalog, client: HubClient) {
        let (sender, mut messages) = unbounded_channel();
        let (cancel, times) = (self.cancel.clone(), self.times);
        // Ends the others as well when this returns.
        let _guard = self.cancel.clone().drop_guard();
        let listener = client.clone();
        self.runtime.spawn(async move {
            let _ = cancel
                .run_until_cancelled(listen(listener, times, sender))
                .await;
        });
        let mut changes = CatalogChanges::default();
        while let Some(new) = self.wait(&mut messages) {
            let result = self.follow(catalog, &client, new, &mut changes);
            match result {
                Ok(()) => {}
                Err(SyncError::Cancelled) => return,
                Err(SyncError::Hub(e @ (HubError::KeyRefused | HubError::Local(_)))) => {
                    return self.stop_with(e);
                }
                Err(SyncError::Hub(e)) => {
                    self.pause.extend(&self.times, &e);
                    self.set_problem(Some(e), false);
                }
                // Probably something else is using the catalog.
                Err(SyncError::Catalog(e)) => debug!(error = %e, "Cannot read shared projects"),
            }
        }
    }

    /// Send and receive files on another thread, which ends with this one.
    fn start_files(&mut self, catalog: &Catalog, client: &HubClient) -> Option<JoinHandle<()>> {
        let path = catalog.path().to_path_buf();
        let (sender, messages) = unbounded_channel();
        let worker = FileWorker {
            server: self.server.clone(),
            files: self.files.clone(),
            renderer: Arc::clone(&self.renderer),
            runtime: self.runtime.clone(),
            cancel: self.cancel.clone(),
            times: self.times,
            output: self.output.clone(),
            client: client.clone(),
            state: FileState::default(),
        };
        let work = move || {
            let opened = Catalog::open(&path).and_then(|catalog| {
                catalog.set_patient()?;
                Ok(catalog)
            });
            match opened {
                Ok(catalog) => worker.run(&catalog, messages),
                Err(e) => warn!(error = %e, "Files of shared projects are not transferred"),
            }
        };
        self.file_messages = Some(sender);
        let thread = std::thread::Builder::new().name("shared files".into());
        match thread.spawn(work) {
            Ok(thread) => Some(thread),
            Err(e) => {
                warn!(error = %e, "Files of shared projects are not transferred");
                None
            }
        }
    }

    fn tell_files(&self, message: FileMessage) {
        if let Some(sender) = &self.file_messages {
            // It has ended if the key does not work any more.
            let _ = sender.send(message);
        }
    }

    /// The next messages, or none after a while. `None` at the end.
    fn wait(&self, messages: &mut UnboundedReceiver<Message>) -> Option<Vec<Message>> {
        let first = self.runtime.block_on(async {
            tokio::select! {
                () = self.cancel.cancelled() => None,
                () = tokio::time::sleep(self.times.tick) => Some(None),
                Some(message) = messages.recv() => Some(Some(message)),
            }
        })?;
        let mut all: Vec<_> = first.into_iter().collect();
        while let Ok(message) = messages.try_recv() {
            all.push(message);
        }
        Some(all)
    }

    fn follow(
        &mut self,
        catalog: &Catalog,
        client: &HubClient,
        messages: Vec<Message>,
        changes: &mut CatalogChanges,
    ) -> Result<(), SyncError> {
        let projects = catalog.shared_projects()?.into_iter();
        let projects: Vec<_> = projects
            .filter(|project| project.server == self.server && !project.has_ended)
            .collect();
        let known: HashSet<_> = projects.iter().map(|project| project.id).collect();
        self.syncs.retain(|id, _| known.contains(id));
        for message in messages {
            self.asks_for_rights |= self.handle(message, &projects)?;
        }
        if self.output.shared.syncs_now.swap(false, Ordering::Relaxed) {
            self.want_all(&projects);
            self.asks_for_rights = true;
        }
        if projects.is_empty() || self.pause.is_active() {
            return Ok(());
        }
        if self.asks_for_rights {
            self.update_rights(catalog, client, &projects)?;
            self.asks_for_rights = false;
        }
        let is_settled = changes.check(catalog, &self.times)?;
        for project in &projects {
            if let Some(is_thorough) = self.next_sync(catalog, project, is_settled, changes)? {
                self.sync(catalog, client, project.id, is_thorough)?;
                let left = catalog.has_unsent_changes(project.id)?;
                let left = left.then_some(changes.version);
                self.syncs.entry(project.id).or_default().left_at = left;
            }
        }
        Ok(())
    }

    fn want_all(&mut self, projects: &[SharedProject]) {
        self.pause = Pause::default();
        for project in projects {
            let sync = self.syncs.entry(project.id).or_default();
            // What was missed could be anything.
            sync.is_wanted = true;
            sync.thorough = None;
            sync.retry_at = None;
        }
    }

    /// Returns whether the user could have other rights.
    fn handle(&mut self, message: Message, projects: &[SharedProject]) -> Result<bool, HubError> {
        match message {
            Message::Online => {
                self.is_online = true;
                self.tell_files(FileMessage::Online);
                self.set_problem(None, false);
                self.want_all(projects);
                self.output.tell_feedback(|news| news.is_unknown = true);
                Ok(true)
            }
            Message::Offline(e @ (HubError::KeyRefused | HubError::Local(_))) => Err(e),
            Message::Offline(e) => {
                self.is_online = false;
                // Asking still works if there are only too many connections.
                if !matches!(e, HubError::Busy(_)) {
                    self.set_problem(Some(e), false);
                }
                Ok(false)
            }
            Message::Event(HubEvent::Changes { project, last }) => {
                let known = projects.iter().find(|known| known.id == project);
                if known.is_some_and(|known| known.cursor < last) {
                    self.syncs.entry(project).or_default().is_wanted = true;
                }
                Ok(false)
            }
            Message::Event(HubEvent::Membership { project }) => {
                let is_known = projects.iter().any(|known| known.id == project);
                if is_known {
                    self.syncs.entry(project).or_default().is_wanted = true;
                }
                Ok(is_known)
            }
            Message::Event(HubEvent::FileRequested { .. }) => {
                self.tell_files(FileMessage::Look);
                Ok(false)
            }
            Message::Event(HubEvent::FileReady { request, .. }) => {
                self.tell_files(FileMessage::Ready(request));
                Ok(false)
            }
            Message::Event(HubEvent::Feedback { share }) => {
                self.output.tell_feedback(|news| {
                    news.shares.insert(share);
                });
                Ok(false)
            }
        }
    }

    fn update_rights(
        &self,
        catalog: &Catalog,
        client: &HubClient,
        projects: &[SharedProject],
    ) -> Result<(), SyncError> {
        let request = self.cancel.run_until_cancelled(client.projects());
        let answer = self.runtime.block_on(request);
        for new in answer.ok_or(SyncError::Cancelled)?? {
            let known = projects.iter().find(|project| project.id == new.id);
            let settings = shared_settings(&new);
            if known.is_some_and(|known| known.settings() != settings) {
                catalog.update_shared_project(new.id, settings)?;
            }
        }
        // A project that is not listed is asked for, because only that answer is a proof.
        Ok(())
    }

    /// Whether to sync a project now, and whether that should be thorough.
    fn next_sync(
        &mut self,
        catalog: &Catalog,
        project: &SharedProject,
        is_settled: bool,
        changes: &CatalogChanges,
    ) -> Result<Option<bool>, CatalogError> {
        let times = self.times;
        let is_online = self.is_online;
        let sync = self.syncs.entry(project.id).or_default();
        let now = Instant::now();
        if sync.retry_at.is_some_and(|time| now < time) {
            return Ok(None);
        }
        let is_older = |time: Option<Instant>, than| time.is_none_or(|time| now - time >= than);
        let is_thorough = is_older(sync.thorough, times.thorough);
        let is_due = is_thorough
            || sync.is_wanted
            || sync.retry_at.is_some()
            || (!is_online && is_older(sync.asked, times.without_events));
        let is_due = is_due
            || (is_settled
                && sync.break_until.is_none_or(|time| now >= time)
                && sync.left_at != Some(changes.version)
                && catalog.has_unsent_changes(project.id)?);
        Ok(is_due.then_some(is_thorough))
    }

    fn sync(
        &mut self,
        catalog: &Catalog,
        client: &HubClient,
        id: Uuid,
        is_thorough: bool,
    ) -> Result<(), SyncError> {
        self.set_state(id, ProjectState::Syncing);
        let mut exchange = HubExchange::new(client, &self.runtime, &self.cancel);
        let options = ReceiveOptions {
            files: &self.files.join(id.to_string()),
            editing: *lock(&self.output.shared.editing),
        };
        let mut changes = ReceivedChanges::default();
        let result = sync_project(
            catalog,
            id,
            &mut exchange,
            options,
            is_thorough,
            &mut changes,
        );
        let has_ended = matches!(result, Err(SyncError::Hub(HubError::AccessEnded)));
        if has_ended || changes != ReceivedChanges::default() {
            let report = SyncReport {
                project: id,
                changes,
                has_ended,
                is_files: false,
                deleted: Vec::new(),
            };
            self.output.report(report);
            self.tell_files(FileMessage::Look);
        }
        let now = Instant::now();
        let sync = self.syncs.entry(id).or_default();
        sync.asked = Some(now);
        sync.break_until = Some(now + (exchange.sending * 4).min(self.times.longest_break));
        let e = match result {
            Ok(()) => {
                sync.is_wanted = false;
                sync.failures = 0;
                sync.retry_at = None;
                if is_thorough {
                    sync.thorough = Some(now);
                }
                self.pause = Pause::default();
                self.tell_files(FileMessage::Synced);
                self.set_state(id, ProjectState::Synced);
                self.delete_removed(catalog, id)?;
                // Without events, this is the only sign that the Hub is there again.
                self.set_problem(None, false);
                return Ok(());
            }
            Err(e) => e,
        };
        if has_ended {
            self.set_state(id, ProjectState::Waiting);
            return Ok(());
        }
        let is_about_project = match &e {
            SyncError::Catalog(_)
            | SyncError::Hub(HubError::NotFound | HubError::NotAllowed | HubError::Refused(_)) => {
                true
            }
            SyncError::Hub(_) | SyncError::Cancelled => false,
        };
        if !is_about_project {
            self.set_state(id, ProjectState::Waiting);
            return Err(e);
        }
        warn!(error = %e, project = %id, "Failed to sync a shared project");
        sync.retry_at = Some(now + longer_wait(&self.times, sync.failures));
        sync.failures += 1;
        self.set_state(id, ProjectState::Failed(e.to_string()));
        Ok(())
    }

    /// Move files to the trash that somebody else has removed for everyone.
    fn delete_removed(&self, catalog: &Catalog, id: Uuid) -> Result<(), SyncError> {
        let mut photos = catalog.photos_to_delete(id)?;
        let editing = *lock(&self.output.shared.editing);
        photos.retain(|photo| Some(photo.image) != editing);
        let result = delete_received(catalog, &self.files, id, &photos, &*self.trash);
        let deleted = result.unwrap_or_else(|e| DeletedPhotos {
            problem: Some(TrashProblem::Raw(e.to_string())),
            ..DeletedPhotos::default()
        });
        self.output.change_status(|status| {
            // The photos stay in the library, and this is tried again.
            match deleted.problem {
                Some(problem) => status.trash_problems.insert(id, problem),
                None => status.trash_problems.remove(&id),
            };
        });
        if !deleted.photos.is_empty() {
            self.output.report(SyncReport {
                project: id,
                changes: ReceivedChanges::default(),
                has_ended: false,
                is_files: false,
                deleted: deleted.photos,
            });
        }
        Ok(())
    }

    fn set_state(&self, id: Uuid, state: ProjectState) {
        self.output.change_status(|status| {
            status.projects.insert(id, state);
        });
    }

    fn set_problem(&self, problem: Option<HubError>, has_stopped: bool) {
        self.output.change_status(|status| {
            status.problem = problem;
            status.has_stopped = has_stopped;
        });
    }

    fn stop_with(&self, e: HubError) {
        warn!(error = %e, "Shared projects are not synced any more");
        self.set_problem(Some(e), true);
    }
}

/// What the Hub says about a project, for the catalog.
pub fn shared_settings(project: &HubProject) -> SharedSettings {
    SharedSettings {
        rights: project.rights,
        has_originals: project.has_originals,
        deletes_files: project.deletes_files,
    }
}

/// Tells when the user has finished changing something.
#[derive(Default)]
struct CatalogChanges {
    version: i64,
    /// Since when there are changes without a break.
    since: Option<Instant>,
}

impl CatalogChanges {
    /// Whether what changed can be sent now.
    fn check(&mut self, catalog: &Catalog, times: &Times) -> Result<bool, CatalogError> {
        let version = catalog.version_of_others()?;
        if version == self.version {
            self.since = None;
            return Ok(true);
        }
        self.version = version;
        let now = Instant::now();
        let since = *self.since.get_or_insert(now);
        if now - since < times.longest_wait {
            return Ok(false);
        }
        self.since = None;
        Ok(true)
    }
}

/// Pass on what the Hub says, and connect again after every problem.
async fn listen(client: HubClient, times: Times, sender: UnboundedSender<Message>) {
    let mut failures = 0;
    loop {
        let start = Instant::now();
        let problem = match client.events().await {
            Ok(mut events) => {
                if sender.send(Message::Online).is_err() {
                    return;
                }
                loop {
                    match events.next().await {
                        Ok(event) => {
                            if sender.send(Message::Event(event)).is_err() {
                                return;
                            }
                        }
                        Err(e) => break e,
                    }
                }
            }
            Err(e) => e,
        };
        // Not a sign of a problem if it has worked for long, for example at a restart of the Hub.
        if start.elapsed() > times.retry[1] {
            failures = 0;
        }
        let wait = wait_after(&times, failures, &problem);
        failures += 1;
        if sender.send(Message::Offline(problem)).is_err() {
            return;
        }
        tokio::time::sleep(wait).await;
    }
}

#[cfg(test)]
mod tests;
