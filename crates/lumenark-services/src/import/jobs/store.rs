//! The files with the import jobs.
//!
//! Each job has a file with everything, `<id>.json`, which is replaced as a whole. While it runs,
//! changes of single files are only added to its journal, `<id>.log`, because writing thousands of
//! files again after each photo would take longer than the import. `<id>.lock` is locked while the
//! job runs, so that another window of the app does not take it for interrupted.

use std::fs::{File, OpenOptions, TryLockError};
use std::io::{ErrorKind, Seek, Write};
use std::path::{Path, PathBuf};

use lumenark_catalog::Catalog;
use lumenark_core::ImportJobId;
use serde::{Deserialize, Serialize};
use tracing::warn;

use super::{
    CURRENT_VERSION, CameraFileIdentity, ImportFileState, ImportJobState, ImportStep,
    StoredImportFile, StoredImportJob, StoredPath,
};
use crate::error::ServiceError;
use crate::import::photo_import::{FailedFile, ImportOptions, ImportSource, check_options};
use crate::import::usb_camera::StagingFolder;

/// Name of the folder next to the catalog. The paths in it are only useful on this computer, so it
/// is not a part of backups.
const FOLDER: &str = "import-jobs";

/// The jobs that belong to a catalog.
#[derive(Debug, Clone)]
pub struct ImportJobStore {
    folder: PathBuf,
}

/// A job that nobody else can change until this is dropped.
#[derive(Debug)]
struct JobLock(File);

impl Drop for JobLock {
    fn drop(&mut self) {
        // Closing the file is not enough: a program that another thread starts at this moment, such
        // as for ejecting a card, has a copy of it until it really runs, and would keep the lock.
        if let Err(e) = self.0.unlock() {
            warn!(error = %e, "Failed to unlock an import job");
        }
    }
}

/// The jobs in a store.
#[derive(Debug, Default)]
pub struct LoadedImportJobs {
    /// The newest job is the first one.
    pub jobs: Vec<StoredImportJob>,
    /// Files that are damaged, or from a newer version. They are not changed.
    pub unreadable: Vec<FailedFile>,
}

impl ImportJobStore {
    pub fn next_to(catalog: &Path) -> Self {
        Self {
            folder: catalog.with_file_name(FOLDER),
        }
    }

    /// Read all jobs. Those that were running when the app ended are interrupted from now on.
    /// Nothing starts by itself.
    pub fn load(&self) -> Result<LoadedImportJobs, ServiceError> {
        self.load_with(|path| self.load_one(path))
    }

    /// Read all jobs like [`Self::load`], but do not change any file.
    pub fn read(&self) -> Result<LoadedImportJobs, ServiceError> {
        self.load_with(|path| {
            let mut job = self.read_one(path)?;
            if job.state == ImportJobState::Running && !self.is_locked(job.id)? {
                // It could have ended since it was read.
                job = self.read_one(path)?;
                job.recover();
            }
            Ok(job)
        })
    }

    fn load_with(
        &self,
        load_one: impl Fn(&Path) -> Result<StoredImportJob, ServiceError>,
    ) -> Result<LoadedImportJobs, ServiceError> {
        let mut loaded = LoadedImportJobs::default();
        let entries = match std::fs::read_dir(&self.folder) {
            Ok(entries) => entries,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(loaded),
            Err(e) => return Err(ServiceError::JobStore(e)),
        };
        for entry in entries {
            let path = entry.map_err(ServiceError::JobStore)?.path();
            if path.extension().is_none_or(|extension| extension != "json") {
                continue;
            }
            match load_one(&path) {
                Ok(job) => loaded.jobs.push(job),
                Err(e) => {
                    warn!(path = %path.display(), error = %e, "Cannot use an import job");
                    let reason = e.to_string();
                    loaded.unreadable.push(FailedFile { path, reason });
                }
            }
        }
        loaded.jobs.sort_by_key(|job| job.created_at);
        loaded.jobs.reverse();
        Ok(loaded)
    }

    fn read_one(&self, path: &Path) -> Result<StoredImportJob, ServiceError> {
        let job = read(path)?;
        if self.file(job.id, "json") != path {
            return Err(ServiceError::JobDamaged(
                "it has the name of another job".into(),
            ));
        }
        Ok(job)
    }

    fn load_one(&self, path: &Path) -> Result<StoredImportJob, ServiceError> {
        let job = self.read_one(path)?;
        if job.state != ImportJobState::Running {
            return Ok(job);
        }
        let _lock = match self.lock(job.id) {
            Ok(lock) => lock,
            Err(ServiceError::JobRunning) => return Ok(job),
            Err(e) => return Err(e),
        };
        // It could have ended since it was read.
        let mut job = read(path)?;
        job.recover();
        if let Err(e) = self.write(&mut job) {
            warn!(error = %e, "Failed to record that an import was interrupted");
        }
        Ok(job)
    }

