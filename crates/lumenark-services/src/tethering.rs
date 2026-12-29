//! Taking photos with cameras that are controlled by the app (ADR-030).
//!
//! Photos are only saved into the folder of the session here. A `WatchedFolder` imports them.

use std::collections::HashSet;
use std::fs::File;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use chrono::Local;
use lumenark_core::{ImageFormat, ImageId};
use lumenark_tether::{
    CameraFile, CameraInfo, Captured, Event, FoundCamera, Gphoto2Camera, Setting, SettingKind,
    TetherCamera, TetherError, find_cameras,
};
use serde::{Deserialize, Serialize};
use tracing::{info, warn};

use crate::error::ServiceError;
use crate::import::photo_import::{ImportProgress, find_photos};
use crate::import::usb_camera::safe_file_name;

/// How often to look for cameras. They must appear within three seconds.
const FIND_INTERVAL: Duration = Duration::from_millis(1500);
/// How long to wait for a photo after asking for it. Long exposures may take more time, and are
/// still saved.
const CAPTURE_TIMEOUT: Duration = Duration::from_secs(60);
/// The file can arrive a bit after the camera is done.
const FILE_TIMEOUT: Duration = Duration::from_secs(5);
/// The RAW and the JPEG file of a shot arrive within this time.
const PAIR_TIMEOUT: Duration = Duration::from_secs(10);
/// Settings are read again after this time without other changes.
const SETTINGS_WAIT: Duration = Duration::from_millis(400);
/// How long the app waits for the last photos before it closes.
const END_TIMEOUT: Duration = Duration::from_secs(15);
const DOWNLOAD_TRIES: u32 = 3;
/// More errors in a row end live view. Cameras skip some pictures while they focus.
const PREVIEW_ERRORS: u32 = 20;
/// Faster than this would only cost energy.
const PREVIEW_INTERVAL: Duration = Duration::from_millis(33);
/// Photos in a subfolder if they are divided by shot number.
const SHOTS_PER_FOLDER: u32 = 100;

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    // The values are always complete, also if a thread ended because of a bug.
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How the photos of a session are divided.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SessionSubfolders {
    #[default]
    None,
    /// A folder for each hour in which photos were taken.
    ByHour,
    /// A folder for every 100 shots.
    ByShotNumber,
}

impl SessionSubfolders {
    pub const ALL: [Self; 3] = [Self::None, Self::ByHour, Self::ByShotNumber];

    pub fn name(self) -> &'static str {
        match self {
            Self::None => "No subfolders",
            Self::ByHour => "A subfolder for each hour",
            Self::ByShotNumber => "A subfolder for every 100 shots",
        }
    }
}

/// Where the photos of a session are saved.
#[derive(Debug)]
pub struct SessionFolder {
    path: PathBuf,
    name: String,
    subfolders: SessionSubfolders,
    /// The number of the next shot, for all cameras together.
    next_number: Mutex<u32>,
}

/// The files of one shot get the same name, which makes them a pair.
#[derive(Debug, Clone)]
struct Shot {
    /// Name on the camera, without extension.
    camera_stem: String,
    folder: PathBuf,
    stem: String,
    extensions: Vec<String>,
    at: Instant,
}

