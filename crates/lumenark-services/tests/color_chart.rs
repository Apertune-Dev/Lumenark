//! Uses a profile that was made from a color chart. The only test here, because imported profiles
//! are the same for the whole process.

use lumenark_core::CameraProfile;
use lumenark_image::ChartProfile;
use lumenark_services::{ChartUse, LookLibrary, Renderer, open_image};

/// A camera profile with a name and a curve.
fn profile_file() -> Vec<u8> {
    let mut file = b"IIRC\x08\0\0\0\x02\0".to_vec();
    let start: u32 = 8 + 2 + 2 * 12 + 4;
    let entries = [(50936_u16, 2_u16, 7_u32, start), (50940, 11, 4, start + 8)];
    for (tag, kind, count, place) in entries {
        file.extend(tag.to_le_bytes());
        file.extend(kind.to_le_bytes());
        file.extend(count.to_le_bytes());
        file.extend(place.to_le_bytes());
    }
    file.extend([0; 4]);
    file.extend(b"Studio\0\0");
    for value in [0.0_f32, 0.0, 1.0, 1.0] {
        file.extend(value.to_le_bytes());
    }
    file
}

#[test]
fn test_use_profile_from_chart() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("photo.dng");
    std::fs::write(&path, include_bytes!("data/sample-dng.bin")).unwrap();
    let mut session = open_image(None, &Renderer::cpu(), &path).unwrap();
    assert!(session.can_use_profiles());
    // This photo shows no chart.
    assert_eq!(session.chart_search().run().unwrap(), None);

    let mut library = LookLibrary::load(dir.path().join("looks"));
    let made = ChartProfile {
        file: profile_file(),
        before: 4.0,
        after: 1.0,
        best: 1.0,
        white_balance: Some([12.0, -3.0]),
        exposure: Some(0.5),
        has_cast: false,
    };
    let mut choice = ChartUse {
        white_balance: false,
        exposure: false,
    };
    let start = session.graph().base.clone();
    let profile = session.use_chart_profile(&mut library, &made, choice);
    let profile = profile.unwrap();
    assert_eq!(profile.name(), "Studio");
    assert_eq!(session.graph().profile, profile);
    assert_eq!(session.graph().base, start);
    let shot = session.shot().clone();
    assert_eq!(library.default_profile(&shot), CameraProfile::Standard);
    assert!(library.profiles(&shot).contains(&profile));

    // Everything can be undone in one step.
    session.finish_step();
    (choice.white_balance, choice.exposure) = (true, true);
    let used = session.use_chart_profile(&mut library, &made, choice);
    used.unwrap();
    let base = &session.graph().base;
    assert_eq!(base.white_balance.temperature, 12.0);
    assert_eq!(base.white_balance.tint, -3.0);
    assert_eq!(base.light.exposure, 0.5);
    session.finish_step();
    assert!(session.undo());
    assert_eq!(session.graph().base, start);
}