    /// Keep a new import, which waits for [`Self::start`].
    pub fn create(&self, options: &ImportOptions) -> Result<StoredImportJob, ServiceError> {
        check_options(options)?;
        let mut job = StoredImportJob::new(options);
        std::fs::create_dir_all(&self.folder).map_err(ServiceError::JobStore)?;
        self.write(&mut job)?;
        Ok(job)
    }

    /// Let the next start try the failed files again.
    pub fn retry_failed(&self, id: ImportJobId) -> Result<StoredImportJob, ServiceError> {
        let _lock = self.lock(id)?;
        let mut job = self.read_locked(id)?;
        job.retry_failed()?;
        self.write(&mut job)?;
        Ok(job)
    }

    /// Forget a job. Imported photos stay in the library.
    pub fn remove(&self, id: ImportJobId) -> Result<(), ServiceError> {
        let lock = self.lock(id)?;
        // Only if the import crashed. The folder can be on a drive that is not connected.
        if let Ok(job) = read(&self.file(id, "json"))
            && let Some(destination) = &job.options.destination
            && let Err(e) = StagingFolder::remove_left_over(&destination.path.0, id)
        {
            warn!(error = %e, "Failed to delete the temporary folder of an import");
        }
        for extension in ["json", "log"] {
            match std::fs::remove_file(self.file(id, extension)) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(ServiceError::JobStore(e)),
                _ => {}
            }
        }
        // Windows does not delete open files.
        drop(lock);
        let _ = std::fs::remove_file(self.file(id, "lock"));
        Ok(())
    }

    /// Forget all finished jobs except for the newest ones. Others are never forgotten.
    pub fn remove_old(&self, keep: usize) -> Result<(), ServiceError> {
        let jobs = self.load()?.jobs;
        let finished = jobs.iter().filter(|job| job.state.is_finished());
        for job in finished.skip(keep) {
            self.remove(job.id)?;
        }
        Ok(())
    }

    /// Forget all jobs, also those that cannot be read, because the catalog was replaced. Finished
    /// files could be missing in another one.
    pub(crate) fn clear(&self) -> std::io::Result<()> {
        match std::fs::remove_dir_all(&self.folder) {
            Err(e) if e.kind() != ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }

    /// Mark a job as running. `catalog` is only checked, so that a job cannot be used with the
    /// store of another catalog.
    pub(crate) fn activate(
        &self,
        catalog: &Catalog,
        id: ImportJobId,
    ) -> Result<(ActiveJob, ImportSource), ServiceError> {
        if catalog.path().with_file_name(FOLDER) != self.folder {
            return Err(ServiceError::JobMissing);
        }
        let lock = self.lock(id)?;
        let mut job = self.read_locked(id)?;
        job.check_available()?;
        let source = job.options.source.find()?;
        job.start()?;
        if job.attempts == 1
            && let Some(destination) = &job.options.destination
        {
            std::fs::create_dir_all(&destination.path.0)?;
        }
        let journal = OpenOptions::new()
            .create(true)
            // Windows cannot clear files that are opened for appending.
            .truncate(false)
            .write(true)
            .open(self.file(id, "log"))
            .map_err(ServiceError::JobStore)?;
        let mut active = ActiveJob {
            store: self.clone(),
            job,
            journal,
            current: 0,
            _lock: lock,
        };
        active.write()?;
        Ok((active, source))
    }

    /// Read a job that nobody else can change now.
    fn read_locked(&self, id: ImportJobId) -> Result<StoredImportJob, ServiceError> {
        let mut job = read(&self.file(id, "json"))?;
        job.recover();
        Ok(job)
    }

    fn file(&self, id: ImportJobId, extension: &str) -> PathBuf {
        self.folder.join(format!("{id}.{extension}"))
    }

    /// The job is locked until the result is dropped, also if the app crashes.
    fn lock(&self, id: ImportJobId) -> Result<JobLock, ServiceError> {
        if !self.file(id, "json").exists() {
            return Err(ServiceError::JobMissing);
        }
        let file = OpenOptions::new()
            .create(true)
            .truncate(false)
            .write(true)
            .open(self.file(id, "lock"))
            .map_err(ServiceError::JobStore)?;
        match file.try_lock() {
            Ok(()) => Ok(JobLock(file)),
            Err(TryLockError::WouldBlock) => Err(ServiceError::JobRunning),
            Err(TryLockError::Error(e)) => Err(ServiceError::JobStore(e)),
        }
    }

    /// Whether an import runs, without creating files.
    fn is_locked(&self, id: ImportJobId) -> Result<bool, ServiceError> {
        let file = match File::open(self.file(id, "lock")) {
            Ok(file) => file,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(ServiceError::JobStore(e)),
        };
        match file.try_lock_shared() {
            Ok(()) => {
                drop(JobLock(file));
                Ok(false)
            }
            Err(TryLockError::WouldBlock) => Ok(true),
            Err(TryLockError::Error(e)) => Err(ServiceError::JobStore(e)),
        }
    }

    /// Replace the file of a job. Its journal is outdated afterwards.
    fn write(&self, job: &mut StoredImportJob) -> Result<(), ServiceError> {
        job.revision += 1;
        let write = || {
            let content = serde_json::to_vec(job)?;
            let mut partial = tempfile::NamedTempFile::new_in(&self.folder)?;
            partial.write_all(&content)?;
            partial.as_file().sync_all()?;
            persist(partial, &self.file(job.id, "json"))?;
            // Otherwise the old file could be back after a power failure.
            #[cfg(unix)]
            File::open(&self.folder)?.sync_all()?;
            Ok(())
        };
        write().map_err(ServiceError::JobStore)
    }
}

