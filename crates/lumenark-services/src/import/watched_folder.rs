//! Importing photos as soon as they appear in a folder.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant, SystemTime};

use lumenark_catalog::Catalog;
use lumenark_core::CustomTemplateId;
use lumenark_core::ImageId;
use lumenark_image::{Completeness, completeness};
use tracing::warn;

use crate::develop::preset::CopiedAdjustments;
use crate::error::ServiceError;
use crate::import::photo_import::{
    FailedFile, ImportJob, ImportOptions, ImportProgress, ImportReport, ImportSource, find_photos,
    is_video, read_content,
};
use crate::library::export_folders_inside;
use crate::library::pairs::pair_files;

/// A JPEG waits this long for a RAW file that is still being written.
const PAIR_WAIT: Duration = Duration::from_secs(30);
/// How long a file must stay the same if it does not tell whether it is complete. Files that are
/// incomplete for this long are reported.
const PATIENCE: Duration = Duration::from_secs(30);
/// Failed photos are tried again after this time at the latest.
const MAX_RETRY_WAIT: Duration = Duration::from_secs(60);
/// How many photos are imported before the next update.
const BATCH: usize = 20;

/// What is special about importing from a watched folder.
#[derive(Debug, Clone, Copy, Default)]
pub struct WatchOptions {
    /// Also import the photos that are there already.
    pub imports_existing: bool,
    /// New photos start with the adjustments of the photo before them, if there is one.
    pub copies_previous: bool,
    /// Files are complete as soon as they appear, so there is no need to wait.
    pub has_complete_files: bool,
}

/// What new photos get from now on.
#[derive(Debug, Clone, Default)]
pub struct NewPhotoOptions {
    pub adjustments: Option<CopiedAdjustments>,
    /// Each one starts with the names of the keywords that contain it.
    pub keywords: Vec<Vec<String>>,
    pub custom_template: Option<CustomTemplateId>,
    /// See `WatchOptions`.
    pub copies_previous: bool,
}

/// What to do before the next regular look at the folder.
enum Request {
    Look,
    /// Import what is there, then end.
    Finish,
    Change(Box<NewPhotoOptions>),
}

/// What happened in a watched folder.
#[derive(Debug, Default)]
pub struct WatchUpdate {
    /// Photos that are new in the library since the last update.
    pub added: usize,
    /// JPEG files that are a part of a RAW photo now.
    pub combined: usize,
    /// Photos whose file was missing. They use the new file now.
    pub found_again: usize,
    /// The photo that was taken last, if there is a new one.
    pub latest: Option<ImageId>,
    /// RAW photos and the JPEG photos that were imported before them. They can be combined.
    pub late_pairs: Vec<ImageId>,
    /// All files that cannot be imported at the moment. They are tried again.
    pub failed: Vec<FailedFile>,
    /// Why the folder cannot be read at the moment.
    pub problem: Option<String>,
}

/// Imports new photos of a folder until it is dropped, which waits for the current photo.
pub struct WatchedFolder {
    progress: Arc<ImportProgress>,
    updates: Receiver<WatchUpdate>,
    /// Ends the thread when it is dropped.
    requests: Option<Sender<Request>>,
    thread: Option<JoinHandle<()>>,
}

impl WatchedFolder {
    /// Watch the source of `options`, which must be a folder. Its files are never removed, and the
    /// selection does not matter.
    ///
    /// Calls `on_change` from another thread whenever there is an update.
    pub fn start(
        catalog: &Catalog,
        options: ImportOptions,
        watch: WatchOptions,
        on_change: impl Fn() + Send + 'static,
    ) -> Result<Self, ServiceError> {
        let settle = Duration::from_secs(if watch.has_complete_files { 0 } else { 2 });
        let interval = Duration::from_secs(1);
        let watcher = Watcher::new(catalog, options, watch, settle)?;
        let progress = Arc::clone(&watcher.progress);
        let (sender, updates) = channel();
        let (requests, receiver) = channel();
        let thread = std::thread::spawn(move || {
            let send = |update| {
                // Nobody listens any more if the app is closing.
                let _ = sender.send(update);
                on_change();
            };
            watcher.run(interval, &receiver, send);
        });
        Ok(Self {
            progress,
            updates,
            requests: Some(requests),
            thread: Some(thread),
        })
    }

    pub fn next_update(&self) -> Option<WatchUpdate> {
        self.updates.try_recv().ok()
    }

    /// A function that makes this look at the folder now, because there is a new file.
    pub fn waker(&self) -> impl Fn() + Send + Sync + use<> {
        let requests = self.requests.clone();
        move || {
            if let Some(requests) = &requests {
                // It may have ended before.
                let _ = requests.send(Request::Look);
            }
        }
    }

    /// Choose what the next photos get.
    pub fn change_new_photos(&self, options: NewPhotoOptions) {
        self.request(Request::Change(Box::new(options)));
    }

    /// Import the photos that are there already, and stop then.
    pub fn finish(&self) {
        self.request(Request::Finish);
    }

    fn request(&self, request: Request) {
        if let Some(requests) = &self.requests {
            // As above.
            let _ = requests.send(request);
        }
    }

    /// Finish and wait for it.
    pub fn finish_now(mut self) {
        self.finish();
        self.wait();
    }

