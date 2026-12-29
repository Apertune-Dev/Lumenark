//! The shared display names and hints of camera profiles in the active catalog.
//!
//! Built-in profiles map through stable select keys to the registered
//! `develop-profile-*` messages, so the menu labels and hints render in any
//! catalog. A `File` profile keeps its raw stored name verbatim. The stored
//! values and [`CameraProfile::name`] are unchanged; this is presentation only.
//! The preset/template code shares it, and the look-panel increment can reuse it.

use lumenark_core::CameraProfile;

use crate::localization::{Localizer, MessageArgs, MessageId};

/// The stable select key of a camera profile for the app messages. This is a
/// stable identifier, not display text.
pub(crate) fn profile_key(profile: &CameraProfile) -> &'static str {
    match profile {
        CameraProfile::Standard => "standard",
        CameraProfile::Neutral => "neutral",
        CameraProfile::Flat => "flat",
        CameraProfile::Linear => "linear",
        CameraProfile::Embedded => "embedded",
        CameraProfile::File { .. } => "file",
    }
}

/// The display name of a camera profile in the active catalog. Built-in
/// profiles use their registered names; a `File` profile keeps its raw stored
/// name verbatim through the `file` branch.
pub(crate) fn profile_name(localization: &Localizer, profile: &CameraProfile) -> String {
    let args = MessageArgs::new()
        .with("profile", profile_key(profile))
        .with("name", profile.name());
    localization.format(MessageId::DevelopProfileName, &args)
}

/// The hint of a camera profile in the active catalog.
pub(crate) fn profile_hint(localization: &Localizer, profile: &CameraProfile) -> String {
    let args = MessageArgs::new().with("profile", profile_key(profile));
    localization.format(MessageId::DevelopProfileHint, &args)
}

/// The hint of an imported profile, with the raw camera name it is for, or the
/// complete "any camera" branch without one.
pub(crate) fn imported_profile_hint(localization: &Localizer, camera: Option<&str>) -> String {
    let args = MessageArgs::new()
        .with(
            "camera-kind",
            if camera.is_some() { "known" } else { "any" },
        )
        .with("camera", camera.unwrap_or(""));
    localization.format(MessageId::DevelopProfileImportedHint, &args)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::develop::edit_presets::tests_support::synthetic_localizer;

    #[test]
    fn exact_english_names_for_every_profile_key() {
        let localization = Localizer::bootstrap();
        for (profile, expected) in [
            (CameraProfile::Standard, "Standard"),
            (CameraProfile::Neutral, "Neutral"),
            (CameraProfile::Flat, "Flat"),
            (CameraProfile::Linear, "Linear"),
            (CameraProfile::Embedded, "From the photo"),
        ] {
            assert_eq!(
                profile_name(&localization, &profile),
                expected,
                "{profile:?}"
            );
            // The display name matches the stored functional name byte-for-byte.
            assert_eq!(profile_name(&localization, &profile), profile.name());
        }
        // A File profile keeps its raw stored name verbatim.
        let file = CameraProfile::File {
            name: "My Profile".to_string(),
            file: "abc123".to_string(),
        };
        assert_eq!(profile_name(&localization, &file), "My Profile");
    }

    #[test]
    fn exact_english_hints_for_every_profile_key() {
        let localization = Localizer::bootstrap();
        for (profile, expected) in [
            (
                CameraProfile::Standard,
                "The colors and contrast that fit to the camera",
            ),
            (
                CameraProfile::Neutral,
                "Less contrast, with more details in dark and bright areas",
            ),
            (
                CameraProfile::Flat,
                "Little contrast, as a start for your own edits",
            ),
            (
                CameraProfile::Linear,
                "The light as it was measured, which looks dark",
            ),
            (
                CameraProfile::Embedded,
                "The profile that the camera or another application stored",
            ),
        ] {
            assert_eq!(
                profile_hint(&localization, &profile),
                expected,
                "{profile:?}"
            );
        }
        let file = CameraProfile::File {
            name: "My Profile".to_string(),
            file: "abc123".to_string(),
        };
        assert_eq!(profile_hint(&localization, &file), "An imported profile");
    }

    #[test]
    fn exact_english_for_the_imported_profile_hint() {
        let localization = Localizer::bootstrap();
        assert_eq!(
            imported_profile_hint(&localization, Some("Canon EOS R5")),
            "An imported profile for Canon EOS R5"
        );
        assert_eq!(
            imported_profile_hint(&localization, None),
            "An imported profile for any camera"
        );
    }

    #[test]
    fn names_and_hints_rerender_but_file_names_stay_raw() {
        let synthetic = synthetic_localizer();
        assert_eq!(
            profile_name(&synthetic, &CameraProfile::Standard),
            "profile-standard"
        );
        assert_eq!(
            profile_name(&synthetic, &CameraProfile::Embedded),
            "profile-embedded"
        );
        assert_eq!(profile_hint(&synthetic, &CameraProfile::Flat), "hint-flat");
        // A File profile keeps its raw name in every catalog.
        let file = CameraProfile::File {
            name: "My Profile".to_string(),
            file: "abc123".to_string(),
        };
        assert_eq!(profile_name(&synthetic, &file), "My Profile");
        assert_eq!(
            imported_profile_hint(&synthetic, Some("Canon EOS R5")),
            "imported-known:Canon EOS R5"
        );
        assert_eq!(imported_profile_hint(&synthetic, None), "imported-any");
        // And back to English, which is what a language change does.
        let english = Localizer::bootstrap();
        assert_eq!(profile_name(&english, &CameraProfile::Standard), "Standard");
    }

    #[test]
    fn the_stored_name_is_never_changed() {
        // Presentation only: CameraProfile::name and the stored values stay as
        // they are, in every catalog.
        let synthetic = synthetic_localizer();
        assert_eq!(CameraProfile::Embedded.name(), "From the photo");
        assert_eq!(profile_key(&CameraProfile::Embedded), "embedded");
        let _ = synthetic;
    }
}
