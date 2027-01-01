//! The same for cameras, which can also be unplugged, or get another memory card.

use std::time::{Duration, SystemTime};

use mtp_rs::virtual_device::force_operation_wedge;

use super::*;
use crate::import::usb_camera::{connect, disconnect, simulate_camera};

impl Setup {
    /// A camera with three different photos.
    fn camera(&self) -> UsbCamera {
        for (name, shade) in [("a", 1), ("b", 2), ("c", 3)] {
            self.photo(&format!("camera/DCIM/{name}.png"), shade);
        }
        simulate_camera(self.path("camera"))
    }

    fn camera_options(&self, camera: &UsbCamera, remove_source: bool) -> ImportOptions {
        let selection = ALL.map(|name| Path::new(&camera.name).join("DCIM").join(name));
        ImportOptions {
            source: ImportSource::Camera(camera.clone()),
            selection: Some(selection.into()),
            ..self.options(remove_source)
        }
    }

    /// Every photo is in the library once, and nothing else is left.
    fn check_complete(&self, job: &StoredImportJob, remove_source: bool, context: &str) {
        let context = format!("{context}, remove: {remove_source}, {job:#?}");
        let report = job.report();
        assert_eq!(job.state, ImportJobState::Completed, "{context}");
        assert_eq!((report.added, report.duplicates), (3, 0), "{context}");
        assert!(report.failed.is_empty(), "{context}");
        assert!(report.not_removed.is_empty(), "{context}");
        assert_eq!(self.catalog_names(), ALL, "{context}");
        assert_eq!(self.in_folder(), 3, "{context}");
        assert_eq!(self.names("library"), ALL, "{context}");
        for image in self.catalog.list_images().unwrap() {
            assert_eq!(compute_file_hash(&image.path).unwrap(), image.file_hash);
        }
        let left = if remove_source { 0 } else { 3 };
        assert_eq!(self.names("camera/DCIM").len(), left, "{context}");
    }
}

/// Plug a camera out, and in at another place.
fn reconnect(setup: &Setup, camera: &UsbCamera) -> UsbCamera {
    disconnect(camera);
    let again = connect(&camera.name, setup.path("camera"));
    assert_ne!(again.location, camera.location);
    again
}

/// Change a photo so that it looks the same in a list of files.
fn change_unnoticed(path: &Path) {
    let time = std::fs::metadata(path).unwrap().modified().unwrap();
    let mut content = std::fs::read(path).unwrap();
    *content.last_mut().unwrap() ^= 1;
    std::fs::write(path, content).unwrap();
    let file = File::options().write(true).open(path).unwrap();
    file.set_modified(time).unwrap();
}

fn set_time(path: &Path, seconds: u64) {
    let file = File::options().write(true).open(path).unwrap();
    let time = SystemTime::UNIX_EPOCH + Duration::from_secs(seconds);
    file.set_modified(time).unwrap();
}

#[test]
fn test_crash_at_any_place() {
    use Reached::*;
    for place in [Reading, Reserved, Copied, Committed, Removing, Removed] {
        for remove_source in [false, true] {
            if !remove_source && matches!(place, Removing | Removed) {
                continue;
            }
            for count in 1..=3 {
                let setup = Setup::new();
                let camera = setup.camera();
                let id = setup.create(&setup.camera_options(&camera, remove_source));
                setup.crash(id, place, count);
                // Without a crash of the whole app, the folder is deleted.
                let staging = setup.path(&format!("library/.lumenark-import-{id}"));
                std::fs::create_dir(&staging).unwrap();
                std::fs::write(staging.join("b.png"), "a part").unwrap();
                reconnect(&setup, &camera);
                let job = setup.run(id);
                setup.check_complete(&job, remove_source, &format!("{place:?} {count}"));
            }
        }
    }
}