    fn wait(&mut self) {
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
        {
            warn!("Watching a folder ended because of a bug");
        }
    }

    /// Stop soon. Photos that are imported already stay in the library.
    pub fn stop(&mut self) {
        self.progress.cancel();
        // Others may still have a waker, so the thread would not notice otherwise.
        self.finish();
        self.requests = None;
    }

    /// Whether nothing is imported any more. There can be updates left.
    pub fn has_ended(&self) -> bool {
        self.thread.as_ref().is_none_or(JoinHandle::is_finished)
    }
}

impl Drop for WatchedFolder {
    fn drop(&mut self) {
        self.stop();
        self.wait();
    }
}

/// Size and time of a file, to notice changes.
type Stamp = (u64, Option<SystemTime>);

/// What is known about a file.
#[derive(Debug)]
enum FileState {
    /// It was there before.
    Ignored,
    /// It may still be written.
    Waiting {
        stamp: Stamp,
        since: Instant,
        /// Or why the file cannot be read, which the program that writes it can prevent. `None` as
        /// long as nobody looked into the file, which waits until it stays the same.
        completeness: Option<Result<Completeness, String>>,
    },
    /// It belongs to the photo of the library with this path.
    Imported { stamp: Stamp, photo: PathBuf },
    Failed {
        stamp: Stamp,
        reason: String,
        at: Instant,
        /// Time until the next try.
        wait: Duration,
    },
}

struct Watcher {
    catalog: Catalog,
    folder: PathBuf,
    options: ImportOptions,
    progress: Arc<ImportProgress>,
    files: HashMap<PathBuf, FileState>,
    /// When the files were compared with what is known. How long they stayed the same is only known
    /// up to then.
    looked_at: Instant,
    /// The folder was not read yet, and its photos are not new.
    ignores_next: bool,
    copies_previous: bool,
    /// The last new photo, as its path in the library.
    previous: Option<PathBuf>,
    /// How long a file must stay the same before it is imported.
    settle: Duration,
    /// See [`PATIENCE`]. `None` if all files are complete.
    patience: Option<Duration>,
    problem: Option<String>,
    /// The problem in the last update.
    reported_problem: Option<String>,
    /// The failed files in the last update.
    reported_failed: Vec<FailedFile>,
}

impl Watcher {
    fn new(
        catalog: &Catalog,
        mut options: ImportOptions,
        watch: WatchOptions,
        settle: Duration,
    ) -> Result<Self, ServiceError> {
        let ImportSource::Folder(folder) = &options.source else {
            return Err(ServiceError::CameraNotWatchable);
        };
        let folder = folder.clone();
        if !folder.is_absolute() || !folder.is_dir() {
            return Err(ServiceError::FolderMissing(folder));
        }
        if let Some(destination) = &mut options.destination {
            destination.remove_source = false;
        }
        // Checks the options.
        ImportJob::new(catalog, options.clone())?;
        let catalog = Catalog::open(catalog.path())?;
        catalog.set_patient()?;
        Ok(Self {
            catalog,
            folder,
            options,
            progress: Arc::default(),
            files: HashMap::new(),
            looked_at: Instant::now(),
            ignores_next: !watch.imports_existing,
            copies_previous: watch.copies_previous,
            previous: None,
            settle,
            patience: (!watch.has_complete_files).then_some(PATIENCE),
            problem: None,
            reported_problem: None,
            reported_failed: Vec::new(),
        })
    }

