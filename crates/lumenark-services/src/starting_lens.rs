//! Lens correction that new RAW photos start with (ADR-042).

use std::sync::atomic::{AtomicBool, Ordering};

use lumenark_core::LensProfile;
use lumenark_image::{LensDatabase, Shot};

/// The same for the whole process, because photos are added in many places.
static IS_USED: AtomicBool = AtomicBool::new(false);

/// Choose whether new RAW photos start with a corrected lens.
pub fn use_starting_lens(is_used: bool) {
    IS_USED.store(is_used, Ordering::Relaxed);
}

/// What a new RAW photo starts with. `embedded` is what the photo itself contains.
pub(crate) fn starting_lens(shot: &Shot, embedded: Option<LensProfile>) -> Option<LensProfile> {
    if IS_USED.load(Ordering::Relaxed) {
        profile_for(shot, embedded)
    } else {
        None
    }
}

/// The database also knows dark corners, which photos contain less often.
fn profile_for(shot: &Shot, embedded: Option<LensProfile>) -> Option<LensProfile> {
    let database = LensDatabase::shared();
    let known = database.find(shot);
    known.map(|lens| database.profile(lens, shot)).or(embedded)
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
        let new = shot("99-111mm F2.8 Unknown");
        assert_eq!(profile_for(&new, None), None);
        assert_eq!(
            profile_for(&new, Some(embedded.clone())),
            Some(embedded.clone())
        );
        let known = profile_for(&shot("24-70mm F2.8 DG DN | Art 019"), Some(embedded)).unwrap();
        assert!(!known.is_embedded, "{known:?}");

        // Off until the user wants it.
        assert_eq!(starting_lens(&new, Some(known)), None);
    }
}
