//! Lens correction that new RAW photos start with (ADR-042).

use std::sync::atomic::{AtomicBool, Ordering};

use lumenark_core::{LensCorrection, LensProfile};
use lumenark_image::{LensDatabase, Shot, validate_lens_correction};

/// The same for the whole process, because photos are added in many places.
static IS_USED: AtomicBool = AtomicBool::new(false);

/// Choose whether new RAW photos start with a corrected lens.
pub fn use_starting_lens(is_used: bool) {
    IS_USED.store(is_used, Ordering::Relaxed);
}

/// What a new RAW photo of this size starts with. `embedded` is what the photo itself contains.
pub(crate) fn starting_lens(
    shot: &Shot,
    embedded: Option<LensProfile>,
    size: [u32; 2],
) -> Option<LensProfile> {
    if IS_USED.load(Ordering::Relaxed) {
        profile_for(shot, embedded, size)
    } else {
        None
    }
}

/// The database also knows dark corners, which photos contain less often.
fn profile_for(shot: &Shot, embedded: Option<LensProfile>, size: [u32; 2]) -> Option<LensProfile> {
    let database = LensDatabase::shared();
    let known = database.find(shot);
    let known = known.and_then(|lens| database.profile_checked(lens, shot, size));
    // A photo with a correction that cannot be calculated could not be opened.
    let is_usable = |profile: &LensProfile| {
        let correction = LensCorrection {
            profile: Some(profile.clone()),
            ..LensCorrection::default()
        };
        validate_lens_correction(&correction, size).is_ok()
    };
    known.or_else(|| embedded.filter(is_usable))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_the_photo_helps_if_the_database_does_not_know_the_lens() {
        let shot = |lens: &str| Shot {
            camera_maker: Some("SONY".into()),
            camera: Some("ILCE-7M3".into()),
            lens: Some(lens.into()),
            focal_length: Some(28.0),
            aperture: Some(4.0),
            ..Shot::default()
        };
        let embedded = LensProfile {
            lens: "New lens".into(),
            is_embedded: true,
            focal_length: 28.0,
            aperture: Some(4.0),
            distortion: Some([0.0, 0.1, 0.0, 0.0]),
            fringes: None,
            vignetting: None,
        };
        const SIZE: [u32; 2] = [6000, 4000];
        let new = shot("99-111mm F2.8 Unknown");
        let damaged = LensProfile {
            distortion: Some([f32::NAN; 4]),
            ..embedded.clone()
        };
        assert_eq!(profile_for(&new, Some(damaged), SIZE), None);
        assert_eq!(profile_for(&new, None, SIZE), None);
        assert_eq!(
            profile_for(&new, Some(embedded.clone()), SIZE),
            Some(embedded.clone())
        );
        let known =
            profile_for(&shot("24-70mm F2.8 DG DN | Art 019"), Some(embedded), SIZE).unwrap();
        assert!(!known.is_embedded, "{known:?}");

        // Off until the user wants it.
        assert_eq!(starting_lens(&new, Some(known), SIZE), None);
    }
}
