//! Tests with a simulated camera.

use std::collections::VecDeque;
use std::io::{Cursor, Write};
use std::sync::atomic::{AtomicUsize, Ordering};

use image::{Rgb, RgbImage};

use super::*;

/// What a test does with its camera, and what the camera has received.
#[derive(Default)]
struct Script {
    events: VecDeque<Event>,
    /// Files of the next shots.
    shots: VecDeque<Vec<CameraFile>>,
    failing_downloads: u32,
    is_unplugged: bool,
    has_no_preview: bool,
    settings: Vec<Setting>,
    ended_previews: u32,
    shown_previews: u32,
}

struct Simulated(Arc<Mutex<Script>>);

fn photo(folder: &str, name: &str) -> CameraFile {
    CameraFile {
        folder: folder.into(),
        name: name.into(),
    }
}

fn jpeg() -> Vec<u8> {
    let mut data = Cursor::new(Vec::new());
    let image = RgbImage::from_pixel(8, 6, Rgb([90; 3]));
    image.write_to(&mut data, image::ImageFormat::Jpeg).unwrap();
    data.into_inner()
}

impl TetherCamera for Simulated {
    fn info(&mut self) -> CameraInfo {
        CameraInfo {
            model: "Simulated".into(),
            firmware: Some("1.2".into()),
        }
    }

    fn settings(&mut self) -> Vec<Setting> {
        lock(&self.0).settings.clone()
    }

    fn change_setting(&mut self, kind: SettingKind, value: &str) -> Result<(), TetherError> {
        let mut script = lock(&self.0);
        let setting = script.settings.iter_mut().find(|s| s.kind == kind).unwrap();
        if !setting.choices.iter().any(|choice| choice == value) {
            return Err(TetherError::Other("Wrong value".into()));
        }
        setting.value = value.into();
        Ok(())
    }

    fn capture(&mut self) -> Result<Captured, TetherError> {
        let mut script = lock(&self.0);
        let Some(files) = script.shots.pop_front() else {
            return Err(TetherError::Other("Out of focus".into()));
        };
        script.events.push_back(Event::CaptureComplete);
        script.events.extend(files.into_iter().map(Event::NewFile));
        Ok(Captured::Soon)
    }

    fn next_event(&mut self, timeout: Duration) -> Result<Event, TetherError> {
        let mut script = lock(&self.0);
        if script.is_unplugged {
            return Err(TetherError::Disconnected);
        }
        if let Some(event) = script.events.pop_front() {
            return Ok(event);
        }
        drop(script);
        std::thread::sleep(timeout.min(Duration::from_millis(5)));
        Ok(Event::Nothing)
    }

    fn download(&mut self, photo: &CameraFile, mut file: &File) -> Result<(), TetherError> {
        let mut script = lock(&self.0);
        if script.failing_downloads > 0 {
            script.failing_downloads -= 1;
            file.write_all(b"incomplete").unwrap();
            return Err(TetherError::Busy);
        }
        file.write_all(photo.name.as_bytes()).unwrap();
        Ok(())
    }

    fn preview(&mut self) -> Result<Vec<u8>, TetherError> {
        let mut script = lock(&self.0);
        script.shown_previews += 1;
        match script.shown_previews {
            _ if script.has_no_preview => Err(TetherError::NotSupported),
            // The camera needs a moment at the start.
            1 => Err(TetherError::Busy),
            _ => Ok(jpeg()),
        }
    }

    fn end_previews(&mut self) {
        lock(&self.0).ended_previews += 1;
    }
}

struct Setup {
    dir: tempfile::TempDir,
    session: Tethering,
    photos: Arc<AtomicUsize>,
    found: Arc<Mutex<Vec<FoundCamera>>>,
}

fn camera(port: &str) -> FoundCamera {
    FoundCamera {
        model: "Camera".into(),
        port: port.into(),
    }
}

