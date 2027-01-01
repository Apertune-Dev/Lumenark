//! Reading photos from cameras and phones that are connected by USB (ADR-017).
//!
//! These do not appear as a drive. They are asked for files with MTP or PTP.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Duration;

use chrono::{Local, NaiveDate, NaiveDateTime};
use lumenark_core::ImportJobId;
use mtp_rs::mtp::{ByteRange, DateTime, MtpDevice, ObjectInfo, Storage};
use pollster::block_on;
use tracing::warn;

use crate::error::ServiceError;
use crate::import::jobs::{CameraFileIdentity, StoredCamera};
use crate::import::photo_import::{
    CAMERA_FOLDER, FailedFile, ImportProgress, VIDEO_FOLDER, is_camera_data, is_video,
};
use crate::import::photo_import::{Reached, reached};

/// How long to wait for a camera to stop sending a file.
const CANCEL_TIMEOUT: Duration = Duration::from_secs(2);

/// A camera or phone that is connected by USB.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct UsbCamera {
    pub name: String,
    /// Where it is plugged in.
    pub(crate) location: u64,
    pub(crate) vendor_id: u16,
    pub(crate) product_id: u16,
    /// Not every camera has one.
    pub(crate) serial: Option<String>,
}

impl UsbCamera {
    /// Find a camera of an earlier import, also if it is plugged in somewhere else now.
    pub(crate) fn find(stored: &StoredCamera) -> Result<Self, ServiceError> {
        recognize(stored, find_usb_cameras())
    }

    /// Whether something is still plugged in where the camera was.
    pub(crate) fn is_connected(&self) -> bool {
        let mut cameras = find_usb_cameras().into_iter();
        cameras.any(|camera| camera.location == self.location)
    }

    /// Tell the user about files and folders that the camera did not describe.
    pub(crate) fn unreadable_files(&self, count: usize) -> Option<FailedFile> {
        (count > 0).then(|| FailedFile {
            path: PathBuf::from(&self.name),
            reason: format!("The camera could not describe {count} files or folders"),
        })
    }
}

/// Cameras and phones that are connected by USB now. Memory cards and cameras that
/// appear as a drive are not included.
#[cfg(not(test))]
pub(crate) fn find_usb_cameras() -> Vec<UsbCamera> {
    let devices = MtpDevice::list_devices().unwrap_or_else(|e| {
        warn!(error = %e, "Failed to look for USB cameras");
        Vec::new()
    });
    devices
        .into_iter()
        .map(|device| {
            let name = device.product.or(device.manufacturer);
            UsbCamera {
                name: name.unwrap_or_else(|| "USB camera".to_string()),
                location: device.location_id,
                vendor_id: device.vendor_id,
                product_id: device.product_id,
                serial: device
                    .serial_number
                    .filter(|serial| !serial.trim().is_empty()),
            }
        })
        .collect()
}

/// Find the camera that an import used. Its name stays the same, because it is a part of the paths
/// of the import.
fn recognize(stored: &StoredCamera, cameras: Vec<UsbCamera>) -> Result<UsbCamera, ServiceError> {
    let is_same = |camera: &UsbCamera| match &stored.serial {
        // The product can depend on the USB mode that is set in the camera.
        Some(_) => (camera.vendor_id, &camera.serial) == (stored.vendor_id, &stored.serial),
        None => {
            camera.serial.is_none()
                && (camera.vendor_id, camera.product_id) == (stored.vendor_id, stored.product_id)
        }
    };
    let mut found = cameras.into_iter().filter(is_same);
    let name = stored.name.clone();
    match (found.next(), found.next()) {
        (None, _) => Err(ServiceError::CameraMissing(name)),
        (Some(camera), None) => Ok(UsbCamera { name, ..camera }),
        _ => Err(ServiceError::CameraAmbiguous(name)),
    }
}

/// A file on a camera.
pub(crate) struct CameraFile {
    storage: usize,
    object: ObjectInfo,
    /// Names of the folders that contain it.
    pub folders: Vec<String>,
}

impl CameraFile {
    pub fn name(&self) -> &str {
        &self.object.filename
    }

    pub fn size(&self) -> u64 {
        self.object.size
    }

    /// When the photo was taken, unless the camera changed the file later.
    pub fn time(&self) -> Option<NaiveDateTime> {
        let time = self.object.modified.or(self.object.created)?;
        Some(local_time(time)?.naive_local())
    }