impl SessionFolder {
    /// Create the folder of a session in `parent`, or continue the session if it exists.
    pub fn create(
        parent: &Path,
        name: &str,
        subfolders: SessionSubfolders,
    ) -> Result<Self, ServiceError> {
        if !parent.is_absolute() {
            return Err(ServiceError::RelativeDestination);
        }
        let name = safe_file_name(name.trim());
        let path = parent.join(&name);
        std::fs::create_dir_all(&path)?;
        let photos = find_photos(&path, true, &[], &ImportProgress::default())?.files;
        let shots: HashSet<_> = photos.iter().map(|path| path.with_extension("")).collect();
        let number = u32::try_from(shots.len()).unwrap_or(u32::MAX);
        Ok(Self {
            path,
            name,
            subfolders,
            next_number: Mutex::new(number.saturating_add(1)),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// Create an empty file for a photo, so that no other camera uses its name. `last` is the
    /// shot of this camera before it.
    fn reserve(
        &self,
        photo: &CameraFile,
        last: &mut Option<Shot>,
    ) -> Result<PathBuf, ServiceError> {
        let name = safe_file_name(&photo.name);
        let (camera_stem, extension) = name.rsplit_once('.').unwrap_or((&name, "jpg"));
        // Only one camera at a time looks for a free name.
        let mut next_number = lock(&self.next_number);
        if let Some(shot) = last
            && shot.includes(camera_stem, extension, photo.is_temporary())
        {
            let path = shot.folder.join(format!("{}.{extension}", shot.stem));
            if File::create_new(&path).is_ok() {
                shot.extensions.push(extension.to_string());
                return Ok(path);
            }
        }

        let mut number = *next_number;
        let folder = match self.subfolders {
            SessionSubfolders::None => self.path.clone(),
            SessionSubfolders::ByHour => {
                (self.path).join(Local::now().format("%Y-%m-%d_%Hh").to_string())
            }
            SessionSubfolders::ByShotNumber => {
                let first = (number - 1) / SHOTS_PER_FOLDER * SHOTS_PER_FOLDER + 1;
                let last = first + SHOTS_PER_FOLDER - 1;
                self.path.join(format!("{first:04}-{last:04}"))
            }
        };
        std::fs::create_dir_all(&folder)?;
        let used = stems(&folder)?;
        let stem = if photo.is_temporary() {
            // The name on the camera is made up, and starts again after the next connection.
            loop {
                let stem = format!("{}_{number:04}", self.name);
                if !used.contains(&stem.to_lowercase()) {
                    break stem;
                }
                number += 1;
            }
        } else {
            // Another camera can use the same names.
            let mut stem = camera_stem.to_string();
            let mut copy = 2;
            while used.contains(&stem.to_lowercase()) {
                stem = format!("{camera_stem}-{copy}");
                copy += 1;
            }
            stem
        };
        let path = folder.join(format!("{stem}.{extension}"));
        File::create_new(&path)?;
        *next_number = number.saturating_add(1);
        *last = Some(Shot {
            camera_stem: camera_stem.to_string(),
            folder,
            stem,
            extensions: vec![extension.to_string()],
            at: Instant::now(),
        });
        Ok(path)
    }

    /// Save a photo of a camera. It appears in the folder when it is complete.
    fn save(
        &self,
        camera: &mut dyn TetherCamera,
        photo: &CameraFile,
        last: &mut Option<Shot>,
    ) -> Result<PathBuf, ServiceError> {
        let partial = (self.path).join(format!(".lumenark-photo-{}", ImageId::new()));
        if let Err(e) = download(camera, photo, &partial) {
            let _ = std::fs::remove_file(&partial);
            return Err(e);
        }
        let result = self.reserve(photo, last).and_then(|path| {
            std::fs::rename(&partial, &path).inspect_err(|_| {
                let _ = std::fs::remove_file(&path);
            })?;
            Ok(path)
        });
        // The photo may exist nowhere else, so it is not deleted.
        result.inspect_err(|_| warn!(path = %partial.display(), "A photo has no name yet"))
    }
}

impl Shot {
    /// Whether a file is another format of this shot.
    fn includes(&self, camera_stem: &str, extension: &str, is_temporary: bool) -> bool {
        if self.at.elapsed() > PAIR_TIMEOUT {
            return false;
        }
        let is_raw = |extension: &str| format_of(extension).is_some_and(|format| format.is_raw());
        let is_new = |old: &String| is_raw(old) != is_raw(extension);
        // Temporary names have a number for each file, so they do not tell what belongs together.
        self.extensions.iter().all(is_new) && (is_temporary || self.camera_stem == camera_stem)
    }
}

/// The format of photos with this extension, if the app can import them.
fn format_of(extension: &str) -> Option<ImageFormat> {
    ImageFormat::from_extension(extension).filter(ImageFormat::is_supported)
}

/// The names in a folder without extension, in lowercase.
fn stems(folder: &Path) -> std::io::Result<HashSet<String>> {
    let names = std::fs::read_dir(folder)?.map(|entry| {
        let path = entry?.path();
        let stem = path.file_stem().unwrap_or_default();
        Ok(stem.to_string_lossy().to_lowercase())
    });
    names.collect()
}

/// Copy a photo from the camera. It may exist nowhere else, so an error is not the end.
fn download(
    camera: &mut dyn TetherCamera,
    photo: &CameraFile,
    path: &Path,
) -> Result<(), ServiceError> {
    let mut tries = 1;
    loop {
        let file = File::create(path)?;
        let result = camera.download(photo, &file);
        let is_empty = file.metadata()?.len() == 0;
        let error = match result {
            Ok(()) if !is_empty => return Ok(()),
            Ok(()) => TetherError::Other("The camera sent an empty file".into()),
            Err(e) => e,
        };
        if tries == DOWNLOAD_TRIES || error == TetherError::Disconnected {
            return Err(std::io::Error::other(error).into());
        }
        warn!(photo = photo.name, %error, "Trying to download a photo again");
        tries += 1;
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// A picture of live view.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveFrame {
    /// Increases with each picture.
    pub number: u64,
    pub size: [usize; 2],
    pub rgba: Vec<u8>,
}

/// What is known about a connected camera.
#[derive(Debug, Default)]
struct State {
    is_ready: bool,
    info: CameraInfo,
    settings: Vec<Setting>,
    is_capturing: bool,
    is_live: bool,
    frame: Option<Arc<LiveFrame>>,
    problem: Option<String>,
}

enum Command {
    Capture,
    Change(SettingKind, String),
    LiveView(bool),
    /// End after saving the photos that were taken.
    End,
}

/// A camera that is controlled by a thread of its own.
///
/// If it is dropped, photos that are being taken are still saved.
pub struct ConnectedCamera {
    found: FoundCamera,
    state: Arc<Mutex<State>>,
    commands: Sender<Command>,
    thread: JoinHandle<()>,
}

impl ConnectedCamera {
    fn connect(
        found: FoundCamera,
        folder: Arc<SessionFolder>,
        connect: impl FnOnce(&FoundCamera) -> Result<Box<dyn TetherCamera>, TetherError>
        + Send
        + 'static,
        on_change: Arc<dyn Fn(Change) + Send + Sync>,
    ) -> Self {
        let state = Arc::new(Mutex::new(State::default()));
        lock(&state).info.model = found.model.clone();
        let (commands, receiver) = channel();
        let thread = {
            let (state, found) = (Arc::clone(&state), found.clone());
            std::thread::spawn(move || {
                let result = connect(&found).and_then(|mut camera| {
                    info!(model = found.model, "Connected to a camera");
                    let mut worker = Worker {
                        camera: camera.as_mut(),
                        folder: &folder,
                        state: &state,
                        on_change: &*on_change,
                        last_shot: None,
                        photo_deadline: None,
                        settings_changed: Some(Instant::now()),
                        preview_errors: 0,
                        frames: 0,
                    };
                    let result = worker.run(&receiver);
                    worker.end();
                    result
                });
                if let Err(e) = result {
                    warn!(model = found.model, error = %e, "A camera stopped working");
                    lock(&state).problem = Some(e.to_string());
                }
                on_change(Change::State);
            })
        };
        Self {
            found,
            state,
            commands,
            thread,
        }
    }

    pub fn info(&self) -> CameraInfo {
        lock(&self.state).info.clone()
    }

    /// Whether the connection is complete.
    pub fn is_ready(&self) -> bool {
        lock(&self.state).is_ready
    }

    pub fn settings(&self) -> Vec<Setting> {
        lock(&self.state).settings.clone()
    }

    /// Whether a photo is being taken or saved.
    pub fn is_capturing(&self) -> bool {
        lock(&self.state).is_capturing
    }

    pub fn is_live(&self) -> bool {
        lock(&self.state).is_live
    }

    /// The latest picture of live view.
    pub fn frame(&self) -> Option<Arc<LiveFrame>> {
        lock(&self.state).frame.clone()
    }

    /// The last thing that did not work.
    pub fn problem(&self) -> Option<String> {
        lock(&self.state).problem.clone()
    }

    pub fn capture(&self) {
        // The user does not see a camera that does nothing.
        lock(&self.state).is_capturing = true;
        self.send(Command::Capture);
    }

    pub fn change_setting(&self, kind: SettingKind, value: &str) {
        let mut state = lock(&self.state);
        if let Some(setting) = state.settings.iter_mut().find(|s| s.kind == kind) {
            // Corrected by the camera if it does not accept it.
            setting.value = value.to_string();
        }
        drop(state);
        self.send(Command::Change(kind, value.to_string()));
    }

    pub fn show_live_view(&self, is_live: bool) {
        lock(&self.state).is_live = is_live;
        self.send(Command::LiveView(is_live));
    }

    fn send(&self, command: Command) {
        // The app notices a thread that has ended.
        let _ = self.commands.send(command);
    }

    fn has_ended(&self) -> bool {
        self.thread.is_finished()
    }
}

/// What changed in a session.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Change {
    State,
    NewPhoto,
}

/// Runs on the thread of a camera.
struct Worker<'a> {
    camera: &'a mut dyn TetherCamera,
    folder: &'a SessionFolder,
    state: &'a Mutex<State>,
    on_change: &'a dyn Fn(Change),
    last_shot: Option<Shot>,
    /// When to stop waiting for a photo.
    photo_deadline: Option<Instant>,
    /// When a setting changed that was not read yet.
    settings_changed: Option<Instant>,
    preview_errors: u32,
    frames: u64,
}

impl Worker<'_> {
    fn update(&self, change: impl FnOnce(&mut State)) {
        change(&mut lock(self.state));
        (self.on_change)(Change::State);
    }

    /// Returns an error if the connection is lost.
    fn run(&mut self, commands: &Receiver<Command>) -> Result<(), TetherError> {
        let info = self.camera.info();
        self.update(|state| {
            state.info = info;
            state.is_ready = true;
        });
        let mut is_ending = false;
        let mut is_live = false;
        loop {
            match commands.try_recv() {
                Ok(Command::End) | Err(TryRecvError::Disconnected) => is_ending = true,
                Ok(Command::LiveView(shown)) => {
                    if is_live && !shown {
                        self.camera.end_previews();
                    }
                    is_live = shown;
                    self.preview_errors = 0;
                    self.update(|state| {
                        state.frame = None;
                        state.is_live = shown;
                    });
                }
                Ok(Command::Capture) => self.capture()?,
                Ok(Command::Change(kind, value)) => self.change_setting(kind, &value)?,
                Err(TryRecvError::Empty) => {}
            }
            let is_showing = is_live && !is_ending;
            let start = Instant::now();
            if is_showing && !self.show_preview()? {
                self.camera.end_previews();
                is_live = false;
            }
            let wait = if is_showing {
                PREVIEW_INTERVAL.saturating_sub(start.elapsed())
            } else {
                Duration::from_millis(100)
            };
            let was_quiet = !self.handle_event(wait)?;
            self.check_time();
            if is_ending && was_quiet && self.photo_deadline.is_none() {
                if is_live {
                    self.camera.end_previews();
                }
                return Ok(());
            }
        }
    }

    /// Clean up after the end of the connection.
    fn end(&self) {
        self.update(|state| {
            state.is_capturing = false;
            state.is_live = false;
            state.frame = None;
        });
    }

    /// Show a problem, unless the connection is lost.
    fn report(&self, action: &str, error: TetherError) -> Result<(), TetherError> {
        if error == TetherError::Disconnected {
            return Err(error);
        }
        warn!(%error, "{action}");
        self.update(|state| state.problem = Some(format!("{action}: {error}")));
        Ok(())
    }

    fn capture(&mut self) -> Result<(), TetherError> {
        self.update(|state| {
            state.is_capturing = true;
            state.problem = None;
        });
        match self.camera.capture() {
            Ok(Captured::Soon) => {
                self.photo_deadline = Some(Instant::now() + CAPTURE_TIMEOUT);
                Ok(())
            }
            Ok(Captured::File(photo)) => self.save(&photo),
            Err(e) => {
                self.finish_capture();
                self.report("The camera did not take a photo", e)
            }
        }
    }

    fn finish_capture(&mut self) {
        self.photo_deadline = None;
        self.update(|state| state.is_capturing = false);
    }

    fn save(&mut self, photo: &CameraFile) -> Result<(), TetherError> {
        let extension = photo.name.rsplit('.').next().unwrap_or_default();
        if format_of(extension).is_none() {
            // For example a video. It stays on the memory card.
            info!(name = photo.name, "Ignoring a file of the camera");
            return Ok(());
        }
        let result = self.folder.save(self.camera, photo, &mut self.last_shot);
        self.finish_capture();
        match result {
            Ok(path) => {
                info!(path = %path.display(), "Saved a photo of the camera");
                (self.on_change)(Change::NewPhoto);
            }
            Err(e) => {
                let problem = format!("{} could not be saved: {e}", photo.name);
                warn!("{problem}");
                self.update(|state| state.problem = Some(problem));
            }
        }
        Ok(())
    }

    fn change_setting(&mut self, kind: SettingKind, value: &str) -> Result<(), TetherError> {
        // Shows the previous value if this fails.
        self.settings_changed = Some(Instant::now());
        match self.camera.change_setting(kind, value) {
            Ok(()) => {
                self.update(|state| state.problem = None);
                Ok(())
            }
            Err(e) => self.report("The setting was not changed", e),
        }
    }

    /// Returns whether live view goes on.
    fn show_preview(&mut self) -> Result<bool, TetherError> {
        let error = match self.camera.preview() {
            Ok(jpeg) => match image::load_from_memory(&jpeg) {
                Ok(image) => {
                    let image = image.into_rgba8();
                    self.preview_errors = 0;
                    self.frames += 1;
                    let frame = LiveFrame {
                        number: self.frames,
                        size: [image.width() as usize, image.height() as usize],
                        rgba: image.into_raw(),
                    };
                    self.update(|state| state.frame = Some(Arc::new(frame)));
                    return Ok(true);
                }
                Err(e) => TetherError::Other(e.to_string()),
            },
            Err(e) => e,
        };
        self.preview_errors += 1;
        let is_temporary = !matches!(error, TetherError::NotSupported | TetherError::Disconnected);
        if is_temporary && self.preview_errors < PREVIEW_ERRORS {
            return Ok(true);
        }
        self.update(|state| {
            state.is_live = false;
            state.frame = None;
        });
        self.report("Live view is not available", error)?;
        Ok(false)
    }

    /// Returns whether something happened.
    fn handle_event(&mut self, wait: Duration) -> Result<bool, TetherError> {
        match self.camera.next_event(wait) {
            Ok(Event::Nothing) => return Ok(false),
            Ok(Event::NewFile(photo)) => self.save(&photo)?,
            Ok(Event::CaptureComplete) => {
                let deadline = Instant::now() + FILE_TIMEOUT;
                self.photo_deadline = self.photo_deadline.map(|old| old.min(deadline));
            }
            Ok(Event::SettingChanged) => self.settings_changed = Some(Instant::now()),
            Ok(Event::Other) => {}
            Err(TetherError::Disconnected) => return Err(TetherError::Disconnected),
            Err(e) => {
                warn!(error = %e, "Failed to ask a camera for news");
                // Does not keep the computer busy if this happens every time.
                std::thread::sleep(Duration::from_millis(100));
                return Ok(false);
            }
        }
        Ok(true)
    }

    fn check_time(&mut self) {
        if (self.photo_deadline).is_some_and(|deadline| Instant::now() > deadline) {
            self.finish_capture();
            let problem = "The camera did not send a photo".to_string();
            self.update(|state| state.problem = Some(problem));
        }
        // Reading takes a while, so it waits for the photo and the end of a series of changes.
        let is_due = |at: Instant| at.elapsed() > SETTINGS_WAIT;
        let is_first = lock(self.state).settings.is_empty();
        if self.photo_deadline.is_none()
            && self
                .settings_changed
                .is_some_and(|at| is_first || is_due(at))
        {
            self.settings_changed = None;
            let settings = self.camera.settings();
            self.update(|state| state.settings = settings);
        }
    }
}

/// The cameras that were found the last two times.
struct Found {
    now: Result<Vec<FoundCamera>, TetherError>,
    before: Vec<FoundCamera>,
}

/// Cameras that are connected to the computer, found by a thread.
struct Finder {
    found: Arc<Mutex<Found>>,
    /// Ends the thread when it is dropped.
    _stop: Sender<()>,
}

type Find = dyn Fn() -> Result<Vec<FoundCamera>, TetherError> + Send;

impl Finder {
    fn start(find: Box<Find>, on_change: Arc<dyn Fn(Change) + Send + Sync>) -> Self {
        let found = Arc::new(Mutex::new(Found {
            now: Ok(Vec::new()),
            before: Vec::new(),
        }));
        let (stop, stopped) = channel();
        let result = Arc::clone(&found);
        std::thread::spawn(move || {
            loop {
                let new = find();
                let mut found = lock(&result);
                let before = found.now.clone().unwrap_or_else(|_| found.before.clone());
                let is_new = found.now != new || found.before != before;
                if found.now != new
                    && let Err(e) = &new
                {
                    warn!(error = %e, "Failed to look for cameras");
                }
                *found = Found { now: new, before };
                drop(found);
                if is_new {
                    on_change(Change::State);
                }
                if stopped.recv_timeout(FIND_INTERVAL) != Err(RecvTimeoutError::Timeout) {
                    return;
                }
            }
        });
        Self { found, _stop: stop }
    }