impl Setup {
    fn new(subfolders: SessionSubfolders) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let folder = SessionFolder::create(dir.path(), "Shoot", subfolders).unwrap();
        let photos = Arc::new(AtomicUsize::new(0));
        let found = Arc::new(Mutex::new(vec![camera("usb:1"), camera("usb:2")]));
        let count = Arc::clone(&photos);
        let list = Arc::clone(&found);
        let session = Tethering::with_finder(
            folder,
            Box::new(move || Ok(lock(&list).clone())),
            Arc::new(move |change| {
                if change == Change::NewPhoto {
                    count.fetch_add(1, Ordering::SeqCst);
                }
            }),
        );
        Self {
            dir,
            session,
            photos,
            found,
        }
    }

    fn connect(&mut self, port: &str, script: Script) -> Arc<Mutex<Script>> {
        let script = Arc::new(Mutex::new(script));
        let simulated = Simulated(Arc::clone(&script));
        self.session
            .connect_with(camera(port), move |_| Ok(Box::new(simulated)));
        let index = self.session.cameras().len() - 1;
        wait(|| self.session.cameras()[index].is_ready());
        script
    }

    fn wait_for_photos(&self, count: usize) {
        wait(|| self.photos.load(Ordering::SeqCst) == count);
    }

    /// All files of the session, and what they contain.
    fn files(&self) -> Vec<(String, String)> {
        let root = self.dir.path().join("Shoot");
        let mut files = Vec::new();
        let mut next = vec![root.clone()];
        while let Some(folder) = next.pop() {
            for entry in std::fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    next.push(path);
                    continue;
                }
                let name = path.strip_prefix(&root).unwrap().to_string_lossy();
                let content = std::fs::read_to_string(&path).unwrap();
                files.push((name.replace('\\', "/"), content));
            }
        }
        files.sort();
        files
    }

    fn names(&self) -> Vec<String> {
        self.files().into_iter().map(|(name, _)| name).collect()
    }
}

