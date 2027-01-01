//! Ejecting with the tools of Linux and macOS.

use std::fs::File;
use std::io::{self, Read, Seek};
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant};

#[cfg(not(target_os = "macos"))]
use tracing::{debug, warn};

use super::{LONGEST, SystemEjector, VolumeEjector, no_reaction};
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
        (is_drive && card.join(CAMERA_FOLDER).is_dir() && is_removable(card))
            .then(|| card.to_path_buf())
    }

    /// Unmounting writes everything to the card. `diskutil eject` would take other volumes of the same
    /// disk away as well.
    #[cfg(target_os = "macos")]
    fn eject(&self, card: &Path) -> io::Result<()> {
        run(Command::new(DISKUTIL).arg("unmount").arg(card)).map(drop)
    }

    /// Unmounting writes everything to the card. Turning off the drive as well would take the whole
    /// card reader away.
    #[cfg(not(target_os = "macos"))]
    fn eject(&self, card: &Path) -> io::Result<()> {
        let start = Instant::now();
        // Only known while it is mounted.
        let device = device_of(card);
        unmount(card, device.as_ref())?;
        let Ok(device) = device else {
            return Ok(());
        };
        // Everything is written, so the card can be taken out even if its reader cannot eject it.
        let rest = LONGEST.saturating_sub(start.elapsed());
        match super::udisks::eject_medium(&device, rest) {
            Ok(true) => {}
            Ok(false) => debug!(device = %device.display(), "The drive cannot eject its medium"),
            Err(e) => {
                warn!(device = %device.display(), error = %e, "Unmounted a card, but could not eject it");
            }
        }
        Ok(())
    }
}

#[cfg(not(target_os = "macos"))]
fn unmount(card: &Path, device: Result<&PathBuf, &io::Error>) -> io::Result<()> {
    let with_udisks = match device {
        Ok(device) => {
            let mut command = Command::new("udisksctl");
            command.args(["unmount", "--no-user-interaction", "--block-device"]);
            run(command.arg(device))
        }
        Err(e) => Err(io::Error::new(e.kind(), e.to_string())),
    };
    let Err(problem) = with_udisks else {
        return Ok(());
    };
    if problem.kind() == io::ErrorKind::TimedOut {
        return Err(problem);
    }
    // For systems without UDisks, and drives in `/etc/fstab`.
    match (run(Command::new("umount").arg(card)), problem.kind()) {
        (Ok(_), _) => Ok(()),
        (Err(other), io::ErrorKind::NotFound) => Err(other),
        (Err(_), _) => Err(problem),
    }
}

fn is_mount_point(path: &Path) -> bool {
    let device = |path: &Path| path.metadata().map(|metadata| metadata.dev());
    let (Some(parent), Ok(own)) = (path.parent(), device(path)) else {
        return true;
    };
    device(parent).is_ok_and(|parent| parent != own)
}

#[cfg(target_os = "macos")]
const DISKUTIL: &str = "/usr/sbin/diskutil";

/// Whether a volume is a card or an external drive, and not a fixed disk.
#[cfg(target_os = "macos")]
fn is_removable(card: &Path) -> bool {
    let info = run(Command::new(DISKUTIL).args(["info", "-plist"]).arg(card));
    info.is_ok_and(|info| is_removable_disk(&info))
}

/// `info` is the property list of `diskutil info`. It counts card readers inside of a computer as
/// internal, but their cards as removable.
#[cfg(target_os = "macos")]
fn is_removable_disk(info: &str) -> bool {
    let is_set = |key: &str| {
        let value = info.split_once(&format!("<key>{key}</key>"));
        value.is_some_and(|(_, value)| value.trim_start().starts_with("<true/>"))
    };
    is_set("RemovableMediaOrExternalDevice") || is_set("RemovableMedia") || is_set("Ejectable")
}

/// Whether a volume is a card or an external drive, and not a fixed disk.
#[cfg(not(target_os = "macos"))]
fn is_removable(card: &Path) -> bool {
    let Ok(metadata) = card.metadata() else {
        return false;
    };
    let (major, minor) = (
        rustix::fs::major(metadata.dev()),
        rustix::fs::minor(metadata.dev()),
    );
    // Shares in a network have none.
    let device = Path::new(&format!("/sys/dev/block/{major}:{minor}")).canonicalize();
    device.is_ok_and(|device| is_removable_disk(&device))
}

