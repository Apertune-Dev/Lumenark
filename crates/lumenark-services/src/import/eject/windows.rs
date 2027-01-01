//! Ejecting with the Windows API.
//!
//! This is what Microsoft describes for removable media: lock the volume, so that no program has a file
//! open on it, dismount it, which writes everything, and eject the medium. It needs no rights of an
//! administrator for removable drives. The card reader stays.
//!
//! All Windows API calls are `unsafe` and only in this module.

#![allow(unsafe_code)] // Only calls of the Windows API, see above.

use std::ffi::c_void;
use std::fs::{File, OpenOptions};
use std::io;
use std::os::windows::io::AsRawHandle;
use std::path::{Component, Path, PathBuf, Prefix};
use std::ptr;
use std::sync::mpsc;
use std::thread::{self, sleep};
use std::time::Duration;

use tracing::warn;
use windows_sys::Win32::Storage::FileSystem::GetDriveTypeW;
use windows_sys::Win32::System::IO::DeviceIoControl;
use windows_sys::Win32::System::Ioctl::{
    FSCTL_DISMOUNT_VOLUME, FSCTL_LOCK_VOLUME, IOCTL_STORAGE_EJECT_MEDIA,
    IOCTL_STORAGE_MEDIA_REMOVAL, PREVENT_MEDIA_REMOVAL,
};

use super::{LONGEST, SystemEjector, VolumeEjector, no_reaction};
use crate::import::photo_import::CAMERA_FOLDER;

/// `DRIVE_REMOVABLE` of `GetDriveTypeW`.
const REMOVABLE: u32 = 2;

/// Other programs, such as virus scanners, often use a new card only for a moment.
const LOCK_ATTEMPTS: usize = 20;
const LOCK_PAUSE: Duration = Duration::from_millis(250);

impl VolumeEjector for SystemEjector {
    fn card_of(&self, path: &Path) -> Option<PathBuf> {
        let letter = drive_letter(path)?;
        let root = format!("{letter}:\\");
        let wide: Vec<u16> = root.encode_utf16().chain([0]).collect();
        // SAFETY: `wide` ends with a zero and lives during the call.
        let kind = unsafe { GetDriveTypeW(wide.as_ptr()) };
        let root = PathBuf::from(root);
        (kind == REMOVABLE && root.join(CAMERA_FOLDER).is_dir()).then_some(root)
    }

    fn eject(&self, card: &Path) -> io::Result<()> {
        let letter = drive_letter(card).ok_or(io::ErrorKind::InvalidInput)?;
        // Windows has no time limit for its commands.
        let (sender, result) = mpsc::channel();
        let work = move || sender.send(eject_volume(letter));
        thread::Builder::new().name("eject".into()).spawn(work)?;
        result
            .recv_timeout(LONGEST)
            .unwrap_or_else(|_| Err(no_reaction()))
    }
}

fn eject_volume(letter: char) -> io::Result<()> {
    // A file window that showed the card can have made it the current folder, which keeps it in use.
    if std::env::current_dir().is_ok_and(|folder| drive_letter(&folder) == Some(letter)) {
        std::env::set_current_dir(std::env::temp_dir())?;
    }
    // The default share mode lets other programs use it, which Windows demands for volumes.
    let mut options = OpenOptions::new();
    let volume = options
        .read(true)
        .write(true)
        .open(format!(r"\\.\{letter}:"))?;
    let mut attempts = 1;
    while let Err(e) = control(&volume, FSCTL_LOCK_VOLUME, None) {
        if attempts == LOCK_ATTEMPTS {
            return Err(e);
        }
        attempts += 1;
        sleep(LOCK_PAUSE);
    }
    control(&volume, FSCTL_DISMOUNT_VOLUME, None)?;
    // The card can be taken out from here on. Some readers cannot do the rest.
    let allow = PREVENT_MEDIA_REMOVAL {
        PreventMediaRemoval: false,
    };
    let ejected = control(&volume, IOCTL_STORAGE_MEDIA_REMOVAL, Some(&allow))
        .and_then(|()| control(&volume, IOCTL_STORAGE_EJECT_MEDIA, None));
    if let Err(e) = ejected {
        warn!(error = %e, "The card is not in use any more, but its reader cannot eject it");
    }
    Ok(())
}

fn drive_letter(path: &Path) -> Option<char> {
    match path.components().next()? {
        Component::Prefix(prefix) => match prefix.kind() {
            Prefix::Disk(letter) | Prefix::VerbatimDisk(letter) => {
                Some(char::from(letter).to_ascii_uppercase())
            }
            _ => None,
        },
        _ => None,
    }
}

/// Send a command without an answer to a volume.
fn control(volume: &File, code: u32, input: Option<&PREVENT_MEDIA_REMOVAL>) -> io::Result<()> {
    let size = input.map_or(0, |_| size_of::<PREVENT_MEDIA_REMOVAL>() as u32);
    let input = input.map_or(ptr::null(), |input| ptr::from_ref(input).cast::<c_void>());
    let mut returned = 0;
    // SAFETY: the handle is open during the call, `input` is null or valid for `size` bytes, there is
    // no output buffer, and `returned` is valid, as it must be without an `OVERLAPPED`.
    let ok = unsafe {
        DeviceIoControl(
            volume.as_raw_handle(),
            code,
            input,
            size,
            ptr::null_mut(),
            0,
            &mut returned,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_drive_letters() {
        assert_eq!(drive_letter(Path::new(r"e:\DCIM\1.jpg")), Some('E'));
        assert_eq!(drive_letter(Path::new(r"\\?\F:\DCIM")), Some('F'));
        assert_eq!(drive_letter(Path::new(r"\\server\share\DCIM")), None);
        assert_eq!(drive_letter(Path::new(r"DCIM\1.jpg")), None);
    }
}
