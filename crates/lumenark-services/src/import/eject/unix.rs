//! Ejecting with the tools of Linux and macOS.

use std::io;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::{SystemEjector, VolumeEjector};
use crate::import::photo_import::{CAMERA_FOLDER, DRIVE_FOLDERS};

impl VolumeEjector for SystemEjector {
    fn card_of(&self, path: &Path) -> Option<PathBuf> {
        // Files that were moved are missing, but not the card.
        let found = path.ancestors().find_map(|path| path.canonicalize().ok())?;
        let card = found.ancestors().find(|path| is_mount_point(path))?;
        // Not the disk of the system, even if it has such a folder.
        let is_drive = DRIVE_FOLDERS
            .iter()
            .any(|folder| card != Path::new(folder) && card.starts_with(folder));
        (is_drive && card.join(CAMERA_FOLDER).is_dir()).then(|| card.to_path_buf())
    }

    #[cfg(target_os = "macos")]
    fn eject(&self, card: &Path) -> io::Result<()> {
        run(Command::new("/usr/sbin/diskutil").arg("eject").arg(card))
    }

    /// Unmounting writes everything to the card. Turning off the drive as well would take the whole
    /// card reader away.
    #[cfg(not(target_os = "macos"))]
    fn eject(&self, card: &Path) -> io::Result<()> {
        let with_udisks = device_of(card).and_then(|device| {
            let mut command = Command::new("udisksctl");
            command.args(["unmount", "--no-user-interaction", "--block-device"]);
            run(command.arg(device))
        });
        let Err(problem) = with_udisks else {
            return Ok(());
        };
        // For systems without UDisks, and drives in `/etc/fstab`.
        run(Command::new("umount").arg(card)).map_err(|other| match problem.kind() {
            io::ErrorKind::NotFound => other,
            _ => problem,
        })
    }
}

fn is_mount_point(path: &Path) -> bool {
    let device = |path: &Path| path.metadata().map(|metadata| metadata.dev());
    let (Some(parent), Ok(own)) = (path.parent(), device(path)) else {
        return true;
    };
    device(parent).is_ok_and(|parent| parent != own)
}

/// The device file of a drive, such as `/dev/sdb1`.
#[cfg(not(target_os = "macos"))]
fn device_of(card: &Path) -> io::Result<PathBuf> {
    let device = card.metadata()?.dev();
    let (major, minor) = (rustix::fs::major(device), rustix::fs::minor(device));
    Path::new(&format!("/dev/block/{major}:{minor}")).canonicalize()
}

/// Run a command, and fail with what it says.
fn run(command: &mut Command) -> io::Result<()> {
    // Details are in English everywhere.
    let output = command.env("LC_ALL", "C").output()?;
    if output.status.success() {
        return Ok(());
    }
    let text = [output.stderr, output.stdout]
        .iter()
        .map(|text| String::from_utf8_lossy(text).trim().to_string())
        .find(|text| !text.is_empty());
    Err(io::Error::other(
        text.unwrap_or_else(|| output.status.to_string()),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_problems_of_commands() {
        let shell = |script: &str| run(Command::new("sh").args(["-c", script]));
        assert!(shell("echo done").is_ok());
        let error = |script| shell(script).unwrap_err().to_string();
        assert_eq!(error("echo out; echo ' busy ' >&2; exit 1"), "busy");
        assert_eq!(error("echo out; exit 1"), "out");
        assert!(error("exit 3").contains('3'));
        let missing = run(&mut Command::new("/no/such/program")).unwrap_err();
        assert_eq!(missing.kind(), io::ErrorKind::NotFound);
    }

    #[test]
    fn test_mount_points() {
        assert!(is_mount_point(Path::new("/")));
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("folder");
        std::fs::create_dir(&folder).unwrap();
        assert!(!is_mount_point(&folder));
    }

    /// A real volume, because macOS lets every user create one.
    #[cfg(target_os = "macos")]
    #[test]
    fn test_eject_a_disk_image() {
        let dir = tempfile::tempdir().unwrap();
        let image = dir.path().join("card.dmg");
        let name = format!("LUM{}", std::process::id() % 100_000);
        let mut create = Command::new("/usr/bin/hdiutil");
        create.args(["create", "-size", "8m", "-fs", "MS-DOS", "-volname", &name]);
        run(create.arg(&image)).unwrap();
        run(Command::new("/usr/bin/hdiutil").arg("attach").arg(&image)).unwrap();
        let card = Path::new("/Volumes").join(&name);
        assert_eq!(SystemEjector.card_of(&card), None, "it has no photos");

        let photos = card.join("DCIM/100TEST");
        std::fs::create_dir_all(&photos).unwrap();
        let moved = photos.join("moved.jpg");
        assert_eq!(SystemEjector.card_of(&moved), Some(card.clone()));
        SystemEjector.eject(&card).unwrap();
        assert!(!card.exists());
        assert_eq!(SystemEjector.card_of(&moved), None);
    }
}