    /// Whether a camera was not there twice in a row.
    fn is_missing(&self, camera: &FoundCamera) -> bool {
        let found = lock(&self.found);
        let is_other = |other: &FoundCamera| other.port != camera.port;
        found.before.iter().all(is_other)
            && (found.now.as_ref()).is_ok_and(|cameras| cameras.iter().all(is_other))
    }
}

/// A session that saves the photos of all its cameras into a folder.
pub struct Tethering {
    folder: Arc<SessionFolder>,
    finder: Finder,
    cameras: Vec<ConnectedCamera>,
    /// Cameras that still save their last photos.
    ending: Vec<ConnectedCamera>,
    on_change: Arc<dyn Fn(Change) + Send + Sync>,
}

impl Tethering {
    /// Start a session. Calls the functions from other threads: `on_photo` after each photo that
    /// was saved, and `on_change` whenever there is something new to show.
    pub fn start(
        folder: SessionFolder,
        on_photo: impl Fn() + Send + Sync + 'static,
        on_change: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        let on_change = move |change| {
            if change == Change::NewPhoto {
                on_photo();
            }
            on_change();
        };
        Self::with_finder(folder, Box::new(find_cameras), Arc::new(on_change))
    }

    fn with_finder(
        folder: SessionFolder,
        find: Box<Find>,
        on_change: Arc<dyn Fn(Change) + Send + Sync>,
    ) -> Self {
        Self {
            folder: Arc::new(folder),
            finder: Finder::start(find, Arc::clone(&on_change)),
            cameras: Vec::new(),
            ending: Vec::new(),
            on_change,
        }
    }

