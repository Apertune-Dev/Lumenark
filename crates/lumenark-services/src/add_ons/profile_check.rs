//! Finding out which photos can use a camera profile.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use lumenark_catalog::Catalog;
use lumenark_core::{CameraProfile, ImageId};
use lumenark_image::{look_file_problem, raw_profile_support};
use tracing::warn;

use crate::add_ons::look_library::is_profile_for;
use crate::error::ServiceError;

/// A question about photos of the library. Photos with a profile that does not fit cannot be
/// exported, so it has to be asked before they get one.
pub struct ProfileCheck {
    profile: CameraProfile,
    /// Only RAW photos.
    photos: Vec<(ImageId, PathBuf)>,
}

impl ProfileCheck {
    pub fn new(
        catalog: &Catalog,
        profile: CameraProfile,
        ids: &[ImageId],
    ) -> Result<Self, ServiceError> {
        let mut photos = Vec::new();
        for id in ids {
            let (image, _) = catalog.get_image(*id)?;
            if image.format.is_raw() {
                photos.push((*id, image.path));
            }
        }
        Ok(Self { profile, photos })
    }

    /// Whether the files of the photos have to be read, which takes a moment.
    pub fn is_slow(&self) -> bool {
        !CameraProfile::BUILT_IN.contains(&self.profile) && !self.photos.is_empty()
    }

    /// The photos that can use the profile.
    pub fn run(self) -> HashSet<ImageId> {
        let Self { profile, photos } = self;
        let file = profile.file();
        if file.is_some_and(|file| look_file_problem(file).is_some()) {
            return HashSet::new();
        }
        let fits = |path: &Path| match &profile {
            CameraProfile::Embedded => support(path).is_some_and(|raw| raw.has_embedded),
            CameraProfile::File { file, .. } => support(path)
                .is_some_and(|raw| raw.can_use_files && is_profile_for(file, &raw.shot)),
            _ => true,
        };
        let photos = photos.into_iter().filter(|(_, path)| fits(path));
        photos.map(|(id, _)| id).collect()
    }
}

fn support(path: &Path) -> Option<lumenark_image::ProfileSupport> {
    let support = raw_profile_support(path);
    support
        .inspect_err(|e| warn!(error = %e, "Cannot read which profiles a photo can use"))
        .ok()
}
