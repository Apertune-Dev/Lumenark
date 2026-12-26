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
    CURRENT_VERSION, ImportFileState, ImportJobState, ImportStep, StoredImportFile, StoredImportJob,
};
use crate::error::ServiceError;
use crate::photo_import::{FailedFile, ImportOptions, check_options};

/// Name of the folder next to the catalog. The paths in it are only useful on this computer, so it
/// is not a part of backups.
const FOLDER: &str = "import-jobs";

/// The jobs that belong to a catalog.
#[derive(Debug, Clone)]
pub struct ImportJobStore {
    folder: PathBuf,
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
            match self.load_one(&path) {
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

    fn load_one(&self, path: &Path) -> Result<StoredImportJob, ServiceError> {
        let job = read(path)?;
        if self.file(job.id, "json") != path {
            return Err(ServiceError::JobDamaged(
                "it has the name of another job".into(),
            ));
        }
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
        let mut job = StoredImportJob::new(options)?;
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
    ) -> Result<ActiveJob, ServiceError> {
        if catalog.path().with_file_name(FOLDER) != self.folder {
            return Err(ServiceError::JobMissing);
        }
        let lock = self.lock(id)?;
        let mut job = self.read_locked(id)?;
        job.check_available()?;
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
        Ok(active)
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

    /// The job is locked until the file is dropped, also if the app crashes.
    fn lock(&self, id: ImportJobId) -> Result<File, ServiceError> {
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
            Ok(()) => Ok(file),
            Err(TryLockError::WouldBlock) => Err(ServiceError::JobRunning),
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
            partial.persist(self.file(job.id, "json"))?;
            // Otherwise the old file could be back after a power failure.
            #[cfg(unix)]
            File::open(&self.folder)?.sync_all()?;
            Ok(())
        };
        write().map_err(ServiceError::JobStore)
    }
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
    _lock: File,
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

    /// Record how the import ended.
    pub fn stop(
        mut self,
        state: ImportJobState,
        problem: Option<String>,
    ) -> Result<StoredImportJob, ServiceError> {
        self.job.stop(state, problem);
        self.write()?;
        Ok(self.job)
    }
}
