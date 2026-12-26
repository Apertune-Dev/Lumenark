//! Recorded imports from cameras. Each photo is downloaded to a temporary folder first.

use super::recorded::Imported;
use super::*;
use crate::import::jobs::{ImportFileResult, RemovingStep, StoredProblem};
use crate::import::usb_camera::{CameraConnection, CameraFile, StagingFolder};

/// A camera that is connected, with the files that the import may use.
pub(super) struct OpenCamera<'a> {
    camera: &'a UsbCamera,
    connection: CameraConnection,
    /// The files by the paths that the user sees. Without those that are other files than when the
    /// import started, for example because another memory card is in the camera.
    files: HashMap<PathBuf, CameraFile>,
    staging: StagingFolder,
}

impl OpenCamera<'_> {
    /// The folders on the camera that contain a file.
    pub fn folders(&self, path: &Path) -> Vec<String> {
        let file = self.files.get(path);
        file.map(|file| file.folders.clone()).unwrap_or_default()
    }

    /// Whether an error means that nothing else can be read from the camera.
    pub fn is_lost(&self, error: &ServiceError) -> bool {
        match error {
            ServiceError::CameraDisconnected => true,
            // Not every system says that the camera is gone.
            ServiceError::Camera(_) => !self.camera.is_connected(),
            _ => false,
        }
    }
}

impl ImportJob {
    /// Connect the camera, and find the files that are left.
    pub(super) fn open_camera<'a>(
        &self,
        camera: &'a UsbCamera,
        progress: &ImportProgress,
    ) -> Result<OpenCamera<'a>, ServiceError> {
        let destination = self.options.destination.as_ref();
        let destination = destination.ok_or(ServiceError::DestinationRequired)?;
        let connection = CameraConnection::open(camera)?;
        let (found, unreadable) = connection.find_files(progress)?;
        let count = found.len();
        let mut files: HashMap<_, _> = found
            .into_iter()
            .filter(|file| library_format(Path::new(file.name())).is_ok())
            .map(|file| (file.display_path(camera), file))
            .collect();

        let mut active = self.active()?.borrow_mut();
        let unreadable: Vec<_> = camera.unreadable_files(unreadable).into_iter().collect();
        if active.job().files.is_none() {
            let paths = files.keys().cloned().collect();
            active.set_files(paths, count - files.len(), unreadable)?;
        }
        active.identify_files(|path| files.get(path).map(CameraFile::identity))?;

        let mut pending = active.job().pending_files().peekable();
        let has_pending = pending.peek().is_some();
        let mut has_found = false;
        for file in pending {
            has_found |= file.is_same(files.get(&file.path.0));
        }
        if has_pending && !has_found {
            return Err(ServiceError::CameraPhotosMissing(camera.name.clone()));
        }
        for file in active.job().files.iter().flatten() {
            if !file.is_same(files.get(&file.path.0)) {
                files.remove(&file.path.0);
            }
        }
        let staging = StagingFolder::for_job(&destination.path, active.job().id)?;
        Ok(OpenCamera {
            camera,
            connection,
            files,
            staging,
        })
    }

    pub(super) fn import_from_camera(
        &self,
        source: &OpenCamera<'_>,
        path: &Path,
        origin: Origin<'_>,
        step: Option<ImportStep>,
        progress: &ImportProgress,
    ) -> Result<ImportFileResult, ServiceError> {
        let step = match step {
            Some(ImportStep::Removing(step)) => {
                return self.remove_from_camera(source, path, step, progress);
            }
            Some(ImportStep::Storing(step)) => Some(step),
            None => None,
        };
        let file = source.files.get(path);
        let staging = &source.staging.0;
        let local = match file {
            Some(file) => source.connection.download(file, staging, progress),
            // The library can have it already.
            None if step.is_some() => Ok(staging.join("missing")),
            None => Err(ServiceError::PhotoNotOnCamera),
        };
        let imported = local.and_then(|local| self.import_local(&local, origin, step, progress));
        // The name must be free for the next photo, which can have the same one.
        for entry in std::fs::read_dir(staging)? {
            std::fs::remove_file(entry?.path())?;
        }
        let Imported { result, stored, .. } = match imported {
            Err(ServiceError::Io(_)) if file.is_none() => {
                return Err(ServiceError::PhotoNotOnCamera);
            }
            imported => imported?,
        };
        let Some(stored) = stored.filter(|_| self.removes_source()) else {
            return Ok(result);
        };
        let step = RemovingStep {
            hash: stored.hash,
            sidecars: Vec::new(),
            result,
        };
        self.record(ImportStep::Removing(step.clone()))?;
        reached(Reached::Removing);
        self.remove_from_camera(source, path, step, progress)
    }

    /// Delete a photo from the camera, but only if the library certainly has the same content.
    ///
    /// Fails if the camera is gone, because it is not known then whether the photo is deleted.
    fn remove_from_camera(
        &self,
        source: &OpenCamera<'_>,
        path: &Path,
        step: RemovingStep,
        progress: &ImportProgress,
    ) -> Result<ImportFileResult, ServiceError> {
        let RemovingStep {
            hash, mut result, ..
        } = step;
        let (Some(stored), Some(file)) = (&result.stored, source.files.get(path)) else {
            return Ok(result);
        };
        let connection = &source.connection;
        let removed = if !self.is_stored(&stored.0, &hash, progress)? {
            Err(ServiceError::CopyChanged(stored.0.clone()))
        } else {
            match connection.hash(file, progress) {
                Ok(found) if found == hash => connection.delete(file),
                Ok(_) => Err(ServiceError::DamagedCopy),
                Err(e) => Err(e),
            }
        };
        match removed {
            Ok(()) => reached(Reached::Removed),
            Err(ServiceError::Cancelled) => return Err(ServiceError::Cancelled),
            Err(e) if source.is_lost(&e) => return Err(ServiceError::CameraDisconnected),
            Err(e) => {
                warn!(path = %path.display(), error = %e, "Failed to delete a photo from the camera");
                result.not_removed.push(StoredProblem {
                    path: path.into(),
                    reason: e.to_string(),
                });
            }
        }
        Ok(result)
    }
}