    pub fn folder(&self) -> &SessionFolder {
        &self.folder
    }

    /// Cameras that can be connected.
    pub fn available(&self) -> Result<Vec<FoundCamera>, TetherError> {
        let mut found = lock(&self.finder.found).now.clone()?;
        let is_used = |camera: &FoundCamera| {
            let mut used = self.cameras.iter().chain(&self.ending);
            used.any(|used| used.found.port == camera.port)
        };
        found.retain(|camera| !is_used(camera));
        Ok(found)
    }

    pub fn connect(&mut self, found: FoundCamera) {
        self.connect_with(found, |found| {
            Gphoto2Camera::connect(found).map(|camera| Box::new(camera) as Box<dyn TetherCamera>)
        });
    }

    fn connect_with(
        &mut self,
        found: FoundCamera,
        connect: impl FnOnce(&FoundCamera) -> Result<Box<dyn TetherCamera>, TetherError>
        + Send
        + 'static,
    ) {
        let folder = Arc::clone(&self.folder);
        let on_change = Arc::clone(&self.on_change);
        let camera = ConnectedCamera::connect(found, folder, connect, on_change);
        self.cameras.push(camera);
    }

    pub fn cameras(&self) -> &[ConnectedCamera] {
        &self.cameras
    }

    /// Disconnect a camera. Photos that are being taken are still saved.
    pub fn disconnect(&mut self, index: usize) {
        if index < self.cameras.len() {
            let camera = self.cameras.remove(index);
            camera.send(Command::End);
            self.ending.push(camera);
        }
    }