#[test]
fn test_connection_is_lost_at_any_time() {
    for remove_source in [false, true] {
        let mut count = 0;
        loop {
            count += 1;
            let setup = Setup::new();
            let camera = setup.camera();
            let id = setup.create(&setup.camera_options(&camera, remove_source));
            let run = setup.store.start(&setup.catalog, id).unwrap();
            let is_lost = Rc::new(Cell::new(false));
            let hook = {
                let (is_lost, serial) = (Rc::clone(&is_lost), camera.name.clone());
                let mut left = count;
                move |_| {
                    left -= 1;
                    if left == 0 {
                        is_lost.set(force_operation_wedge(&serial));
                    }
                }
            };
            let job = with_hook(hook, || run.run(&ImportProgress::default()).unwrap());
            if !is_lost.get() {
                // The import was done before.
                assert!(count > 12, "{count}");
                break;
            }
            // Not a single file fails because of that.
            assert!(!job.has_failed_files(), "{count}: {job:#?}");
            if job.state != ImportJobState::Completed {
                assert_eq!(job.state, ImportJobState::Interrupted, "{count}");
                assert!(job.problem.unwrap().contains("connection"), "{count}");
                reconnect(&setup, &camera);
                setup.run(id);
            }
            setup.check_complete(&setup.job(id), remove_source, &count.to_string());
        }
    }
}

#[test]
fn test_cancel_while_reading() {
    for is_interrupted in [false, true] {
        for count in 1.. {
            let setup = Setup::new();
            let camera = setup.camera();
            let id = setup.create(&setup.camera_options(&camera, true));
            let run = setup.store.start(&setup.catalog, id).unwrap();
            let progress = Arc::new(ImportProgress::default());
            let hook = {
                let progress = Arc::clone(&progress);
                let mut left = count;
                move |place| {
                    if place != Reached::Reading {
                        return;
                    }
                    left -= 1;
                    if left == 0 && is_interrupted {
                        progress.interrupt();
                    } else if left == 0 {
                        progress.cancel();
                    }
                }
            };
            let job = with_hook(hook, || run.run(&progress).unwrap());
            if !progress.is_cancelled() {
                assert!(count > 12, "{count}");
                break;
            }
            let expected = match is_interrupted {
                true => ImportJobState::Interrupted,
                false => ImportJobState::Cancelled,
            };
            assert_eq!(job.state, expected, "{count}");
            assert!(!job.has_failed_files(), "{count}");
            assert!(job.report().not_removed.is_empty(), "{count}");
            setup.check_complete(&setup.run(id), true, &count.to_string());
        }
    }
}

#[test]
fn test_camera_is_missing() {
    let setup = Setup::new();
    let camera = setup.camera();
    let id = setup.create(&setup.camera_options(&camera, true));
    setup.crash(id, Reached::Copied, 2);
    let before = setup.job(id);
    disconnect(&camera);
    let result = setup.store.start(&setup.catalog, id);
    assert!(matches!(result, Err(ServiceError::CameraMissing(name)) if name == camera.name));
    assert_eq!(setup.job(id), before);

    connect(&camera.name, setup.path("camera"));
    setup.check_complete(&setup.run(id), true, "connected again");
}

#[test]
fn test_another_memory_card() {
    let setup = Setup::new();
    let camera = setup.camera();
    let id = setup.create(&setup.camera_options(&camera, true));
    setup.crash(id, Reached::Reading, 1);
    // The same names, but other photos.
    disconnect(&camera);
    std::fs::rename(setup.path("camera"), setup.path("first card")).unwrap();
    for (index, name) in ALL.iter().enumerate() {
        let path = setup.photo(&format!("camera/DCIM/{name}"), 10 + index as u8);
        set_time(&path, 1_600_000_000);
    }
    let other = connect(&camera.name, setup.path("camera"));
    let job = setup.run(id);
    assert_eq!(job.state, ImportJobState::Interrupted);
    assert!(
        job.problem
            .as_ref()
            .unwrap()
            .contains("another memory card")
    );
    assert!(!job.has_failed_files());
    assert_eq!(setup.names("camera/DCIM").len(), 3);
    assert!(setup.catalog_names().is_empty());

    disconnect(&other);
    std::fs::rename(setup.path("camera"), setup.path("second card")).unwrap();
    std::fs::rename(setup.path("first card"), setup.path("camera")).unwrap();
    connect(&camera.name, setup.path("camera"));
    setup.check_complete(&setup.run(id), true, "first card");
    assert_eq!(setup.names("second card/DCIM").len(), 3);
}