    /// What tells the file from another one with the same path.
    pub fn identity(&self) -> CameraFileIdentity {
        let time = self.object.modified.or(self.object.created);
        CameraFileIdentity {
            size: self.object.size,
            time: time.map(|time| {
                let DateTime {
                    year, month, day, ..
                } = time;
                let (hour, minute, second) = (time.hour, time.minute, time.second);
                format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}")
            }),
        }
    }

    /// Where the file is, for the user. Different for each file, also if two memory cards have
    /// the same names.
    pub fn display_path(&self, camera: &UsbCamera) -> PathBuf {
        let mut path = PathBuf::from(&camera.name);
        if self.storage > 0 {
            path.push(format!("Card {}", self.storage + 1));
        }
        path.extend(&self.folders);
        path.join(self.name())
    }
}

/// An open connection to a camera. Other programs cannot use it meanwhile.
pub(crate) struct CameraConnection {
    #[cfg(test)]
    name: String,
    storages: Vec<Storage>,
    /// Closes the connection when it is dropped.
    _device: MtpDevice,
}

impl CameraConnection {
    pub fn open(camera: &UsbCamera) -> Result<Self, ServiceError> {
        let device = block_on(MtpDevice::open_by_location(camera.location))?;
        let storages = block_on(device.storages())?;
        if storages.is_empty() {
            return Err(ServiceError::CameraLocked);
        }
        Ok(Self {
            #[cfg(test)]
            name: camera.name.clone(),
            storages,
            _device: device,
        })
    }

    /// Find all files in the folders for photos, sorted by path. Without such a
    /// folder, all files on the camera. Also finds videos in the folder that some cameras have for
    /// them.
    ///
    /// Also returns the paths of files and folders that could not be read.
    pub fn find_files(
        &self,
        progress: &ImportProgress,
    ) -> Result<(Vec<CameraFile>, usize), ServiceError> {
        let mut files = Vec::new();
        let mut unreadable = 0;
        for (index, storage) in self.storages.iter().enumerate() {
            let root = block_on(storage.collect_objects(None))?;
            unreadable += root.skipped.len();
            let is_camera_folder = |object: &ObjectInfo| {
                object.is_folder() && object.filename.eq_ignore_ascii_case(CAMERA_FOLDER)
            };
            let has_camera_folder = root.objects.iter().any(is_camera_folder);
            let mut next: Vec<(Vec<String>, ObjectInfo)> = root
                .objects
                .into_iter()
                .filter(|object| {
                    let is_wanted = is_camera_folder(object)
                        || object.is_folder() && object.filename.eq_ignore_ascii_case(VIDEO_FOLDER);
                    !has_camera_folder || is_wanted
                })
                .map(|object| (Vec::new(), object))
                .collect();
            while let Some((folders, object)) = next.pop() {
                if progress.is_cancelled() {
                    return Err(ServiceError::Cancelled);
                }
                // Hidden folders have previews and deleted photos.
                if object.filename.starts_with('.') {
                    continue;
                }
                let top = folders.first();
                let is_for_videos = has_camera_folder
                    && top.is_some_and(|name| name.eq_ignore_ascii_case(VIDEO_FOLDER));
                if object.is_file() {
                    if is_for_videos && !is_video(Path::new(&object.filename)) {
                        continue;
                    }
                    files.push(CameraFile {
                        storage: index,
                        object,
                        folders,
                    });
                    continue;
                }
                let parent = folders.last().map_or("", String::as_str);
                if is_camera_data(parent.as_ref(), object.filename.as_ref()) {
                    continue;
                }
                let content = block_on(storage.collect_objects(Some(object.handle)))?;
                unreadable += content.skipped.len();
                let mut folders = folders;
                folders.push(object.filename);
                let content = content.objects.into_iter();
                next.extend(content.map(|object| (folders.clone(), object)));
            }
        }
        files.sort_by(|a, b| {
            let key = |file: &CameraFile| (file.storage, file.folders.clone());
            key(a).cmp(&key(b)).then_with(|| a.name().cmp(b.name()))
        });
        Ok((files, unreadable))
    }

    /// Get the small picture that the camera has made for a photo.
    pub fn thumbnail(&self, file: &CameraFile) -> Result<Vec<u8>, ServiceError> {
        let storage = &self.storages[file.storage];
        let preview = block_on(storage.thumbnail(file.object.handle));
        #[cfg(test)]
        let preview = preview.or_else(|e| self.simulated_preview(file).ok_or(e));
        Ok(preview?)
    }

