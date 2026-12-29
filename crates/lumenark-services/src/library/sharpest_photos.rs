//! Finds the sharpest photos of a group of similar ones in the library. This is only a hint.

use std::collections::HashSet;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

use lumenark_core::ImageRef;
use lumenark_image::{Sharpness, decode_reduced};
use tracing::warn;

use crate::import::photo_import::ImportProgress;
use crate::library::similar_photos::sharpest;

/// How many photos are decoded at the same time. The user looks at others meanwhile.
const MAX_WORKERS: usize = 2;

/// For each photo of a group, whether it is one of the sharpest, and at least one other photo is clearly
/// less sharp. The files are compared without their edits. `None` if it was cancelled.
///
/// This decodes each photo, so it takes long. Files that cannot be read are not compared.
pub fn sharpest_photos(photos: &[ImageRef], progress: &ImportProgress) -> Option<Vec<bool>> {
    let contents: HashSet<_> = photos.iter().map(|photo| &photo.file_hash).collect();
    if contents.len() < 2 {
        // Identical files are equally sharp.
        return Some(vec![false; photos.len()]);
    }
    let measured: Vec<_> = photos.iter().map(|_| OnceLock::new()).collect();
    let next = AtomicUsize::new(0);
    let work = || {
        while !progress.is_cancelled() {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(photo) = photos.get(index) else {
                break;
            };
            // Nobody else has this number.
            let _ = measured[index].set(measure(photo));
        }
    };
    thread::scope(|scope| {
        for _ in 0..MAX_WORKERS.min(photos.len()) {
            scope.spawn(work);
        }
    });
    if progress.is_cancelled() {
        return None;
    }
    let photos = photos.iter().zip(&measured).map(|(photo, sharpness)| {
        let sharpness = sharpness.get().and_then(Option::as_ref);
        (photo.format.is_raw(), sharpness)
    });
    Some(sharpest(&photos.collect::<Vec<_>>()))
}

fn measure(photo: &ImageRef) -> Option<Sharpness> {
    if photo.format.is_video() {
        return None;
    }
    // Damaged files can make a decoder panic.
    let decoded = catch_unwind(AssertUnwindSafe(|| decode_reduced(&photo.path)));
    match decoded {
        Ok(Ok(decoded)) => Sharpness::new(&decoded.image),
        Ok(Err(e)) => {
            warn!(path = %photo.path.display(), error = %e, "Sharpness is not known");
            None
        }
        Err(_) => {
            warn!(path = %photo.path.display(), "The decoder failed, sharpness is not known");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use lumenark_core::ImageFormat;

    use super::*;

    #[test]
    fn test_sharpest_photos_of_the_library() {
        let dir = tempfile::tempdir().unwrap();
        // Stripes with soft or hard edges.
        let photo = |name: &str, blur: f32| {
            let path = dir.path().join(name);
            let picture = image::RgbImage::from_fn(600, 400, |x, y| {
                let stripe = (x % 24) as f32 + (y % 7) as f32 / 7.0;
                let edge = ((stripe - 12.0).abs() - 6.0) / blur;
                image::Rgb([(40.0 + 160.0 * (0.5 + edge).clamp(0.0, 1.0)) as u8; 3])
            });
            picture.save(&path).unwrap();
            ImageRef::new(path, 600, 400, ImageFormat::Png, name.into())
        };
        let [soft, sharp] = [photo("soft.png", 9.0), photo("sharp.png", 1.0)];
        let progress = ImportProgress::default();
        let find = |photos: &[&ImageRef]| {
            let photos: Vec<_> = photos.iter().map(|photo| (*photo).clone()).collect();
            sharpest_photos(&photos, &progress)
        };
        assert_eq!(find(&[&soft, &sharp]), Some(vec![false, true]));
        assert_eq!(find(&[&sharp, &sharp]), Some(vec![false, false]));

        let mut missing = sharp.clone();
        (missing.path, missing.file_hash) = (dir.path().join("missing.png"), "missing".into());
        let found = find(&[&soft, &missing, &sharp]);
        assert_eq!(found, Some(vec![false, false, true]));
        assert_eq!(find(&[&missing, &sharp]), Some(vec![false, false]));

        progress.cancel();
        assert_eq!(find(&[&soft, &sharp]), None);
    }
}