/// Windows does not replace a file while another program reads it, which takes only a moment.
fn persist(mut partial: tempfile::NamedTempFile, path: &Path) -> std::io::Result<()> {
    let mut attempts = 50;
    loop {
        attempts -= 1;
        match partial.persist(path) {
            Ok(_) => return Ok(()),
            Err(e) if attempts > 0 && e.error.kind() == ErrorKind::PermissionDenied => {
                partial = e.file;
                std::thread::sleep(std::time::Duration::from_millis(10));
            }
            Err(e) => return Err(e.error),
        }
    }
}

/// Create and run an import.
#[cfg(test)]
pub(crate) fn run_new(
    catalog: &Catalog,
    options: &ImportOptions,
) -> Result<StoredImportJob, ServiceError> {
    let store = ImportJobStore::next_to(catalog.path());
    let run = store.start(catalog, store.create(options)?.id)?;
    run.run(&Default::default())
}

/// A line of the journal: the new state of a file.
#[derive(Serialize, Deserialize)]
struct JournalLine {
    revision: u64,
    index: usize,
    state: ImportFileState,
    attempts: u32,
}

/// Read a job with the changes in its journal.
fn read(path: &Path) -> Result<StoredImportJob, ServiceError> {
    let content = std::fs::read(path).map_err(|e| match e.kind() {
        ErrorKind::NotFound => ServiceError::JobMissing,
        _ => ServiceError::JobStore(e),
    })?;
    let mut job = parse(&content)?;
    match std::fs::read(path.with_extension("log")) {
        Ok(journal) => apply_journal(&mut job, &journal),
        Err(e) if e.kind() == ErrorKind::NotFound => {}
        Err(e) => return Err(ServiceError::JobStore(e)),
    }
    Ok(job)
}

fn parse(content: &[u8]) -> Result<StoredImportJob, ServiceError> {
    #[derive(Deserialize)]
    struct Header {
        version: u32,
    }
    let damaged = |e: serde_json::Error| ServiceError::JobDamaged(e.to_string());
    // The rest of another version could look different.
    let Header { version } = serde_json::from_slice(content).map_err(damaged)?;
    match version {
        CURRENT_VERSION => serde_json::from_slice(content).map_err(damaged),
        // Version 1 has no files source. Reading it unchanged and stamping the current version
        // upgrades it.
        1 => {
            let mut job: StoredImportJob = serde_json::from_slice(content).map_err(damaged)?;
            job.version = CURRENT_VERSION;
            Ok(job)
        }
        _ => Err(ServiceError::JobVersion(version)),
    }
}

fn apply_journal(job: &mut StoredImportJob, journal: &[u8]) {
    let Some(files) = &mut job.files else {
        return;
    };
    for line in journal.split(|byte| *byte == b'\n') {
        // The last line can be incomplete. What it says has not been done then.
        let Ok(line) = serde_json::from_slice::<JournalLine>(line) else {
            continue;
        };
        if line.revision == job.revision
            && let Some(file) = files.get_mut(line.index)
        {
            file.state = line.state;
            file.attempts = line.attempts;
        }
    }
}

/// A job that runs now.
pub(crate) struct ActiveJob {
    store: ImportJobStore,
    job: StoredImportJob,
    journal: File,
    /// The file that is imported now.
    current: usize,
    _lock: JobLock,
}