    /// Copy a file from the camera to a new file in `folder`.
    pub fn download(
        &self,
        file: &CameraFile,
        folder: &Path,
        progress: &ImportProgress,
    ) -> Result<PathBuf, ServiceError> {
        let path = folder.join(safe_file_name(file.name()));
        let mut copy = std::fs::File::create_new(&path)?;
        self.read(file, progress, |bytes| copy.write_all(bytes))?;
        // Used as capture time if the file itself has none.
        let time = file.object.modified.or(file.object.created);
        if let Some(time) = time.and_then(local_time) {
            let _ = copy.set_modified(time.into());
        }
        Ok(path)
    }

    /// Read a file from the camera again and calculate its hash.
    pub fn hash(
        &self,
        file: &CameraFile,
        progress: &ImportProgress,
    ) -> Result<String, ServiceError> {
        let mut hasher = blake3::Hasher::new();
        self.read(file, progress, |bytes| {
            hasher.update(bytes);
            Ok(())
        })?;
        Ok(hasher.finalize().to_hex().to_string())
    }

    fn read(
        &self,
        file: &CameraFile,
        progress: &ImportProgress,
        mut use_bytes: impl FnMut(&[u8]) -> std::io::Result<()>,
    ) -> Result<(), ServiceError> {
        let storage = &self.storages[file.storage];
        block_on(async {
            let mut download = storage
                .download(file.object.handle, ByteRange::Full)
                .await?;
            while let Some(bytes) = download.next_chunk().await {
                reached(Reached::Reading);
                let result = if progress.is_cancelled() {
                    Err(ServiceError::Cancelled)
                } else {
                    use_bytes(&bytes?).map_err(ServiceError::from)
                };
                if result.is_err() {
                    // Otherwise the camera would not answer the next request.
                    if let Err(e) = download.cancel(CANCEL_TIMEOUT).await {
                        warn!(error = %e, "Failed to stop a download");
                    }
                    return result;
                }
            }
            if download.bytes_received() == download.size() {
                Ok(())
            } else {
                Err(ServiceError::DamagedCopy)
            }
        })
    }

    pub fn delete(&self, file: &CameraFile) -> Result<(), ServiceError> {
        let storage = &self.storages[file.storage];
        Ok(block_on(storage.delete(file.object.handle))?)
    }
}

/// Simulated cameras whose name starts like this have small previews, like real ones.
#[cfg(test)]
pub(crate) const WITH_PREVIEWS: &str = "Previews";

#[cfg(test)]
impl CameraConnection {
    /// 160 × 120 pixels with black bars, like in nearly all cameras.
    fn simulated_preview(&self, file: &CameraFile) -> Option<Vec<u8>> {
        if !self.name.starts_with(WITH_PREVIEWS) {
            return None;
        }
        let mut bytes = Vec::new();
        let progress = ImportProgress::default();
        let read = self.read(file, &progress, |part| bytes.write_all(part));
        read.ok()?;
        let photo = image::load_from_memory(&bytes).ok()?.to_rgb8();
        let small = image::DynamicImage::from(photo)
            .thumbnail(160, 120)
            .to_rgb8();
        let mut preview = image::RgbImage::new(160, 120);
        let [x, y] = [160 - small.width(), 120 - small.height()].map(|bar| i64::from(bar / 2));
        image::imageops::overlay(&mut preview, &small, x, y);
        let mut jpeg = std::io::Cursor::new(Vec::new());
        preview.write_to(&mut jpeg, image::ImageFormat::Jpeg).ok()?;
        Some(jpeg.into_inner())
    }
}

/// A hidden folder for a file that is not complete yet. Deleted at the end.
pub(crate) struct StagingFolder(pub PathBuf);

impl StagingFolder {
    /// Create a folder in `parent`, where there is enough space for photos. Files of an earlier run
    /// of the import that crashed are deleted.
    pub fn for_job(parent: &Path, id: ImportJobId) -> std::io::Result<Self> {
        Self::remove_left_over(parent, id)?;
        let path = Self::path(parent, id);
        std::fs::create_dir_all(&path)?;
        Ok(Self(path))
    }

    fn path(parent: &Path, id: ImportJobId) -> PathBuf {
        parent.join(format!(".lumenark-import-{id}"))
    }

    /// Delete the folder of an import that does not run.
    pub fn remove_left_over(parent: &Path, id: ImportJobId) -> std::io::Result<()> {
        match std::fs::remove_dir_all(Self::path(parent, id)) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
            _ => Ok(()),
        }
    }
}

