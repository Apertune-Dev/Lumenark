//! Collects what a photo and its sidecar say when it is added to the library.

use std::path::Path;

use lumenark_catalog::PhotoMetadata;
use lumenark_core::Description;
use lumenark_image::PhotoInfo;
use tracing::warn;

use crate::photo_import::FailedFile;
use crate::sidecar;
use crate::xmp::{Sidecar, read};

#[derive(Debug, Default)]
pub(crate) struct FoundMetadata {
    pub metadata: PhotoMetadata,
    pub has_sidecar: bool,
    /// Applications with edits that cannot be used here.
    pub foreign_edits: Vec<&'static str>,
    /// A sidecar that could not be read.
    pub failed: Option<FailedFile>,
}

/// Read the sidecar of a photo, XMP inside of the photo, and its EXIF data.
///
/// The first one with a rating, a label, keywords, or edits provides all of them, because the
/// others could be older. Each one can add texts, the location, and the capture time.
pub(crate) fn find_metadata(path: &Path, info: &PhotoInfo) -> FoundMetadata {
    let mut found = FoundMetadata::default();
    match sidecar::read_for(path) {
        Ok(Some(sidecar)) => {
            found.has_sidecar = true;
            found.metadata = sidecar.metadata;
            found.foreign_edits = sidecar.foreign_edits;
        }
        Ok(None) => {}
        Err(e) => found.failed = Some(e),
    }
    let embedded = read_embedded(path, info);
    if !found.has_sidecar {
        found.foreign_edits = embedded.foreign_edits;
        found.metadata = embedded.metadata;
        if info.xmp.is_none() {
            let rating = info.exif.rating.unwrap_or_default();
            found.metadata.rating = rating.min(lumenark_core::MAX_RATING);
        }
    } else {
        fill(&mut found.metadata, embedded.metadata);
    }
    fill(&mut found.metadata, exif_metadata(info));
    found
}

/// Add what the photo says to the metadata of its sidecar.
pub(crate) fn fill_from_photo(metadata: &mut PhotoMetadata, path: &Path, info: &PhotoInfo) {
    fill(metadata, read_embedded(path, info).metadata);
    fill(metadata, exif_metadata(info));
}

fn read_embedded(path: &Path, info: &PhotoInfo) -> Sidecar {
    let embedded = info.xmp.as_deref().map(read).transpose();
    let embedded = embedded.unwrap_or_else(|e| {
        warn!(path = %path.display(), error = %e, "Failed to read XMP of the photo");
        None
    });
    embedded.unwrap_or_default()
}

fn exif_metadata(info: &PhotoInfo) -> PhotoMetadata {
    let exif = info.exif.clone();
    PhotoMetadata {
        // Without the description, which many cameras fill with their name.
        description: Description {
            copyright: exif.copyright,
            creator: exif.creator,
            location: exif.location,
            ..Description::default()
        },
        captured_at: exif.captured_at,
        ..PhotoMetadata::default()
    }
}

fn fill(metadata: &mut PhotoMetadata, other: PhotoMetadata) {
    metadata.description.fill(other.description);
    metadata.captured_at = metadata.captured_at.or(other.captured_at);
}
