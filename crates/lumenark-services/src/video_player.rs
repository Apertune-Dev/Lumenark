//! Opening videos and folders in the programs that the system uses for them.

use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

use tracing::{info, warn};

use crate::error::ServiceError;
use crate::import::photo_import::is_video;

/// Programs that start the player end soon if there is none. Some of them, however, run as long as
/// the player.
const PATIENCE: Duration = Duration::from_secs(3);

/// Open a video in the default program for its format. This can take some seconds, but does not
/// wait until the player is closed.
pub fn play_video(path: &Path) -> Result<(), ServiceError> {
    // Nothing else, because the system would run programs and scripts.
    if !is_video(path) {
        return Err(ServiceError::NoPlayer(path.to_path_buf()));
    }
    if !path.is_file() {
        return Err(ServiceError::FileMissing(path.to_path_buf()));
    }
    info!(path = %path.display(), "Playing video");
    if opens(path) {
        Ok(())
    } else {
        Err(ServiceError::NoPlayer(path.to_path_buf()))
    }
}

/// Show a folder in the file manager. Creates it if it does not exist.
pub fn open_folder(path: &Path) -> Result<(), ServiceError> {
    std::fs::create_dir_all(path)?;
    info!(path = %path.display(), "Opening folder");
    if opens(path) {
        Ok(())
    } else {
        Err(ServiceError::NoFileManager(path.to_path_buf()))
    }
}

/// Open a file or folder in the program that the system uses for it.
fn opens(path: &Path) -> bool {
    open::commands(path)
        .into_iter()
        .any(|command| starts(command, PATIENCE))
}

/// Run a program, and tell whether it succeeded or is still running after some time.
fn starts(mut command: Command, patience: Duration) -> bool {
    command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    let mut child = match command.spawn() {
        Ok(child) => child,
        // Each system has only some of them.
        Err(_) => return false,
    };
    let start = Instant::now();
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return status.success(),
            Ok(None) if start.elapsed() < patience => {
                std::thread::sleep(Duration::from_millis(50));
            }
            Ok(None) => {
                forget(child);
                return true;
            }
            Err(e) => {
                warn!(error = %e, "Failed to look at the player");
                return true;
            }
        }
    }
}

/// Let the program run. Some systems keep it in their list until somebody asks for its result.
fn forget(mut child: Child) {
    std::thread::spawn(move || child.wait());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_only_videos_are_opened() {
        let dir = tempfile::tempdir().unwrap();
        let script = dir.path().join("a.sh");
        std::fs::write(&script, "").unwrap();
        let result = play_video(&script);
        assert!(matches!(result, Err(ServiceError::NoPlayer(_))));
        let result = play_video(&dir.path().join("a.mp4"));
        assert!(matches!(result, Err(ServiceError::FileMissing(_))));
    }

    #[cfg(unix)]
    #[test]
    fn test_results_of_programs() {
        let run = |script: &str, patience| {
            let mut command = Command::new("sh");
            command.args(["-c", script]);
            starts(command, patience)
        };
        let long = Duration::from_secs(20);
        assert!(run("exit 0", long));
        assert!(!run("exit 3", long));
        assert!(run("sleep 1; exit 3", Duration::from_millis(100)));
        assert!(!starts(Command::new("/no/such/program"), long));
    }
}
