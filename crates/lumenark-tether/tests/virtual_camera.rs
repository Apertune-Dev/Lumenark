//! Tests with the real library.
//!
//! The first one needs libgphoto2, and must not be skipped if `LUMENARK_REQUIRE_GPHOTO2` is set.
//! The second one needs a version that was built with its virtual camera (`-Diolibs=vusb`), and
//! runs if `VCAMERADIR` is the folder with the photos of that camera.
#![cfg(unix)]
#![allow(clippy::unwrap_used)]

use std::time::{Duration, Instant};

use lumenark_tether::{
    CameraFile, Captured, Event, Gphoto2Camera, SettingKind, TetherCamera, TetherError,
    check_library, find_cameras,
};

#[test]
fn test_the_library_has_all_functions() {
    match check_library() {
        Ok(()) => {
            find_cameras().unwrap();
        }
        Err(e) if std::env::var_os("LUMENARK_REQUIRE_GPHOTO2").is_none() => {
            assert!(matches!(e, TetherError::LibraryMissing(_)), "{e}");
            eprintln!("Skipped, because {e}");
        }
        Err(e) => panic!("{e}"),
    }
}

fn wait_for_photo(camera: &mut Gphoto2Camera) -> CameraFile {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        if let Event::NewFile(file) = camera.next_event(Duration::from_millis(100)).unwrap() {
            return file;
        }
    }
    panic!("The camera did not report a photo");
}

#[test]
fn test_virtual_camera() {
    if std::env::var_os("VCAMERADIR").is_none() {
        eprintln!("Skipped, because there is no virtual camera");
        return;
    }
    let cameras = find_cameras().unwrap();
    assert_eq!(cameras.len(), 1);
    let mut camera = Gphoto2Camera::connect(&cameras[0]).unwrap();
    let info = camera.info();
    assert!(!info.model.is_empty());
    assert!(info.firmware.is_some());

    let settings = camera.settings();
    println!("{info:?} {settings:?}");
    let shutter = |settings: &[lumenark_tether::Setting]| {
        let mut settings = settings.iter();
        let setting = settings.find(|setting| setting.kind == SettingKind::ShutterSpeed);
        setting.unwrap().clone()
    };
    let old = shutter(&settings);
    let new = old
        .choices
        .iter()
        .find(|choice| **choice != old.value)
        .unwrap();
    camera
        .change_setting(SettingKind::ShutterSpeed, new)
        .unwrap();
    assert_eq!(shutter(&camera.settings()).value, *new);

    for _ in 0..2 {
        let photo = match camera.capture().unwrap() {
            Captured::Soon => wait_for_photo(&mut camera),
            Captured::File(file) => file,
        };
        let file = tempfile::NamedTempFile::new().unwrap();
        camera.download(&photo, file.as_file()).unwrap();
        let content = std::fs::read(file.path()).unwrap();
        assert_eq!(content[..2], [0xff, 0xd8], "{photo:?}");
    }
    assert_eq!(camera.preview(), Err(TetherError::NotSupported));
    camera.end_previews();
    drop(camera);
    // It is available again afterwards.
    Gphoto2Camera::connect(&cameras[0]).unwrap();
}