impl Drop for StagingFolder {
    fn drop(&mut self) {
        if let Err(e) = std::fs::remove_dir_all(&self.0) {
            warn!(path = %self.0.display(), error = %e, "Failed to delete temporary folder");
        }
    }
}

/// Make sure that a name from a camera is only a name, and valid on all systems.
pub(crate) fn safe_file_name(name: &str) -> String {
    let is_unsafe = |c: char| c.is_control() || r#"/\:*?"<>|"#.contains(c);
    let name = name.replace(is_unsafe, "_");
    match name.trim_end_matches(['.', ' ']) {
        "" => "_".to_string(),
        name => name.to_string(),
    }
}

/// Convert a time on the camera, which is usually in the time zone of the user.
fn local_time(time: DateTime) -> Option<chrono::DateTime<Local>> {
    let time: NaiveDateTime =
        NaiveDate::from_ymd_opt(time.year.into(), time.month.into(), time.day.into())?
            .and_hms_opt(time.hour.into(), time.minute.into(), time.second.into())?;
    time.and_local_timezone(Local).earliest()
}

/// The simulated cameras that are connected. Real ones cannot be searched on systems without USB.
#[cfg(test)]
static SIMULATED: std::sync::Mutex<Vec<UsbCamera>> = std::sync::Mutex::new(Vec::new());

#[cfg(test)]
pub(crate) fn find_usb_cameras() -> Vec<UsbCamera> {
    SIMULATED.lock().unwrap().clone()
}

/// Connect a camera that has the files of a folder.
#[cfg(test)]
pub(crate) fn simulate_camera(folder: PathBuf) -> UsbCamera {
    connect(&format!("Camera {}", lumenark_core::ImageId::new()), folder)
}

/// Connect a camera with this name and serial number at a new place.
#[cfg(test)]
pub(crate) fn connect(name: &str, folder: PathBuf) -> UsbCamera {
    use mtp_rs::virtual_device::{
        VirtualDeviceConfig, VirtualStorageConfig, register_virtual_device,
    };
    let device = register_virtual_device(&VirtualDeviceConfig {
        serial: name.into(),
        model: name.into(),
        storages: vec![VirtualStorageConfig {
            description: "Card".into(),
            capacity: 1 << 30,
            backing_dir: folder,
            read_only: false,
        }],
        watch_backing_dirs: false,
        android: false,
        ..Default::default()
    });
    let camera = UsbCamera {
        name: name.into(),
        location: device.location_id,
        vendor_id: device.vendor_id,
        product_id: device.product_id,
        serial: device.serial_number,
    };
    SIMULATED.lock().unwrap().push(camera.clone());
    camera
}

#[cfg(test)]
pub(crate) fn disconnect(camera: &UsbCamera) {
    mtp_rs::virtual_device::unregister_virtual_device(camera.location);
    let mut cameras = SIMULATED.lock().unwrap();
    cameras.retain(|other| other.location != camera.location);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_names_from_a_camera_cannot_leave_the_folder() {
        assert_eq!(safe_file_name("IMG_0001.CR3"), "IMG_0001.CR3");
        assert_eq!(safe_file_name("../../a.jpg"), ".._.._a.jpg");
        assert_eq!(safe_file_name(r"C:\a.jpg"), "C__a.jpg");
        assert_eq!(safe_file_name(".."), "_");
        assert_eq!(safe_file_name(""), "_");
    }

    #[test]
    fn test_cameras_are_recognized_again() {
        let camera = |location, product_id, serial: Option<&str>| UsbCamera {
            name: "New name".into(),
            location,
            vendor_id: 1,
            product_id,
            serial: serial.map(String::from),
        };
        let stored = |serial: Option<&str>| StoredCamera {
            name: "Camera".into(),
            vendor_id: 1,
            product_id: 2,
            serial: serial.map(String::from),
        };
        let connected = vec![
            camera(1, 2, Some("a")),
            camera(2, 3, Some("b")),
            camera(3, 2, None),
        ];
        let find = |serial| recognize(&stored(serial), connected.clone());
        assert_eq!(find(Some("a")).unwrap().location, 1);
        let found = find(Some("b")).unwrap();
        assert_eq!((found.location, found.name.as_str()), (2, "Camera"));
        assert_eq!(find(None).unwrap().location, 3);
        assert!(matches!(
            find(Some("c")),
            Err(ServiceError::CameraMissing(_))
        ));
        let same = vec![camera(1, 2, None), camera(2, 2, None)];
        assert!(matches!(
            recognize(&stored(None), same),
            Err(ServiceError::CameraAmbiguous(_))
        ));
    }
}