    /// Remove cameras whose connection was lost. Returns their names and what happened.
    pub fn remove_lost(&mut self) -> Vec<(String, String)> {
        self.ending.retain(|camera| !camera.has_ended());
        let finder = &self.finder;
        // Not every camera reports that it was unplugged.
        let is_lost = |camera: &mut ConnectedCamera| {
            camera.has_ended() || (camera.is_ready() && finder.is_missing(&camera.found))
        };
        let mut lost = Vec::new();
        for camera in self.cameras.extract_if(.., is_lost) {
            let model = camera.info().model;
            if camera.has_ended() {
                let problem = camera.problem();
                let problem = problem.unwrap_or_else(|| "There was an internal error".into());
                lost.push((model, problem));
            } else {
                lost.push((model, TetherError::Disconnected.to_string()));
                camera.send(Command::End);
                self.ending.push(camera);
            }
        }
        lost
    }

    /// Disconnect all cameras.
    pub fn end(&mut self) {
        while !self.cameras.is_empty() {
            self.disconnect(0);
        }
    }

    /// Whether all photos are saved after `end`.
    pub fn has_ended(&self) -> bool {
        self.cameras.is_empty() && self.ending.iter().all(ConnectedCamera::has_ended)
    }
}

impl Drop for Tethering {
    /// Give the cameras some time to save the last photos.
    fn drop(&mut self) {
        self.end();
        let start = Instant::now();
        while !self.has_ended() && start.elapsed() < END_TIMEOUT {
            std::thread::sleep(Duration::from_millis(20));
        }
    }
}

/// How photographers write the value of a setting. Cameras send for example "0.0100s".
pub fn setting_text(kind: SettingKind, value: &str) -> String {
    /// The usual speeds, because cameras round them.
    const SPEEDS: [f64; 38] = [
        4.0, 5.0, 6.0, 8.0, 10.0, 13.0, 15.0, 20.0, 25.0, 30.0, 40.0, 50.0, 60.0, 80.0, 100.0,
        125.0, 160.0, 200.0, 250.0, 320.0, 400.0, 500.0, 640.0, 800.0, 1000.0, 1250.0, 1600.0,
        2000.0, 2500.0, 3200.0, 4000.0, 5000.0, 6400.0, 8000.0, 10000.0, 12800.0, 16000.0, 32000.0,
    ];
    let number = |text: &str| text.trim().parse::<f64>().ok().filter(|n| n.is_finite());
    match kind {
        SettingKind::ShutterSpeed => {
            let Some(seconds) = number(value.trim_end_matches('s')).filter(|s| *s > 0.0) else {
                return value.to_string();
            };
            if seconds >= 0.3 {
                return format!("{} s", (seconds * 10.0).round() / 10.0);
            }
            let speed = 1.0 / seconds;
            let usual = SPEEDS
                .iter()
                .find(|usual| (speed / *usual - 1.0).abs() < 0.07);
            format!("1/{}", usual.copied().unwrap_or(speed).round())
        }
        SettingKind::Aperture if number(value).is_some() => format!("f/{value}"),
        SettingKind::ExposureCompensation => match number(value) {
            Some(steps) if steps > 0.0 => format!("+{}", (steps * 10.0).round() / 10.0),
            Some(steps) => format!("{}", (steps * 10.0).round() / 10.0).replace('-', "−"),
            None => value.to_string(),
        },
        SettingKind::Storage => match value {
            "Internal RAM" => "This computer only".to_string(),
            "Memory card" => "Also the memory card".to_string(),
            _ => value.to_string(),
        },
        _ => value.to_string(),
    }
}

#[cfg(test)]
mod tests;