/// `device` is the folder of the kernel for a disk, or for a partition, which is inside of its disk.
#[cfg(not(target_os = "macos"))]
fn is_removable_disk(device: &Path) -> bool {
    let is_partition = device.join("partition").exists();
    let disk = device.parent().filter(|_| is_partition).unwrap_or(device);
    let is = |file: &str, expected: &str| {
        std::fs::read_to_string(disk.join(file)).is_ok_and(|text| text.trim() == expected)
    };
    let starts = |name: &std::ffi::OsStr, with: &str| name.to_string_lossy().starts_with(with);
    // Some card readers say that they are fixed, but not where they are connected. Card readers inside of a
    // computer have the type of the card. Disk images are not removable either.
    is("removable", "1")
        || disk.iter().any(|folder| starts(folder, "usb"))
        || is("device/type", "SD")
        || disk.file_name().is_some_and(|name| starts(name, "loop"))
}

/// The device file of a drive, such as `/dev/sdb1`.
#[cfg(not(target_os = "macos"))]
fn device_of(card: &Path) -> io::Result<PathBuf> {
    let device = card.metadata()?.dev();
    let (major, minor) = (rustix::fs::major(device), rustix::fs::minor(device));
    Path::new(&format!("/dev/block/{major}:{minor}")).canonicalize()
}

/// Run a command. Returns its output, or fails with what it says.
fn run(command: &mut Command) -> io::Result<String> {
    run_for(command, LONGEST)
}

fn run_for(command: &mut Command, longest: Duration) -> io::Result<String> {
    // Details are in English everywhere. Files cannot fill up and block the command, as pipes can.
    let (mut output, mut errors) = (tempfile::tempfile()?, tempfile::tempfile()?);
    command
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stdout(output.try_clone()?)
        .stderr(errors.try_clone()?);
    let mut child = command.spawn()?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > longest {
            // Not waiting for it, because the system may not be able to end it either.
            let _ = child.kill();
            return Err(no_reaction());
        }
        sleep(Duration::from_millis(20));
    };
    let (output, errors) = (read(&mut output)?, read(&mut errors)?);
    if status.success() {
        return Ok(output);
    }
    let text = [errors, output].into_iter().find(|text| !text.is_empty());
    Err(io::Error::other(text.unwrap_or_else(|| status.to_string())))
}

/// What a command wrote into a file.
fn read(file: &mut File) -> io::Result<String> {
    let mut text = Vec::new();
    file.rewind()?;
    file.read_to_end(&mut text)?;
    Ok(String::from_utf8_lossy(&text).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_problems_of_commands() {
        let shell = |script: &str| run(Command::new("sh").args(["-c", script]));
        assert_eq!(shell("echo done").unwrap(), "done");
        let slow = run_for(Command::new("sleep").arg("30"), Duration::from_millis(50));
        assert_eq!(slow.unwrap_err().kind(), io::ErrorKind::TimedOut);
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

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn test_fixed_disks_are_not_removable() {
        let dir = tempfile::tempdir().unwrap();
        let disk = |path: &str, files: &[(&str, &str)]| {
            let folder = dir.path().join(path);
            for (file, text) in files {
                let file = folder.join(file);
                std::fs::create_dir_all(file.parent().unwrap()).unwrap();
                std::fs::write(file, text).unwrap();
            }
            folder
        };
        let fixed = disk("pci/ata1/block/sda", &[("removable", "0\n")]);
        assert!(!is_removable_disk(&fixed));
        let partition = disk("pci/ata1/block/sda/sda1", &[("partition", "1\n")]);
        assert!(!is_removable_disk(&partition));
        let memory = [("removable", "0\n"), ("device/type", "MMC\n")];
        assert!(!is_removable_disk(&disk("soc/block/mmcblk0", &memory)));

        disk("pci/ata2/block/sdb", &[("removable", "1\n")]);
        let card = disk("pci/ata2/block/sdb/sdb1", &[("partition", "1\n")]);
        assert!(is_removable_disk(&card));
        let card = disk("pci/usb1/1-2/block/sdc", &[("removable", "0\n")]);
        assert!(is_removable_disk(&card));
        let card = [("removable", "0\n"), ("device/type", "SD\n")];
        assert!(is_removable_disk(&disk("pci/block/mmcblk1", &card)));
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn test_the_disk_of_the_system_is_not_removable() {
        assert!(!is_removable(Path::new("/")));
        let info = "<key>Ejectable</key>\n\t<false/>\n\t<key>RemovableMedia</key>\n\t<true/>";
        assert!(is_removable_disk(info));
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
        // Unmounting leaves the disk image attached.
        let attached = run(Command::new("/usr/bin/hdiutil").arg("info")).unwrap();
        let after = attached.split_once(image.to_str().unwrap()).unwrap().1;
        let disk = after
            .split_whitespace()
            .find(|word| word.starts_with("/dev/disk"));
        run(Command::new("/usr/bin/hdiutil").args(["detach", disk.unwrap()])).unwrap();
    }
}