impl ActiveJob {
    pub fn job(&self) -> &StoredImportJob {
        &self.job
    }

    /// Set the files that were found at the source.
    pub fn set_files(
        &mut self,
        files: Vec<PathBuf>,
        unsupported: usize,
        unreadable: Vec<FailedFile>,
    ) -> Result<(), ServiceError> {
        self.job.set_files(files);
        self.job.unsupported = unsupported;
        self.job.unreadable = unreadable.into_iter().map(Into::into).collect();
        self.write()
    }

    /// Remember which files on the camera are meant, as far as that is not known yet.
    pub fn identify_files(
        &mut self,
        identity: impl Fn(&Path) -> Option<CameraFileIdentity>,
    ) -> Result<(), ServiceError> {
        let mut is_changed = false;
        for file in self.job.files.iter_mut().flatten() {
            if file.identity.is_none() {
                file.identity = identity(&file.path.0);
                is_changed |= file.identity.is_some();
            }
        }
        if is_changed { self.write() } else { Ok(()) }
    }

    fn write(&mut self) -> Result<(), ServiceError> {
        self.store.write(&mut self.job)?;
        // Not before, because the old file needs it.
        let cleared = self.journal.set_len(0);
        let cleared = cleared.and_then(|()| self.journal.rewind());
        cleared.map_err(ServiceError::JobStore)
    }

    fn file(&mut self) -> Result<&mut StoredImportFile, ServiceError> {
        let files = self.job.files.as_mut();
        let file = files.and_then(|files| files.get_mut(self.current));
        file.ok_or(ServiceError::JobMissing)
    }

    /// Start with a file. What is known from an earlier attempt stays.
    pub fn begin(&mut self, index: usize) -> Result<Option<ImportStep>, ServiceError> {
        self.current = index;
        let file = self.file()?;
        file.attempts += 1;
        let step = file.state.step().cloned();
        self.set_state(ImportFileState::Running { step: step.clone() }, false)?;
        Ok(step)
    }

    /// Record what is done next with the current file. It must not be done if this fails.
    pub fn next_step(&mut self, step: ImportStep) -> Result<(), ServiceError> {
        self.set_state(ImportFileState::Running { step: Some(step) }, true)
    }

    /// If this gets lost, the last step is checked again.
    pub fn finish_file(&mut self, state: ImportFileState) -> Result<(), ServiceError> {
        self.set_state(state, false)
    }

    /// The last step of the current file.
    pub fn step(&mut self) -> Result<Option<ImportStep>, ServiceError> {
        Ok(self.file()?.state.step().cloned())
    }

    fn set_state(&mut self, state: ImportFileState, is_synced: bool) -> Result<(), ServiceError> {
        let (revision, index) = (self.job.revision, self.current);
        let file = self.file()?;
        file.state = state;
        let line = JournalLine {
            revision,
            index,
            state: file.state.clone(),
            attempts: file.attempts,
        };
        let mut write = || {
            let mut line = serde_json::to_vec(&line)?;
            line.push(b'\n');
            self.journal.write_all(&line)?;
            if is_synced {
                self.journal.sync_data()?;
            }
            Ok(())
        };
        write().map_err(ServiceError::JobStore)
    }

    #[cfg(test)]
    pub fn replace_journal(&mut self, journal: File) {
        self.journal = journal;
    }

    /// Record which memory cards were ejected after the end, and which not.
    pub fn set_ejected(
        &mut self,
        ejected: Vec<PathBuf>,
        failed: Vec<FailedFile>,
    ) -> Result<(), ServiceError> {
        self.job.ejected = ejected.into_iter().map(StoredPath).collect();
        self.job.not_ejected = failed.into_iter().map(Into::into).collect();
        self.write()
    }

    /// Record how the import ended.
    pub fn end(
        &mut self,
        state: ImportJobState,
        problem: Option<String>,
    ) -> Result<(), ServiceError> {
        self.job.stop(state, problem);
        self.write()
    }

    pub fn into_job(self) -> StoredImportJob {
        self.job
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A program that starts at this moment has such a copy for a short time.
    #[test]
    fn test_a_job_is_free_although_somebody_has_a_copy_of_its_lock() {
        let dir = tempfile::tempdir().unwrap();
        let store = ImportJobStore {
            folder: dir.path().to_path_buf(),
        };
        let id = ImportJobId::new();
        std::fs::write(store.file(id, "json"), "").unwrap();

        let lock = store.lock(id).unwrap();
        let _copy = lock.0.try_clone().unwrap();
        assert!(matches!(store.lock(id), Err(ServiceError::JobRunning)));
        drop(lock);
        store.lock(id).unwrap();
    }
}