    fn run(
        mut self,
        interval: Duration,
        requests: &Receiver<Request>,
        mut send: impl FnMut(WatchUpdate),
    ) {
        let mut is_last = false;
        loop {
            let start = Instant::now();
            let ready = self.find_ready();
            let duration = start.elapsed();
            self.import(ready, &mut send);
            // Do not keep a slow drive busy.
            let wait = interval.max(duration * 4);
            if is_last {
                return;
            }
            match requests.recv_timeout(wait) {
                Ok(Request::Look) | Err(RecvTimeoutError::Timeout) => {}
                Ok(Request::Finish) => is_last = true,
                Ok(Request::Change(new)) => {
                    self.options.adjustments = new.adjustments;
                    self.options.keywords = new.keywords;
                    self.options.custom_template = new.custom_template;
                    self.copies_previous = new.copies_previous;
                }
                Err(RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Look at the folder. Returns the files to import if they are complete, the oldest first.
    fn find_ready(&mut self) -> Vec<PathBuf> {
        // Looked up every time, because a folder can be watched while projects change.
        let left_out = export_folders_inside(&self.catalog, &self.folder);
        let found = left_out.and_then(|left_out| {
            let include_subfolders = self.options.include_subfolders;
            find_photos(&self.folder, include_subfolders, &left_out, &self.progress)
        });
        let found = match found {
            Ok(_) if self.progress.is_cancelled() => return Vec::new(),
            Ok(mut found) => {
                // Videos are written for minutes, so nobody knows when they are complete.
                found.files.retain(|path| !is_video(path));
                found
            }
            Err(e) => {
                self.problem = Some(e.to_string());
                return Vec::new();
            }
        };
        self.problem = found.failed.first().map(|folder| {
            let path = folder.path.display();
            format!("{path}: {}", folder.reason)
        });
        if std::mem::take(&mut self.ignores_next) {
            let files = found.files.into_iter();
            self.files = files.map(|path| (path, FileState::Ignored)).collect();
            return Vec::new();
        }

        let now = Instant::now();
        self.looked_at = now;
        let mut ready = Vec::new();
        let mut present = HashSet::new();
        for path in found.files {
            // It may have disappeared, which is normal for temporary files.
            let Ok(data) = path.metadata() else { continue };
            let stamp = (data.len(), data.modified().ok());
            present.insert(path.clone());
            let is_ready = match self.files.get(&path) {
                Some(FileState::Ignored) => continue,
                Some(FileState::Imported { stamp: old, .. }) if *old == stamp => continue,
                Some(FileState::Waiting {
                    stamp: old,
                    since,
                    completeness,
                }) if *old == stamp => {
                    let waited = now - *since;
                    let is_patient = self.patience.is_none_or(|patience| waited >= patience);
                    stamp.0 > 0
                        && waited >= self.settle
                        && match completeness {
                            None | Some(Err(_) | Ok(Completeness::Complete)) => true,
                            Some(Ok(Completeness::Incomplete)) => false,
                            Some(Ok(Completeness::Unknown)) => is_patient,
                        }
                }
                Some(FileState::Failed {
                    stamp: old,
                    at,
                    wait,
                    ..
                }) if *old == stamp => now - *at >= *wait,
                _ => {
                    let state = FileState::Waiting {
                        stamp,
                        since: now,
                        completeness: None,
                    };
                    self.files.insert(path.clone(), state);
                    self.settle.is_zero() && stamp.0 > 0
                }
            };
            if is_ready {
                ready.push((stamp.1, path));
            }
        }
        // Imported files are not forgotten, because their drive may only be disconnected.
        self.files.retain(|path, state| {
            matches!(state, FileState::Ignored | FileState::Imported { .. })
                || present.contains(path)
        });
        ready.sort();
        ready.into_iter().map(|(_, path)| path).collect()
    }

    /// Whether a file that stays the same can be imported. Looks into it if nobody did before.
    fn is_complete(&mut self, path: &Path) -> bool {
        let Some(patience) = self.patience else {
            return true;
        };
        let Some(FileState::Waiting {
            since,
            completeness: known,
            ..
        }) = self.files.get_mut(path)
        else {
            // Only complete files were tried to import.
            return true;
        };
        if !matches!(known, Some(Ok(_))) {
            let mut content = Vec::new();
            let read = read_content(path, &self.progress, |bytes| {
                content.extend_from_slice(bytes);
                Ok(())
            });
            *known = Some(match read {
                Ok(_) => Ok(completeness(path, &content)),
                Err(ServiceError::Cancelled) => return false,
                Err(e) => Err(e.to_string()),
            });
        }
        match known {
            Some(Ok(Completeness::Complete)) => true,
            Some(Ok(Completeness::Unknown)) => self.looked_at - *since >= patience,
            _ => false,
        }
    }

    /// Leave out files that are not complete, and JPEG files whose RAW file is still being written.
    /// `pairs` has the RAW file of each JPEG, and `ready` all files that stay the same.
    fn without_early_files(
        &mut self,
        mut batch: Vec<PathBuf>,
        pairs: &HashMap<PathBuf, PathBuf>,
        ready: &HashSet<PathBuf>,
    ) -> Vec<PathBuf> {
        batch.retain(|path| {
            if self.progress.is_cancelled() || !self.is_complete(path) {
                return false;
            }
            let Some(raw) = pairs.get(path) else {
                return true;
            };
            let is_written = matches!(
                self.files.get(raw),
                Some(FileState::Waiting { since, .. }) if self.looked_at - *since < PAIR_WAIT
            );
            !is_written || (ready.contains(raw) && self.is_complete(raw))
        });
        batch
    }

    /// Import files if they are complete, and report what changed.
    fn import(&mut self, ready: Vec<PathBuf>, send: &mut impl FnMut(WatchUpdate)) {
        let problem = self.problem.clone();
        let pairs = if self.options.combines_pairs && !ready.is_empty() {
            pair_files(self.files.keys())
        } else {
            HashMap::new()
        };
        let all: HashSet<_> = ready.iter().cloned().collect();
        let mut has_sent = false;
        let mut latest = None;
        // Looking into files takes long, so each batch is imported before looking into the next one.
        let mut batches = ready.chunks(BATCH).peekable();
        while let Some(batch) = batches.next() {
            let batch = self.without_early_files(batch.to_vec(), &pairs, &all);
            if self.progress.is_cancelled() {
                return;
            }
            if batch.is_empty() {
                continue;
            }
            let mut update = self.import_batch(&batch);
            if batches.peek().is_some() {
                // The app would only have to load more of them.
                latest = update.latest.take().or(latest);
            } else {
                latest = None;
            }
            self.reported_failed.clone_from(&update.failed);
            has_sent = true;
            send(update);
        }
        let failed = self.failed();
        let is_news = failed != self.reported_failed || self.reported_problem != problem;
        // The files after the latest photo may all have been left out.
        if latest.is_some() || (!has_sent && is_news) {
            self.reported_failed.clone_from(&failed);
            send(WatchUpdate {
                latest,
                failed,
                problem: problem.clone(),
                ..WatchUpdate::default()
            });
        }
        self.reported_problem = problem;
    }

    fn failed(&self) -> Vec<FailedFile> {
        let failed = self.files.iter().filter_map(|(path, state)| match state {
            FileState::Failed { reason, .. } => Some(FailedFile {
                path: path.clone(),
                reason: reason.clone(),
            }),
            FileState::Waiting {
                since,
                completeness: Some(known),
                ..
            } if (self.patience).is_some_and(|patience| self.looked_at - *since >= patience) => {
                let reason = match known {
                    Ok(Completeness::Incomplete) => "The file is not complete".to_string(),
                    Err(reason) => reason.clone(),
                    Ok(_) => return None,
                };
                Some(FailedFile {
                    path: path.clone(),
                    reason,
                })
            }
            _ => None,
        });
        let mut failed: Vec<_> = failed.collect();
        failed.sort_by(|a, b| a.path.cmp(&b.path));
        failed
    }

    /// The photo in the library that a file belongs to.
    fn photo_of(&self, file: &Path) -> Option<&Path> {
        match self.files.get(file)? {
            FileState::Imported { photo, .. } => Some(photo),
            _ => None,
        }
    }

    fn import_batch(&mut self, batch: &[PathBuf]) -> WatchUpdate {
        let mut selection: HashSet<_> = batch.iter().cloned().collect();
        let mut late_pairs = Vec::new();
        if self.options.combines_pairs {
            let is_known = |path: &&PathBuf| self.photo_of(path).is_some();
            let known = self.files.keys().filter(is_known);
            for (jpeg, raw) in pair_files(known.chain(batch)) {
                match (selection.contains(&raw), selection.contains(&jpeg)) {
                    // The JPEG becomes a part of its photo if both are imported together.
                    (false, true) => {
                        selection.insert(raw);
                    }
                    (true, false) => late_pairs.push((jpeg, raw)),
                    _ => {}
                }
            }
        }
        let repeated = selection.len() - batch.len();
        if self.copies_previous {
            self.read_previous();
        }
        let options = ImportOptions {
            selection: Some(selection),
            ..self.options.clone()
        };
        let result = ImportJob::new(&self.catalog, options).and_then(|job| job.run(&self.progress));
        let report = result.unwrap_or_else(|e| {
            let reason = e.to_string();
            let failed = batch.iter().map(|path| FailedFile {
                path: path.clone(),
                reason: reason.clone(),
            });
            ImportReport {
                failed: failed.collect(),
                ..ImportReport::default()
            }
        });
        self.update_files(batch, &report);
        let newest = report.photos.iter().filter(|photo| photo.is_new);
        let newest = newest.max_by_key(|photo| batch.iter().position(|path| *path == photo.source));
        if let Some(newest) = newest {
            self.previous = Some(newest.path.clone());
        }

        let id_of = |file: &Path| {
            let photo = self.photo_of(file)?;
            let image = self.catalog.find_by_path(photo).ok()??;
            Some(image.id)
        };
        let is_new = |file: &&PathBuf| {
            let mut photos = report.photos.iter();
            photos.any(|photo| photo.is_new && photo.source == **file)
        };
        let late_pairs = late_pairs.iter().filter_map(|(jpeg, raw)| {
            // They are the same if both were combined before.
            let ids = [id_of(jpeg)?, id_of(raw)?];
            (ids[0] != ids[1]).then_some(ids)
        });
        // The repeated files are not news.
        if report.duplicates > repeated {
            tracing::info!(
                count = report.duplicates - repeated,
                "The library has these photos of the watched folder already"
            );
        }
        WatchUpdate {
            added: report.added,
            combined: report.combined,
            found_again: report.found_again,
            latest: batch.iter().rev().find(is_new).and_then(|file| id_of(file)),
            late_pairs: late_pairs.flatten().collect(),
            failed: self.failed(),
            problem: self.problem.clone(),
        }
    }

    /// Use the current adjustments of the previous photo for the next ones. If it is not in the
    /// library any more, the last known ones stay.
    fn read_previous(&mut self) {
        let Some(path) = &self.previous else { return };
        let photo = self.catalog.find_by_path(path).and_then(|image| {
            let photo = image.map(|image| self.catalog.get_image(image.id));
            photo.transpose()
        });
        match photo {
            Ok(Some((_, graph))) => {
                self.options.adjustments = CopiedAdjustments::from_graph(&graph)
            }
            Ok(None) => {}
            Err(e) => warn!(error = %e, "Failed to read the edits of the previous photo"),
        }
    }

    /// Remember what happened to each file of a batch.
    fn update_files(&mut self, batch: &[PathBuf], report: &ImportReport) {
        let photos: HashMap<_, _> = (report.photos.iter())
            .map(|photo| (&photo.source, &photo.path))
            .collect();
        let failed: HashMap<_, _> = (report.failed.iter())
            .map(|file| (&file.path, &file.reason))
            .collect();
        for path in batch {
            let Some(old) = self.files.get(path) else {
                continue;
            };
            let (stamp, last_wait) = match old {
                FileState::Ignored => continue,
                FileState::Waiting { stamp, .. } | FileState::Imported { stamp, .. } => {
                    (*stamp, Duration::from_secs(1))
                }
                FileState::Failed { stamp, wait, .. } => (*stamp, *wait),
            };
            let state = if let Some(photo) = photos.get(path) {
                let photo = (*photo).clone();
                FileState::Imported { stamp, photo }
            } else if let Some(reason) = failed.get(path) {
                FileState::Failed {
                    stamp,
                    reason: (*reason).clone(),
                    at: Instant::now(),
                    wait: (last_wait * 2).min(MAX_RETRY_WAIT),
                }
            } else {
                // The import was stopped before.
                continue;
            };
            self.files.insert(path.clone(), state);
        }
    }
}

#[cfg(test)]
mod tests {
    use image::{Rgb, RgbImage};
    use lumenark_core::{DescriptionTemplate, ImageRef};

    use super::*;
    use crate::import::photo_import::Destination;

    struct Setup {
        dir: tempfile::TempDir,
        catalog: Catalog,
    }

    impl Setup {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            std::fs::create_dir(dir.path().join("in")).unwrap();
            let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
            Self { dir, catalog }
        }

        fn file(&self, name: &str) -> PathBuf {
            self.dir.path().join("in").join(name)
        }

        fn jpeg(&self, name: &str, shade: u8) -> PathBuf {
            let path = self.file(name);
            let image = RgbImage::from_pixel(6, 4, Rgb([shade; 3]));
            image.save(&path).unwrap();
            path
        }

        fn raw(&self, name: &str) -> PathBuf {
            let path = self.file(name);
            std::fs::write(&path, crate::library::pairs::sample_raw(1)).unwrap();
            path
        }

        fn options(&self) -> ImportOptions {
            ImportOptions {
                source: ImportSource::Folder(self.dir.path().join("in")),
                include_subfolders: true,
                selection: None,
                destination: None,
                folder: None,
                new_folder: None,
                recreate_folders: false,
                custom_template: None,
                template: DescriptionTemplate::default(),
                combines_pairs: true,
                adjustments: None,
                keywords: Vec::new(),
                duplicates: Default::default(),
                comparison: Default::default(),
            }
        }

        fn watcher(&self, options: ImportOptions) -> Watcher {
            let mut watcher = Watcher::new(
                &self.catalog,
                options,
                WatchOptions::default(),
                Duration::ZERO,
            )
            .unwrap();
            watcher.patience = Some(Duration::ZERO);
            assert!(poll(&mut watcher).is_none());
            watcher
        }

        fn photos(&self) -> Vec<ImageRef> {
            self.catalog.list_images().unwrap()
        }
    }

    /// Look at the folder once.
    fn poll(watcher: &mut Watcher) -> Option<WatchUpdate> {
        let ready = watcher.find_ready();
        let mut updates = Vec::new();
        watcher.import(ready, &mut |update| updates.push(update));
        assert!(updates.len() < 2);
        updates.pop()
    }

    #[test]
    fn test_only_new_photos_are_imported_once() {
        let setup = Setup::new();
        setup.jpeg("old.jpg", 1);
        let mut watcher = setup.watcher(setup.options());
        assert!(poll(&mut watcher).is_none());

        std::fs::create_dir(setup.file("day")).unwrap();
        let new = setup.jpeg("day/new.jpg", 2);
        std::fs::write(setup.file("notes.txt"), "text").unwrap();
        let update = poll(&mut watcher).unwrap();
        assert_eq!((update.added, update.failed.len()), (1, 0));
        let photos = setup.photos();
        assert_eq!(photos.len(), 1);
        assert_eq!(photos[0].path, new);
        assert_eq!(update.latest, Some(photos[0].id));
        assert!(poll(&mut watcher).is_none());

        // The user removed it from the library on purpose.
        setup.catalog.remove_images(&[photos[0].id]).unwrap();
        assert!(poll(&mut watcher).is_none());
    }

    #[test]
    fn test_growing_files_are_not_imported() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        watcher.settle = Duration::from_millis(80);
        let path = setup.file("a.jpg");
        for size in 1..5 {
            std::fs::write(&path, vec![0; size]).unwrap();
            assert!(watcher.find_ready().is_empty());
            std::thread::sleep(Duration::from_millis(30));
        }
        setup.jpeg("a.jpg", 1);
        assert!(watcher.find_ready().is_empty());
        std::thread::sleep(Duration::from_millis(100));
        assert_eq!(poll(&mut watcher).unwrap().added, 1);
    }

    /// Write only a part of a photo, as if copying it pauses there. Returns the whole content.
    fn start_copying(path: &Path) -> Vec<u8> {
        let content = std::fs::read(path).unwrap();
        // The size of the photo is known already.
        std::fs::write(path, &content[..content.len() - 4]).unwrap();
        lumenark_image::photo_info(path).unwrap();
        content
    }

    #[test]
    fn test_paused_copies_are_imported_once() {
        for copies_files in [false, true] {
            let setup = Setup::new();
            let destination = setup.dir.path().join("photos");
            let options = ImportOptions {
                destination: copies_files.then(|| Destination {
                    path: destination.clone(),
                    ..Destination::default()
                }),
                ..setup.options()
            };
            let mut watcher = setup.watcher(options);
            watcher.patience = Some(Duration::from_millis(200));
            let paths = [setup.jpeg("a.jpg", 1), setup.raw("b.dng")];
            let contents = paths.each_ref().map(|path| start_copying(path));
            assert!(poll(&mut watcher).is_none());
            std::thread::sleep(Duration::from_millis(250));
            // The user learns about it, but only once.
            let update = poll(&mut watcher).unwrap();
            assert_eq!((update.added, update.failed.len()), (0, 2));
            assert!(poll(&mut watcher).is_none());
            assert!(setup.photos().is_empty());

            for (path, content) in paths.iter().zip(&contents) {
                std::fs::write(path, content).unwrap();
            }
            let update = poll(&mut watcher).unwrap();
            assert_eq!((update.added, update.failed.len()), (2, 0));
            assert!(poll(&mut watcher).is_none());
            let photos = setup.photos();
            assert_eq!(photos.len(), 2);
            for photo in photos {
                let content = std::fs::read(&photo.path).unwrap();
                assert!(contents.contains(&content));
            }
            if copies_files {
                assert_eq!(std::fs::read_dir(&destination).unwrap().count(), 2);
            }
        }
    }

    #[test]
    fn test_jpeg_waits_for_the_rest_of_its_raw_file() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        let raw = setup.raw("a.dng");
        let content = start_copying(&raw);
        let jpeg = setup.jpeg("a.jpg", 1);
        assert_eq!(poll(&mut watcher).unwrap().added, 0);
        assert!(setup.photos().is_empty());
        std::fs::write(&raw, content).unwrap();
        let update = poll(&mut watcher).unwrap();
        assert_eq!((update.added, update.combined), (1, 1));
        assert_eq!(setup.photos()[0].companion, Some(jpeg));
    }

    #[test]
    fn test_latest_photo_before_files_that_are_left_out() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        let time = SystemTime::now();
        for number in 0..=BATCH {
            let path = setup.jpeg(&format!("{number:02}.jpg"), number as u8 * 9);
            if number == BATCH {
                start_copying(&path);
            }
            let file = std::fs::File::options().append(true).open(&path).unwrap();
            let seconds = Duration::from_secs(number as u64);
            file.set_modified(time + seconds).unwrap();
        }
        let ready = watcher.find_ready();
        let mut updates = Vec::new();
        watcher.import(ready, &mut |update| updates.push(update));
        let added: usize = updates.iter().map(|update| update.added).sum();
        assert_eq!(added, BATCH);
        let latest: Vec<_> = updates.iter().filter_map(|update| update.latest).collect();
        let newest = setup.file(&format!("{:02}.jpg", BATCH - 1));
        let newest = setup.catalog.find_by_path(&newest).unwrap().unwrap().id;
        assert_eq!(latest, [newest]);
    }

