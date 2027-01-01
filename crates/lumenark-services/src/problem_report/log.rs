//! The logs of the last sessions, one file for each.
//!
//! A session locks its file while it runs, and writes a last line when it ends. A file that is not
//! locked and has no such line belongs to a session that crashed. This also finds crashes inside of
//! drivers and libraries of the system, which no code of the app can notice.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::panic::PanicHookInfo;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use chrono::{DateTime, NaiveDateTime, TimeDelta, Utc};

use super::{LEFT_OUT, PHOTO, last_photo, shortened, version_and_system};

/// How many sessions have a log, with the current one.
const KEPT: usize = 5;
/// A longer log is shortened to its start and its end, in bytes.
const MAX_SIZE: u64 = 4 * 1024 * 1024;
const KEPT_START: usize = 16 * 1024;
const KEPT_END: usize = 1024 * 1024;
/// The last line of a session that ended normally.
const ENDED: &str = "=== The session ended normally ===\n";
/// Added to the log of a crash after the user was asked about it.
const ASKED: &str = "=== The user was asked about this crash ===\n";
/// Bytes at the end of a file that contain these lines, if they are there.
const MARKS: u64 = 256;
/// The start of a session in the name of its file.
const NAME_FORMAT: &str = "%Y-%m-%dT%H-%M-%S%.3f";

/// The log of the current session. Logging never fails because of it: without space on the disk,
/// lines are missing.
#[derive(Debug)]
pub struct ProblemLog {
    path: PathBuf,
    /// `None` after the session has ended.
    file: Mutex<Option<LogFile>>,
}

#[derive(Debug)]
struct LogFile {
    file: File,
    size: u64,
}

/// An earlier session that did not end normally.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CrashedSession {
    path: PathBuf,
    pub started: DateTime<Utc>,
    /// Whether the user was not asked about it yet.
    pub is_new: bool,
}

impl ProblemLog {
    /// Start the log of this session in a folder, and delete those of old ones.
    pub fn start(folder: &Path) -> io::Result<Self> {
        Self::start_at(folder, Utc::now())
    }

    fn start_at(folder: &Path, now: DateTime<Utc>) -> io::Result<Self> {
        fs::create_dir_all(folder)?;
        let logs = logs(folder)?;
        for (path, _) in logs.iter().rev().skip(KEPT - 1) {
            // Another window of the app can still run.
            if !is_running(path) {
                let _ = fs::remove_file(path);
            }
        }
        let (path, file) = new_file(folder, now)?;
        // Some network drives have no locks. Then another window can take this session for a crash.
        let _ = file.try_lock();
        let log = Self {
            path,
            file: Mutex::new(Some(LogFile { file, size: 0 })),
        };
        for (name, value) in version_and_system() {
            log.append(format!("{name}: {value}\n").as_bytes());
        }
        Ok(log)
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    fn lock(&self) -> MutexGuard<'_, Option<LogFile>> {
        self.file.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn append(&self, text: &[u8]) {
        if let Some(log) = &mut *self.lock() {
            // There is no place to report that to.
            let _ = log.append(text, MAX_SIZE);
        }
    }

    /// What was logged until now.
    pub fn text(&self) -> io::Result<String> {
        match &mut *self.lock() {
            // Windows does not let anything else read a locked file.
            Some(log) => log.read(),
            None => read_log(&self.path),
        }
    }

    /// The session ends normally. What is logged after that is lost.
    pub fn end(&self) {
        self.append(ENDED.as_bytes());
        *self.lock() = None;
    }

    /// Add an error that was noticed after the end. The next session does not ask about it, because
    /// this also happens when the user logs out of the system while the app is open.
    pub fn add_after_end(&self, error: &str) {
        if self.lock().is_none()
            && let Ok(mut file) = OpenOptions::new().append(true).open(&self.path)
        {
            let _ = file.write_all(format!("{error}\n{ENDED}").as_bytes());
        }
    }

    /// The latest session before this one that did not end normally.
    pub fn last_crash(&self) -> Option<CrashedSession> {
        let logs = logs(self.path.parent()?).ok()?;
        logs.into_iter()
            .rev()
            .filter(|(path, _)| *path != self.path)
            .find_map(|(path, started)| {
                let end = end_of_stopped(&path)?;
                // It is empty for a moment when another window opens.
                let has_crashed = !end.is_empty() && !end.ends_with(ENDED);
                has_crashed.then(|| CrashedSession {
                    path,
                    started,
                    is_new: !end.ends_with(ASKED),
                })
            })
    }

    /// Log every panic of the app with its stack, in addition to what happens already.
    pub fn record_panics(self: &Arc<Self>) {
        let log = Arc::clone(self);
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            log.append(panic_text(info).as_bytes());
            previous(info);
        }));
    }
}