fn wait(is_done: impl Fn() -> bool) {
    let start = Instant::now();
    while !is_done() {
        assert!(start.elapsed() < Duration::from_secs(20), "Took too long");
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn shots(names: &[&[&str]], folder: &str) -> Script {
    let files = |names: &&[&str]| names.iter().map(|name| photo(folder, name)).collect();
    Script {
        shots: names.iter().map(files).collect(),
        ..Script::default()
    }
}

#[test]
fn test_captured_photos_are_saved_completely() {
    let mut setup = Setup::new(SessionSubfolders::None);
    let script = setup.connect(
        "usb:1",
        shots(&[&["IMG_1.CR3", "IMG_1.JPG"]], "/store/DCIM"),
    );
    lock(&script).failing_downloads = 2;
    let camera = &setup.session.cameras()[0];
    assert_eq!(camera.info().firmware.as_deref(), Some("1.2"));
    camera.capture();
    assert!(camera.is_capturing());
    setup.wait_for_photos(2);
    let expected = ["IMG_1.CR3", "IMG_1.JPG"].map(|name| (name.to_string(), name.to_string()));
    assert_eq!(setup.files(), expected);
    wait(|| !camera.is_capturing());
    assert_eq!(camera.problem(), None);

    // Videos stay on the camera. The button of the camera works too.
    let new = ["MVI_2.MOV", "IMG_3.JPG"].map(|name| Event::NewFile(photo("/store/DCIM", name)));
    lock(&script).events.extend(new);
    setup.wait_for_photos(3);
    assert_eq!(setup.names(), ["IMG_1.CR3", "IMG_1.JPG", "IMG_3.JPG"]);
}

#[test]
fn test_photos_without_a_card_get_names_of_the_session() {
    let mut setup = Setup::new(SessionSubfolders::None);
    std::fs::write(setup.dir.path().join("Shoot/Shoot_0001.jpg"), "old").unwrap();
    let files: [&[&str]; 3] = [
        &["capt0000.cr3", "capt0001.jpg"],
        &["capt0002.cr3", "capt0003.jpg"],
        &["capt0004.jpg"],
    ];
    setup.connect("usb:1", shots(&files, "/"));
    for count in [2, 4, 5] {
        setup.session.cameras()[0].capture();
        setup.wait_for_photos(count);
    }
    let expected = [
        ("Shoot_0001.jpg", "old"),
        ("Shoot_0002.cr3", "capt0000.cr3"),
        ("Shoot_0002.jpg", "capt0001.jpg"),
        ("Shoot_0003.cr3", "capt0002.cr3"),
        ("Shoot_0003.jpg", "capt0003.jpg"),
        ("Shoot_0004.jpg", "capt0004.jpg"),
    ];
    let expected = expected.map(|(name, content)| (name.to_string(), content.to_string()));
    assert_eq!(setup.files(), expected);
}

#[test]
fn test_two_cameras_with_the_same_names() {
    let mut setup = Setup::new(SessionSubfolders::None);
    let files: [&[&str]; 1] = [&["IMG_1.CR3", "IMG_1.JPG"]];
    let first = setup.connect("usb:1", shots(&files, "/store/DCIM"));
    setup.connect("usb:2", shots(&files, "/store/DCIM"));
    wait(|| setup.session.available() == Ok(Vec::new()));
    setup.session.cameras()[1].capture();
    setup.wait_for_photos(2);
    assert_eq!(lock(&first).shots.len(), 1);
    setup.session.cameras()[0].capture();
    setup.wait_for_photos(4);
    let expected = ["IMG_1-2.CR3", "IMG_1-2.JPG", "IMG_1.CR3", "IMG_1.JPG"];
    assert_eq!(setup.names(), expected);
}

#[test]
fn test_subfolders() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("A_B");
    std::fs::create_dir(&path).unwrap();
    for number in 1..100 {
        std::fs::write(path.join(format!("{number}.jpg")), "x").unwrap();
    }
    // Pairs are one shot.
    std::fs::write(path.join("1.cr3"), "x").unwrap();
    let create = |subfolders| SessionFolder::create(dir.path(), " A/B ", subfolders).unwrap();
    let folder = create(SessionSubfolders::ByShotNumber);
    assert_eq!(folder.path(), path);
    let mut last = None;
    let mut reserve = |folder: &SessionFolder, name| {
        let path = folder.reserve(&photo("/store", name), &mut last).unwrap();
        path.strip_prefix(dir.path().join("A_B"))
            .unwrap()
            .to_path_buf()
    };
    assert_eq!(reserve(&folder, "a.jpg"), Path::new("0001-0100/a.jpg"));
    assert_eq!(reserve(&folder, "b.jpg"), Path::new("0101-0200/b.jpg"));
    // Stays with its shot.
    assert_eq!(reserve(&folder, "b.cr3"), Path::new("0101-0200/b.cr3"));

    let by_hour = reserve(&create(SessionSubfolders::ByHour), "c.jpg");
    let hour = by_hour.parent().unwrap().to_str().unwrap().to_string();
    assert_eq!((hour.len(), &hour[10..11], &hour[13..]), (14, "_", "h"));
    let relative = SessionFolder::create(Path::new("x"), "A", SessionSubfolders::None);
    assert!(matches!(relative, Err(ServiceError::RelativeDestination)));
}

#[test]
fn test_settings_and_problems() {
    let mut setup = Setup::new(SessionSubfolders::None);
    let iso = |value: &str| Setting {
        kind: SettingKind::Iso,
        value: value.into(),
        choices: vec!["100".into(), "200".into()],
        is_fixed: false,
    };
    let script = setup.connect(
        "usb:1",
        Script {
            settings: vec![iso("100")],
            ..Script::default()
        },
    );
    let camera = &setup.session.cameras()[0];
    wait(|| camera.settings() == [iso("100")]);
    camera.change_setting(SettingKind::Iso, "200");
    wait(|| lock(&script).settings == [iso("200")]);
    camera.change_setting(SettingKind::Iso, "400");
    wait(|| camera.problem().is_some());
    // The camera has the last word.
    wait(|| camera.settings() == [iso("200")]);

    // Changed with a wheel of the camera.
    lock(&script).settings = vec![iso("100")];
    lock(&script).events.push_back(Event::SettingChanged);
    wait(|| camera.settings() == [iso("100")]);

    camera.capture();
    let problem = || camera.problem().unwrap_or_default();
    wait(|| problem() == "The camera did not take a photo: Out of focus");
    assert!(!camera.is_capturing());
}

#[test]
fn test_live_view() {
    let mut setup = Setup::new(SessionSubfolders::None);
    let script = setup.connect("usb:1", shots(&[&["IMG_1.JPG"]], "/store"));
    let camera = &setup.session.cameras()[0];
    camera.show_live_view(true);
    wait(|| camera.frame().is_some_and(|frame| frame.number > 1));
    let frame = camera.frame().unwrap();
    assert_eq!((frame.size, frame.rgba.len()), ([8, 6], 8 * 6 * 4));
    camera.capture();
    setup.wait_for_photos(1);
    assert!(camera.is_live());
    camera.show_live_view(false);
    wait(|| lock(&script).ended_previews == 1);
    wait(|| camera.frame().is_none());

    lock(&script).has_no_preview = true;
    camera.show_live_view(true);
    wait(|| camera.problem().is_some());
    assert!(!camera.is_live());
}

#[test]
fn test_disconnecting_saves_the_last_photo() {
    let mut setup = Setup::new(SessionSubfolders::None);
    setup.connect("usb:1", shots(&[&["IMG_1.JPG"]], "/store"));
    setup.session.cameras()[0].capture();
    setup.session.end();
    wait(|| setup.session.has_ended());
    assert_eq!(setup.names(), ["IMG_1.JPG"]);
    assert!(setup.session.remove_lost().is_empty());
    assert_eq!(setup.session.available().unwrap().len(), 2);
}

#[test]
fn test_lost_cameras_are_removed() {
    let mut setup = Setup::new(SessionSubfolders::None);
    let script = setup.connect("usb:1", Script::default());
    let silent = setup.connect("usb:2", Script::default());
    wait(|| setup.session.available() == Ok(Vec::new()));
    assert!(setup.session.remove_lost().is_empty());
    lock(&script).is_unplugged = true;
    wait(|| setup.session.cameras()[0].has_ended());
    let lost = || TetherError::Disconnected.to_string();
    let expected = vec![("Simulated".to_string(), lost())];
    assert_eq!(setup.session.remove_lost(), expected);

    // This one does not say that it was unplugged.
    lock(&setup.found).clear();
    let start = Instant::now();
    while setup.session.remove_lost() != expected {
        assert!(start.elapsed() < Duration::from_secs(20));
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!(!lock(&silent).is_unplugged);

    (setup.session).connect_with(camera("usb:3"), |_| Err(TetherError::InUse));
    wait(|| setup.session.cameras()[0].has_ended());
    let expected = vec![("Camera".to_string(), TetherError::InUse.to_string())];
    assert_eq!(setup.session.remove_lost(), expected);
}

#[test]
fn test_values_are_shown_like_on_a_camera() {
    use SettingKind::*;
    for (kind, value, expected) in [
        (ShutterSpeed, "0.0100s", "1/100"),
        (ShutterSpeed, "0.0012s", "1/800"),
        (ShutterSpeed, "0.0001s", "1/10000"),
        (ShutterSpeed, "1.0000s", "1 s"),
        (ShutterSpeed, "1/250", "1/250"),
        (ShutterSpeed, "bulb", "bulb"),
        (Aperture, "8", "f/8"),
        (Aperture, "f/2.8", "f/2.8"),
        (ExposureCompensation, "-0.333", "−0.3"),
        (ExposureCompensation, "1", "+1"),
        (ExposureCompensation, "0", "0"),
        (Iso, "Auto", "Auto"),
        (Storage, "Memory card", "Also the memory card"),
    ] {
        assert_eq!(setting_text(kind, value), expected);
    }
}

/// Needs libgphoto2 with its virtual camera, see `lumenark-tether/tests/virtual_camera.rs`.
#[test]
fn test_session_with_the_virtual_camera() {
    if std::env::var_os("VCAMERADIR").is_none() {
        eprintln!("Skipped, because there is no virtual camera");
        return;
    }
    let dir = tempfile::tempdir().unwrap();
    let folder = SessionFolder::create(dir.path(), "Shoot", SessionSubfolders::None).unwrap();
    let photos = Arc::new(AtomicUsize::new(0));
    let count = Arc::clone(&photos);
    let on_photo = move || {
        count.fetch_add(1, Ordering::SeqCst);
    };
    let mut session = Tethering::start(folder, on_photo, || {});
    let start = Instant::now();
    wait(|| session.available().is_ok_and(|cameras| !cameras.is_empty()));
    assert!(start.elapsed() < Duration::from_secs(3));
    let found = session.available().unwrap().remove(0);
    session.connect(found);
    wait(|| !session.cameras()[0].settings().is_empty());
    for expected in 1..=3 {
        wait(|| !session.cameras()[0].is_capturing());
        session.cameras()[0].capture();
        wait(|| photos.load(Ordering::SeqCst) == expected);
    }
    // Longer than it takes to notice that a camera is missing.
    std::thread::sleep(FIND_INTERVAL * 3);
    assert!(session.remove_lost().is_empty());
    assert_eq!(session.cameras()[0].problem(), None);
    drop(session);
    assert_eq!(
        std::fs::read_dir(dir.path().join("Shoot")).unwrap().count(),
        3
    );
}