    #[test]
    fn test_files_that_cannot_be_read_are_looked_at_again() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        let path = setup.jpeg("a.jpg", 1);
        let ready = watcher.find_ready();
        let hidden = setup.file("hidden");
        std::fs::rename(&path, &hidden).unwrap();
        let mut updates = Vec::new();
        watcher.import(ready, &mut |update| updates.push(update));
        assert_eq!((updates[0].added, updates[0].failed.len()), (0, 1));
        std::fs::rename(&hidden, &path).unwrap();
        let update = poll(&mut watcher).unwrap();
        assert_eq!((update.added, update.failed.len()), (1, 0));
    }

    #[test]
    fn test_time_for_other_photos_is_not_time_without_changes() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        watcher.patience = Some(Duration::from_millis(100));
        let path = setup.jpeg("a.jpg", 1);
        let mut content = std::fs::read(&path).unwrap();
        content.extend(b"a video");
        std::fs::write(&path, content).unwrap();
        let ready = watcher.find_ready();
        // As if the photos before it took this long.
        std::thread::sleep(Duration::from_millis(150));
        watcher.import(ready, &mut |_| {
            panic!("nobody knows whether it changed meanwhile")
        });
    }

    #[test]
    fn test_files_that_do_not_tell_wait_longer() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        watcher.patience = Some(Duration::from_millis(200));
        // Something follows the photo, which may be cut off.
        let path = setup.jpeg("a.jpg", 1);
        let mut content = std::fs::read(&path).unwrap();
        content.extend(b"a video");
        std::fs::write(&path, content).unwrap();
        assert!(poll(&mut watcher).is_none());
        assert!(poll(&mut watcher).is_none());
        std::thread::sleep(Duration::from_millis(250));
        assert_eq!(poll(&mut watcher).unwrap().added, 1);
    }

    #[test]
    fn test_copies() {
        let setup = Setup::new();
        let destination = setup.dir.path().join("photos");
        let options = ImportOptions {
            destination: Some(Destination {
                path: destination.clone(),
                by_date: false,
                remove_source: true,
                eject_source: false,
                project_folder: None,
            }),
            ..setup.options()
        };
        let mut watcher = setup.watcher(options);
        let source = setup.jpeg("a.jpg", 1);
        assert_eq!(poll(&mut watcher).unwrap().added, 1);
        assert_eq!(setup.photos()[0].path, destination.join("a.jpg"));
        assert!(source.exists(), "the folder is never changed");

        let raw = setup.raw("b.dng");
        assert_eq!(poll(&mut watcher).unwrap().added, 1);
        setup.jpeg("b.jpg", 2);
        let update = poll(&mut watcher).unwrap();
        assert_eq!((update.added, update.combined), (0, 1));
        assert!(raw.exists());
        assert!(destination.join("b.jpg").exists());
        assert_eq!(setup.photos().len(), 2);
    }

    #[test]
    fn test_exports_of_a_project_are_left_out() {
        let setup = Setup::new();
        let project = setup.catalog.create_project("Smith").unwrap();
        let folder = lumenark_core::ProjectFolder::new(setup.dir.path().join("in"));
        let settings = lumenark_core::ProjectSettings {
            disk_folder: Some(folder),
            ..Default::default()
        };
        let set = setup.catalog.set_project_settings(project, &settings);
        set.unwrap();
        let mut watcher = setup.watcher(setup.options());
        for folder in ["Originals", "Exports"] {
            std::fs::create_dir(setup.file(folder)).unwrap();
        }
        setup.jpeg("Exports/a.jpg", 1);
        setup.jpeg("Originals/b.jpg", 2);
        poll(&mut watcher);
        poll(&mut watcher);
        let photos = setup.photos();
        assert_eq!(photos.len(), 1);
        assert_eq!(photos[0].path, setup.file("Originals").join("b.jpg"));
    }

    #[test]
    fn test_raw_and_jpeg_arrive_in_any_order() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        let raw = setup.raw("a.dng");
        assert_eq!(poll(&mut watcher).unwrap().added, 1);
        let jpeg = setup.jpeg("a.jpg", 1);
        let update = poll(&mut watcher).unwrap();
        assert_eq!((update.added, update.combined), (0, 1));
        assert_eq!((update.latest, update.late_pairs.len()), (None, 0));
        let photos = setup.photos();
        assert_eq!(photos.len(), 1);
        assert_eq!((&photos[0].path, &photos[0].companion), (&raw, &Some(jpeg)));

        setup.jpeg("b.jpg", 2);
        assert_eq!(poll(&mut watcher).unwrap().added, 1);
        std::fs::write(setup.file("b.dng"), crate::library::pairs::sample_raw(2)).unwrap();
        let update = poll(&mut watcher).unwrap();
        assert_eq!(update.added, 1);
        let found = crate::find_pairs(&setup.catalog, &update.late_pairs).unwrap();
        assert_eq!(found.pairs.len(), 1);
        assert_eq!(update.latest, Some(found.pairs[0].raw));
    }

    #[test]
    fn test_new_photos_start_like_the_previous_one() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        watcher.copies_previous = true;
        let graph = |id| setup.catalog.get_image(id).unwrap().1;
        let adjust = |id, exposure| {
            let mut edits = graph(id);
            edits.base.light.exposure = exposure;
            setup.catalog.update_edit_graph(id, &edits).unwrap();
        };
        setup.jpeg("1.jpg", 40);
        let first = poll(&mut watcher).unwrap().latest.unwrap();
        assert_eq!(graph(first).base.light.exposure, 0.0);
        adjust(first, 1.0);

        // The JPEG of a shot, and then its RAW file.
        setup.jpeg("2.jpg", 80);
        let jpeg = poll(&mut watcher).unwrap().latest.unwrap();
        assert_eq!(graph(jpeg).base.light.exposure, 1.0);
        setup.raw("2.dng");
        let update = poll(&mut watcher).unwrap();
        let raw = update.latest.unwrap();
        let pairs = crate::find_pairs(&setup.catalog, &update.late_pairs).unwrap();
        assert!(!pairs.pairs[0].has_conflict);
        crate::combine_pairs(&setup.catalog, &pairs.pairs, crate::PairChoice::Raw).unwrap();
        assert_eq!(graph(raw).base.light.exposure, 1.0);

        adjust(raw, 2.0);
        setup.jpeg("3.jpg", 120);
        let third = poll(&mut watcher).unwrap().latest.unwrap();
        assert_eq!(graph(third).base.light.exposure, 2.0);
        setup.catalog.remove_images(&[third]).unwrap();
        setup.jpeg("4.jpg", 160);
        let fourth = poll(&mut watcher).unwrap().latest.unwrap();
        assert_eq!(graph(fourth).base.light.exposure, 2.0);
        adjust(fourth, 0.0);
        setup.jpeg("5.jpg", 200);
        let fifth = poll(&mut watcher).unwrap().latest.unwrap();
        assert_eq!(graph(fifth).base.light.exposure, 0.0);
    }

    #[test]
    fn test_jpeg_waits_for_its_raw_file() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        watcher.settle = Duration::from_millis(60);
        setup.jpeg("a.jpg", 1);
        assert!(watcher.find_ready().is_empty());
        std::thread::sleep(Duration::from_millis(70));
        setup.raw("a.dng");
        assert!(poll(&mut watcher).is_none(), "the RAW file is new");
        std::thread::sleep(Duration::from_millis(70));
        let update = poll(&mut watcher).unwrap();
        assert_eq!((update.added, update.combined), (1, 1));
        assert!(update.late_pairs.is_empty());
    }

    #[test]
    fn test_failed_photos_are_tried_again() {
        let setup = Setup::new();
        let mut watcher = setup.watcher(setup.options());
        let path = setup.file("a.jpg");
        std::fs::write(&path, "incomplete").unwrap();
        let update = poll(&mut watcher).unwrap();
        assert_eq!(update.failed.len(), 1);
        assert!(poll(&mut watcher).is_none(), "not at once");

        // Without a change of the file, for example because the drive was full.
        let Some(FileState::Failed { wait, .. }) = watcher.files.get_mut(&path) else {
            panic!("the photo should have failed");
        };
        assert_eq!(*wait, Duration::from_secs(2));
        *wait = Duration::ZERO;
        assert_eq!(poll(&mut watcher).unwrap().failed.len(), 1);

        setup.jpeg("a.jpg", 1);
        let update = poll(&mut watcher).unwrap();
        assert_eq!((update.added, update.failed.len()), (1, 0));

        let other = setup.file("b.jpg");
        std::fs::write(&other, "damaged").unwrap();
        assert_eq!(poll(&mut watcher).unwrap().failed.len(), 1);
        std::fs::remove_file(other).unwrap();
        assert!(poll(&mut watcher).unwrap().failed.is_empty());
        assert!(poll(&mut watcher).is_none());
    }

    #[test]
    fn test_folder_disappears_for_a_while() {
        let setup = Setup::new();
        setup.jpeg("old.jpg", 1);
        let mut watcher = setup.watcher(setup.options());
        let (folder, moved) = (setup.file(""), setup.dir.path().join("moved"));
        std::fs::rename(&folder, &moved).unwrap();
        assert!(poll(&mut watcher).unwrap().problem.is_some());
        assert!(poll(&mut watcher).is_none(), "reported once");
        // An empty folder is what is left of a drive on some systems.
        std::fs::create_dir(&folder).unwrap();
        assert!(poll(&mut watcher).unwrap().problem.is_none());
        std::fs::remove_dir(&folder).unwrap();
        std::fs::rename(&moved, &folder).unwrap();
        setup.jpeg("new.jpg", 2);
        assert_eq!(poll(&mut watcher).unwrap().added, 1);
        assert_eq!(setup.photos().len(), 1);
    }

    #[test]
    fn test_impossible_choices() {
        let setup = Setup::new();
        let start = |path: PathBuf| {
            let options = ImportOptions {
                source: ImportSource::Folder(path),
                ..setup.options()
            };
            WatchedFolder::start(&setup.catalog, options, WatchOptions::default(), || {})
                .map(|_| ())
        };
        let missing = start(setup.file("missing"));
        assert!(matches!(missing, Err(ServiceError::FolderMissing(_))));
        std::fs::create_dir(setup.file("DCIM")).unwrap();
        let card = start(setup.file("DCIM"));
        assert!(matches!(card, Err(ServiceError::DestinationRequired)));
    }

    #[test]
    fn test_new_files_of_a_session() {
        let setup = Setup::new();
        let (sender, changes) = channel();
        let watch = WatchOptions {
            has_complete_files: true,
            ..WatchOptions::default()
        };
        let on_change = move || sender.send(()).unwrap();
        let watched =
            WatchedFolder::start(&setup.catalog, setup.options(), watch, on_change).unwrap();
        let waker = watched.waker();
        // Only photos that appear later are new.
        std::thread::sleep(Duration::from_millis(300));
        setup.jpeg("1.jpg", 40);
        waker();
        changes.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(watched.next_update().unwrap().added, 1);

        let definition = lumenark_core::CustomFieldDefinition::new("Client", "user");
        let field = setup.catalog.create_custom_field(&definition).unwrap().id;
        let mut template = lumenark_core::CustomMetadataTemplate::new("Client");
        template.values = vec![lumenark_core::CustomTemplateValue {
            field_id: field,
            value: "Acme".into(),
        }];
        setup.catalog.create_custom_template(&template).unwrap();
        watched.change_new_photos(NewPhotoOptions {
            custom_template: Some(template.id),
            keywords: vec![vec!["Client".into()]],
            ..NewPhotoOptions::default()
        });
        setup.jpeg("2.jpg", 80);
        // Also imports the photos that were not noticed yet, although there is a waker.
        watched.finish_now();
        assert_eq!(setup.photos().len(), 2);
        let keywords = setup.catalog.keywords().unwrap();
        assert_eq!(keywords.len(), 1);
        let values = setup.catalog.all_custom_field_values().unwrap();
        assert_eq!(values.len(), 1);
        assert!(values.values().all(|values| values[&field] == "Acme"));
        waker();
    }

    #[test]
    fn test_watching_on_a_thread() {
        let setup = Setup::new();
        setup.jpeg("old.jpg", 1);
        let (sender, changes) = channel();
        let on_change = move || sender.send(()).unwrap();
        let watch = WatchOptions {
            imports_existing: true,
            ..WatchOptions::default()
        };
        let mut watched =
            WatchedFolder::start(&setup.catalog, setup.options(), watch, on_change).unwrap();
        changes.recv_timeout(Duration::from_secs(20)).unwrap();
        assert_eq!(watched.next_update().unwrap().added, 1);
        assert!(!watched.has_ended());
        watched.stop();
        let start = Instant::now();
        while !watched.has_ended() {
            assert!(start.elapsed() < Duration::from_secs(20));
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(setup.photos().len(), 1);
    }
}