/// For `tracing`. Each call has one complete line.
impl Write for &ProblemLog {
    fn write(&mut self, text: &[u8]) -> io::Result<usize> {
        self.append(text);
        Ok(text.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl CrashedSession {
    pub fn text(&self) -> io::Result<String> {
        let text = read_log(&self.path)?;
        // It means nothing to those who read the log.
        Ok(text.strip_suffix(ASKED).unwrap_or(&text).to_string())
    }

    /// Do not ask about it again. Its log stays until it is too old.
    pub fn set_asked(&mut self) -> io::Result<()> {
        self.is_new = false;
        let mut file = OpenOptions::new().append(true).open(&self.path)?;
        // The crash can have cut its last line.
        file.write_all(format!("\n{ASKED}").as_bytes())
    }
}

impl LogFile {
    fn append(&mut self, text: &[u8], max_size: u64) -> io::Result<()> {
        self.file.write_all(text)?;
        self.size += text.len() as u64;
        if self.size > max_size {
            let log = self.read()?;
            let log = shortened_log(&log, KEPT_START, KEPT_END);
            self.file.set_len(0)?;
            self.file.rewind()?;
            self.size = 0;
            self.file.write_all(log.as_bytes())?;
            self.size = log.len() as u64;
        }
        Ok(())
    }

    fn read(&mut self) -> io::Result<String> {
        let mut text = Vec::new();
        self.file.rewind()?;
        let result = self.file.read_to_end(&mut text);
        self.file.seek(SeekFrom::End(0))?;
        result.map(|_| String::from_utf8_lossy(&text).into_owned())
    }
}

/// The start and the end of a log, and always the photo that is open.
fn shortened_log(log: &str, start: usize, end: usize) -> String {
    let short = shortened(log, start, end);
    if let Some(photo) = last_photo(log)
        && last_photo(&short) != Some(photo)
        && let Some((head, tail)) = short.rsplit_once(LEFT_OUT)
    {
        return format!("{head}{LEFT_OUT}{PHOTO}{photo}\n{tail}");
    }
    short.into_owned()
}

fn panic_text(info: &PanicHookInfo) -> String {
    let thread = std::thread::current();
    let message = info.payload_as_str().unwrap_or("no message");
    let place = info
        .location()
        .map(|place| format!(" at {place}"))
        .unwrap_or_default();
    format!(
        "{} PANIC in the thread {:?}{place}: {message}\n{}\n",
        Utc::now().format("%Y-%m-%dT%H:%M:%S%.6fZ"),
        thread.name().unwrap_or("without a name"),
        std::backtrace::Backtrace::force_capture()
    )
}

/// Creates the file of a session. Sessions that start at the same time get different ones, in order.
fn new_file(folder: &Path, mut now: DateTime<Utc>) -> io::Result<(PathBuf, File)> {
    loop {
        let name = format!("{}-{}.log", now.format(NAME_FORMAT), std::process::id());
        let path = folder.join(name);
        let file = OpenOptions::new()
            .create_new(true)
            .read(true)
            .write(true)
            .open(&path);
        match file {
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => now += TimeDelta::milliseconds(1),
            file => return Ok((path, file?)),
        }
    }
}

/// The logs in a folder with the start of their sessions, the oldest first.
fn logs(folder: &Path) -> io::Result<Vec<(PathBuf, DateTime<Utc>)>> {
    let mut logs = Vec::new();
    for entry in fs::read_dir(folder)? {
        let path = entry?.path();
        if let Some(started) = started(&path) {
            logs.push((path, started));
        }
    }
    logs.sort_by(|a, b| (a.1, &a.0).cmp(&(b.1, &b.0)));
    Ok(logs)
}

/// When the session of a log started. `None` for files that are not logs.
fn started(path: &Path) -> Option<DateTime<Utc>> {
    let name = path.file_name()?.to_str()?.strip_suffix(".log")?;
    let (time, _process) = name.rsplit_once('-')?;
    let time = NaiveDateTime::parse_from_str(time, NAME_FORMAT).ok()?;
    Some(time.and_utc())
}

/// Whether the session of a log runs, or may run because nobody can tell.
fn is_running(path: &Path) -> bool {
    File::open(path).is_ok_and(|file| is_locked(&file))
}

fn is_locked(file: &File) -> bool {
    match file.try_lock_shared() {
        Ok(()) | Err(TryLockError::Error(_)) => false,
        Err(TryLockError::WouldBlock) => true,
    }
}

/// The end of a log whose session does not run any more.
fn end_of_stopped(path: &Path) -> Option<String> {
    let mut file = File::open(path).ok()?;
    if is_locked(&file) {
        return None;
    }
    let size = file.metadata().ok()?.len();
    file.seek(SeekFrom::Start(size.saturating_sub(MARKS)))
        .ok()?;
    let mut end = Vec::new();
    file.read_to_end(&mut end).ok()?;
    Some(String::from_utf8_lossy(&end).into_owned())
}

fn read_log(path: &Path) -> io::Result<String> {
    Ok(String::from_utf8_lossy(&fs::read(path)?).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn time(minute: i64) -> DateTime<Utc> {
        let start: DateTime<Utc> = "2027-01-01T08:00:00Z".parse().unwrap();
        start + TimeDelta::minutes(minute)
    }

    fn files(folder: &Path) -> usize {
        fs::read_dir(folder).unwrap().count()
    }

    #[test]
    fn a_normal_end_is_not_a_crash() {
        let folder = tempfile::tempdir().unwrap();
        let first = ProblemLog::start_at(folder.path(), time(0)).unwrap();
        writeln!(&first, "Hello").unwrap();
        assert!(first.text().unwrap().ends_with("Hello\n"));
        first.end();
        writeln!(&first, "Too late").unwrap();
        assert!(first.text().unwrap().ends_with(ENDED));

        let second = ProblemLog::start_at(folder.path(), time(1)).unwrap();
        assert_eq!(second.last_crash(), None);
    }

    #[test]
    fn an_error_after_the_end_is_kept() {
        let folder = tempfile::tempdir().unwrap();
        let first = ProblemLog::start_at(folder.path(), time(0)).unwrap();
        // Logged like everything else, so it is not added a second time.
        first.add_after_end("Too early");
        assert!(!first.text().unwrap().contains("Too early"));
        first.end();
        first.add_after_end("No window");
        assert!(first.text().unwrap().contains("\nNo window\n"));
        let second = ProblemLog::start_at(folder.path(), time(1)).unwrap();
        assert_eq!(second.last_crash(), None);
    }

    #[test]
    fn a_crash_is_found_and_asked_about_once() {
        let folder = tempfile::tempdir().unwrap();
        let first = ProblemLog::start_at(folder.path(), time(0)).unwrap();
        write!(&first, "The last wor").unwrap();
        // The system closes the file of a process that crashed.
        drop(first);

        let second = ProblemLog::start_at(folder.path(), time(1)).unwrap();
        let mut crash = second.last_crash().unwrap();
        assert!(crash.is_new);
        assert_eq!(crash.started, time(0));
        assert!(crash.text().unwrap().ends_with("The last wor"));
        crash.set_asked().unwrap();
        second.end();

        // It can still be reported later.
        let third = ProblemLog::start_at(folder.path(), time(2)).unwrap();
        let crash = third.last_crash().unwrap();
        assert!(!crash.is_new);
        assert!(crash.text().unwrap().ends_with("The last wor\n"));
    }

    #[test]
    fn the_latest_crash_counts() {
        let folder = tempfile::tempdir().unwrap();
        for minute in [0, 1, 1] {
            drop(ProblemLog::start_at(folder.path(), time(minute)).unwrap());
        }
        let log = ProblemLog::start_at(folder.path(), time(2)).unwrap();
        // Two started at the same time.
        let latest = time(1) + TimeDelta::milliseconds(1);
        assert_eq!(log.last_crash().unwrap().started, latest);
    }

    #[test]
    fn another_window_is_not_a_crash() {
        let folder = tempfile::tempdir().unwrap();
        let first = ProblemLog::start_at(folder.path(), time(0)).unwrap();
        let second = ProblemLog::start_at(folder.path(), time(1)).unwrap();
        assert_eq!(second.last_crash(), None);
        // Looking at it must not take its lock.
        writeln!(&first, "Still here").unwrap();
        assert!(first.text().unwrap().ends_with("Still here\n"));
    }

    #[test]
    fn only_old_logs_are_deleted() {
        let folder = tempfile::tempdir().unwrap();
        let other = folder.path().join("notes.log");
        fs::write(&other, "Not a log").unwrap();
        let running = ProblemLog::start_at(folder.path(), time(0)).unwrap();
        for minute in 1..10 {
            ProblemLog::start_at(folder.path(), time(minute))
                .unwrap()
                .end();
        }
        assert!(other.exists());
        assert!(running.path().exists());
        assert_eq!(files(folder.path()), KEPT + 2);
    }

    #[test]
    fn a_shortened_log_keeps_the_open_photo() {
        let log = format!("{PHOTO}old\n{PHOTO}open\n{}", "a line\n".repeat(20));
        let short = shortened_log(&log, 30, 20);
        assert!(short.len() < log.len());
        assert_eq!(last_photo(&short), Some("open"));
        assert_eq!(short.matches("open").count(), 1);
        // And again
        let short = shortened_log(&format!("{short}{}", "b line\n".repeat(20)), 30, 20);
        assert_eq!(last_photo(&short), Some("open"));
        assert!(short.ends_with("b line\n"));
    }

    #[test]
    fn a_long_log_keeps_its_start_and_its_end() {
        let folder = tempfile::tempdir().unwrap();
        let log = ProblemLog::start_at(folder.path(), time(0)).unwrap();
        let line = format!("{}\n", "x".repeat(999));
        for _ in 0..(MAX_SIZE / 1000) + 100 {
            log.append(line.as_bytes());
        }
        log.append(b"The end\n");
        let text = log.text().unwrap();
        assert!(text.len() < 2 * KEPT_END);
        assert!(text.starts_with("Version: "));
        assert!(text.ends_with("x\nThe end\n"));
        assert_eq!(text.len() as u64, fs::metadata(log.path()).unwrap().len());
    }
}