#[test]
fn test_photos_stay_on_the_camera_if_anything_is_uncertain() {
    // The photo on the camera has different content now.
    let setup = Setup::new();
    let camera = setup.camera();
    let id = setup.create(&setup.camera_options(&camera, true));
    setup.crash(id, Reached::Removing, 1);
    change_unnoticed(&setup.path("camera/DCIM/a.png"));
    reconnect(&setup, &camera);
    let report = setup.run(id).report();
    assert_eq!((report.added, report.not_removed.len()), (3, 1));
    assert_eq!(setup.names("camera/DCIM"), ["a.png"]);
    assert_eq!(setup.catalog_names(), ALL);

    // The copy is damaged or gone.
    for is_deleted in [false, true] {
        let setup = Setup::new();
        let camera = setup.camera();
        let id = setup.create(&setup.camera_options(&camera, true));
        setup.crash(id, Reached::Removing, 1);
        let copy = setup.path("library/a.png");
        if is_deleted {
            std::fs::remove_file(copy).unwrap();
        } else {
            std::fs::write(copy, "damaged").unwrap();
        }
        // Another one, so that the destination is not empty.
        std::fs::write(setup.path("library/notes.txt"), "").unwrap();
        reconnect(&setup, &camera);
        let report = setup.run(id).report();
        assert_eq!(report.not_removed.len(), 1);
        assert_eq!(setup.names("camera/DCIM"), ["a.png"]);
        assert_eq!(setup.catalog_names(), ALL);
    }
}

#[test]
fn test_photo_that_was_deleted_in_the_camera() {
    let setup = Setup::new();
    let camera = setup.camera();
    let id = setup.create(&setup.camera_options(&camera, false));
    // The library has the first photo already, but that is not recorded.
    setup.crash(id, Reached::Committed, 1);
    std::fs::rename(setup.path("camera/DCIM/a.png"), setup.path("a.png")).unwrap();
    std::fs::rename(setup.path("camera/DCIM/b.png"), setup.path("b.png")).unwrap();
    let camera = reconnect(&setup, &camera);
    let job = setup.run(id);
    let report = job.report();
    assert_eq!((job.state, report.added), (ImportJobState::Completed, 2));
    assert_eq!(report.failed.len(), 1, "{report:?}");
    assert!(report.failed[0].path.ends_with("DCIM/b.png"));
    assert!(report.failed[0].reason.contains("not on the camera"));

    std::fs::rename(setup.path("a.png"), setup.path("camera/DCIM/a.png")).unwrap();
    std::fs::rename(setup.path("b.png"), setup.path("camera/DCIM/b.png")).unwrap();
    reconnect(&setup, &camera);
    setup.store.retry_failed(id).unwrap();
    setup.check_complete(&setup.run(id), false, "tried again");
}

#[test]
fn test_forgetting_an_import_deletes_its_temporary_folder() {
    let setup = Setup::new();
    let camera = setup.camera();
    let id = setup.create(&setup.camera_options(&camera, false));
    setup.crash(id, Reached::Copied, 1);
    let staging = setup.path(&format!("library/.lumenark-import-{id}"));
    std::fs::create_dir(&staging).unwrap();
    std::fs::write(staging.join("b.png"), "a part").unwrap();
    setup.store.remove(id).unwrap();
    assert!(!staging.exists());
    assert!(setup.path("library").exists());
}

#[test]
fn test_reading_the_jobs_changes_nothing() {
    let setup = Setup::new();
    let camera = setup.camera();
    let id = setup.create(&setup.camera_options(&camera, false));
    let run = setup.store.start(&setup.catalog, id).unwrap();
    let state = || setup.store.read().unwrap().jobs[0].state;
    assert_eq!(state(), ImportJobState::Running);
    drop(run);
    let file = setup.path(&format!("import-jobs/{id}.json"));
    let content = std::fs::read(&file).unwrap();
    assert_eq!(state(), ImportJobState::Interrupted);
    assert_eq!(std::fs::read(&file).unwrap(), content);
}

#[test]
fn test_a_usb_camera_has_nothing_to_eject() {
    let setup = Setup::new();
    setup.card();
    let camera = setup.camera();
    let options = ejecting(setup.camera_options(&camera, false));
    let ejector = TestEjector::new(&setup, None);
    let job = ejector.run(setup.create(&options), &ImportProgress::default());
    assert_eq!(job.state, ImportJobState::Completed);
    let report = job.report();
    assert!(report.ejected.is_empty() && report.not_ejected.is_empty());
    assert!(ejector.left.borrow().is_empty());
}
