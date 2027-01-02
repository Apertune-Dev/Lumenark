use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use lumenark_core::{
    ApiKey, BrushStroke, EditGraph, FolderId, ImageFormat, ImageRef, Layer, Mask, MaskCombine,
    MaskComponent, MaskShape, MemberRights,
};
use lumenark_hub::HubAddress;
use serde_json::{Value, json};
use tokio::runtime::Runtime;

use super::*;
use crate::hub::delete_received_photos;
use crate::hub::shared_files::MAX_REQUESTS;
use crate::{ApiKeyStore, Library};

const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
/// Only for noticing that something never happens. Computers with much else to do are slow.
const LONG: Duration = Duration::from_secs(180);

const FAST: Times = Times {
    tick: Duration::from_millis(20),
    longest_wait: Duration::from_millis(200),
    longest_break: Duration::from_millis(200),
    without_events: Duration::from_secs(600),
    thorough: Duration::from_secs(600),
    retry: [Duration::from_millis(20), Duration::from_millis(100)],
    files: Duration::from_millis(50),
    files_after_sync: Duration::from_millis(20),
    upload_wait: Duration::from_millis(10),
    ask_again: Duration::from_millis(20),
};

/// The part of a Hub that shared projects need. The conflicts are tested with `sync`.
struct FakeHub {
    project: Uuid,
    log: Mutex<Vec<Value>>,
    is_down: AtomicBool,
    refuses_key: AtomicBool,
    has_ended: AtomicBool,
    pushes: Mutex<usize>,
    /// How long a push takes, and when each one started and ended.
    push_time: Mutex<Duration>,
    push_times: Mutex<Vec<[Instant; 2]>>,
    has_originals: AtomicBool,
    deletes_files: AtomicBool,
    files: Mutex<Vec<FakeFile>>,
    /// Galleries with something new that nobody was told about.
    feedback: Mutex<Vec<Uuid>>,
    /// Damage the next original.
    damages: AtomicBool,
    /// How often everybody was told that somebody needs a file.
    calls: AtomicUsize,
}

struct FakeFile {
    id: Uuid,
    record: Value,
    kind: String,
    bytes: Option<Vec<u8>>,
    was_sent: bool,
}

impl FakeHub {
    fn answer(&self, line: &str, body: &Value) -> (u16, Value) {
        let error = |status, code: &str| (status, json!({"error": {"code": code}}));
        if self.refuses_key.load(Ordering::SeqCst) {
            return error(401, "unauthorized");
        }
        let mut log = self.log.lock().unwrap();
        let last = log.len();
        if line == "GET /api/v1/projects" {
            let project = json!({"id": self.project, "name": "Trip", "role": "edit",
                                 "original_sync_enabled": self.has_originals.load(Ordering::SeqCst)});
            return (200, json!([project]));
        }
        if self.has_ended.load(Ordering::SeqCst) {
            return error(403, "membership_ended");
        }
        if let Some((_, query)) = line.split_once("changes?since=") {
            let since = query.split('&').next().unwrap().parse::<usize>().unwrap();
            let new = &log[since.min(last)..];
            let files = self.files.lock().unwrap();
            let open = files.iter().filter(|f| f.bytes.is_none() && !f.was_sent);
            let open =
                open.map(|f| json!({"id": f.id, "record_id": f.record, "file_kind": f.kind}));
            let open: Vec<_> = open.collect();
            return (
                200,
                json!({"changes": new, "cursor": last, "pending_file_requests": open}),
            );
        }
        assert!(line.starts_with("POST"), "{line}");
        *self.pushes.lock().unwrap() += 1;
        let start = Instant::now();
        std::thread::sleep(*self.push_time.lock().unwrap());
        self.push_times
            .lock()
            .unwrap()
            .push([start, Instant::now()]);
        let mut results = Vec::new();
        for change in body["changes"].as_array().unwrap() {
            let mut change = change.clone();
            change["seq"] = json!(log.len() + 1);
            change["author_display_name"] = "Anna".into();
            change["delete_files"] = self.deletes_files.load(Ordering::SeqCst).into();
            results.push(json!({"id": change["id"], "status": "accepted", "seq": change["seq"]}));
            log.push(change);
        }
        (200, json!({"results": results, "cursor": log.len()}))
    }

    /// Requests about files, whose content is not JSON.
    fn answer_file(&self, line: &str, body: &[u8]) -> Option<(u16, Vec<u8>)> {
        let error = |status, code: &str| {
            let text = json!({"error": {"code": code}}).to_string();
            Some((status, text.into_bytes()))
        };
        let mut files = self.files.lock().unwrap();
        if line.starts_with("POST") && line.ends_with("/file-requests") {
            let request: Value = serde_json::from_slice(body).unwrap();
            let id = Uuid::new_v4();
            files.push(FakeFile {
                id,
                record: request["record_id"].clone(),
                kind: request["file_kind"].as_str().unwrap().into(),
                bytes: None,
                was_sent: false,
            });
            return Some((201, json!({"id": id}).to_string().into_bytes()));
        }
        let (method, rest) = line.split_once(" /api/v1/file-requests/")?;
        let id: Uuid = rest.trim_end_matches("/file").parse().unwrap();
        let Some(file) = files.iter_mut().find(|file| file.id == id) else {
            return error(404, "not_found");
        };
        match method {
            "PUT" if file.bytes.is_some() || file.was_sent => error(409, "not_pending"),
            "PUT" => {
                file.bytes = Some(body.to_vec());
                Some((200, b"{}".to_vec()))
            }
            "GET" if file.was_sent => error(404, "not_found"),
            "GET" => {
                let Some(mut bytes) = file.bytes.take() else {
                    return error(409, "not_ready");
                };
                file.was_sent = true;
                if file.kind == "original" && self.damages.swap(false, Ordering::SeqCst) {
                    bytes[100] ^= 1;
                }
                Some((200, bytes))
            }
            _ => {
                files.retain(|file| file.id != id);
                Some((204, Vec::new()))
            }
        }
    }

    fn send_events(&self, mut stream: TcpStream) {
        let head = "HTTP/1.1 200 X\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n";
        let mut sent = None;
        let mut told = HashSet::new();
        let mut called = self.calls.load(Ordering::SeqCst);
        let _ = stream.write_all(head.as_bytes());
        while !self.is_down.load(Ordering::SeqCst) {
            let last = self.log.lock().unwrap().len();
            if sent.replace(last) != Some(last) {
                let data = json!({"project_id": self.project, "seq": last});
                if write!(stream, "event: changes\ndata: {data}\n\n").is_err() {
                    return;
                }
            }
            for share in self.feedback.lock().unwrap().drain(..) {
                let data = json!({"share_id": share});
                let _ = write!(stream, "event: feedback\ndata: {data}\n\n");
            }
            let calls = self.calls.load(Ordering::SeqCst);
            if std::mem::replace(&mut called, calls) != calls {
                let id = Uuid::new_v4();
                let data = json!({"project_id": self.project, "request_id": id,
                                  "record_id": id, "file_kind": "preview"});
                let _ = write!(stream, "event: file_requested\ndata: {data}\n\n");
            }
            let files = self.files.lock().unwrap();
            let ready = files.iter().filter(|file| file.bytes.is_some());
            let ready: Vec<_> = ready.map(|file| file.id).collect();
            drop(files);
            for request in ready.into_iter().filter(|id| told.insert(*id)) {
                let data = json!({"project_id": self.project, "request_id": request});
                let _ = write!(stream, "event: file_ready\ndata: {data}\n\n");
            }
            std::thread::sleep(Duration::from_millis(5));
        }
    }

    fn handle(&self, mut stream: TcpStream) {
        let mut reader = BufReader::new(&stream);
        let mut line = String::new();
        if reader.read_line(&mut line).unwrap_or(0) == 0 || self.is_down.load(Ordering::SeqCst) {
            return;
        }
        let mut length = 0;
        loop {
            let mut header = String::new();
            reader.read_line(&mut header).unwrap();
            let header = header.trim().to_lowercase();
            if header.is_empty() {
                break;
            }
            if let Some(value) = header.strip_prefix("content-length:") {
                length = value.trim().parse().unwrap();
            }
        }
        let mut body = vec![0; length];
        reader.read_exact(&mut body).unwrap();
        let line = line.trim().trim_end_matches(" HTTP/1.1");
        if line == "GET /api/v1/events" && !self.refuses_key.load(Ordering::SeqCst) {
            return self.send_events(stream);
        }
        let (status, answer) = self.answer_file(line, &body).unwrap_or_else(|| {
            let body = serde_json::from_slice(&body).unwrap_or_default();
            let (status, answer) = self.answer(line, &body);
            (status, answer.to_string().into_bytes())
        });
        let length = answer.len();
        let head = format!("HTTP/1.1 {status} X\r\nContent-Length: {length}");
        let _ = write!(stream, "{head}\r\nConnection: close\r\n\r\n");
        let _ = stream.write_all(&answer);
    }
}

/// Moves files to a folder.
struct TestTrash(PathBuf);

impl TrashMover for TestTrash {
    fn move_to_trash(&self, path: &std::path::Path) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.0)?;
        let target = self.0.join(path.file_name().unwrap());
        std::fs::rename(path, target)
    }
}

struct Setup {
    hub: Arc<FakeHub>,
    runtime: Runtime,
    connection: HubConnection,
    times: Times,
}

impl Setup {
    fn new() -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let hub = Arc::new(FakeHub {
            project: Uuid::new_v4(),
            log: Mutex::default(),
            is_down: AtomicBool::new(false),
            refuses_key: AtomicBool::new(false),
            has_ended: AtomicBool::new(false),
            pushes: Mutex::default(),
            push_time: Mutex::default(),
            push_times: Mutex::default(),
            has_originals: AtomicBool::new(false),
            deletes_files: AtomicBool::new(false),
            files: Mutex::default(),
            feedback: Mutex::default(),
            damages: AtomicBool::new(false),
            calls: AtomicUsize::new(0),
        });
        let shared = Arc::clone(&hub);
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let (hub, stream) = (Arc::clone(&shared), stream.unwrap());
                std::thread::spawn(move || hub.handle(stream));
            }
        });
        let address = HubAddress::parse("127.0.0.1", Some(port)).unwrap();
        let keys = Arc::new(ApiKeyStore::with_keychain(|| {
            Ok(keyring_core::mock::Store::new()?)
        }));
        let connection = HubConnection::new(address, Arc::clone(&keys), Vec::new());
        let key = ApiKey::new(KEY).unwrap();
        keys.save_permanently(&connection.key_name(), &key).unwrap();
        Self {
            hub,
            runtime: Runtime::new().unwrap(),
            connection,
            times: FAST,
        }
    }
}

struct Computer {
    dir: tempfile::TempDir,
    catalog: Catalog,
    folder: FolderId,
    watch: ProjectWatch,
}

impl Computer {
    fn new(setup: &Setup, is_first: bool) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let catalog = Catalog::create(&dir.path().join("test.lumcat")).unwrap();
        let (id, server) = (setup.hub.project, setup.connection.server());
        let folder = if is_first {
            let folder = catalog.create_project("Trip").unwrap();
            catalog.share_project(folder, id, server, true).unwrap();
            folder
        } else {
            let settings = SharedSettings {
                rights: MemberRights::Edit,
                has_originals: false,
                deletes_files: false,
            };
            catalog.join_project("Trip", id, server, settings).unwrap()
        };
        Self {
            watch: Self::watch(setup, &catalog, &dir),
            dir,
            catalog,
            folder,
        }
    }

    fn watch(setup: &Setup, catalog: &Catalog, dir: &tempfile::TempDir) -> ProjectWatch {
        let dir = dir.path();
        let watch = ProjectWatch::start_with(
            catalog,
            setup.connection.clone(),
            dir.join("shared"),
            Arc::new(Renderer::cpu()),
            setup.runtime.handle().clone(),
            || {},
            (setup.times, Box::new(TestTrash(dir.join("trash")))),
        );
        watch.unwrap()
    }

    fn add_photo(&self, name: &str) -> ImageId {
        let path = PathBuf::from(format!("/{name}.jpg"));
        let image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, name.into());
        self.catalog.insert_image(&image).unwrap();
        self.catalog
            .add_to_folder(self.folder, &[image.id])
            .unwrap();
        image.id
    }

    /// A photo with a file.
    fn add_real_photo(&self) -> ImageRef {
        let path = self.dir.path().join("real.jpg");
        let pixels = image::RgbImage::from_fn(90, 60, |x, y| image::Rgb([x as u8, y as u8, 90]));
        pixels.save(&path).unwrap();
        let hash = lumenark_core::compute_file_hash(&path).unwrap();
        let image = ImageRef::new(path, 90, 60, ImageFormat::Jpeg, hash);
        self.catalog.insert_image(&image).unwrap();
        self.catalog
            .add_to_folder(self.folder, &[image.id])
            .unwrap();
        image
    }

    fn only_photo(&self) -> Option<ImageRef> {
        self.catalog.list_images().unwrap().pop()
    }

    fn has_no_open_requests(&self, project: Uuid) -> bool {
        self.catalog.sent_file_requests(project).unwrap().is_empty()
    }

    fn has_unsent_changes(&self, setup: &Setup) -> bool {
        self.catalog.has_unsent_changes(setup.hub.project).unwrap()
    }

    fn ratings(&self) -> Vec<u8> {
        let images = self.catalog.list_images().unwrap();
        images.iter().map(|image| image.rating).collect()
    }
}

fn wait_for(what: &str, mut is_done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !is_done() {
        assert!(start.elapsed() < LONG, "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn test_huge_retry_after_does_not_stop_syncing() {
    let mut pause = Pause::default();
    // A malicious Hub asks for a pause that does not fit into an Instant.
    pause.extend(&FAST, &HubError::Busy(Duration::from_secs(u64::MAX)));
    let until = pause.until.expect("the pause is set");
    let left = until.saturating_duration_since(Instant::now());
    assert!(left <= MAX_BUSY, "a huge Retry-After pauses for {left:?}");
}

#[test]
fn test_retry_after_is_clamped_to_the_maximum() {
    // Above the maximum, the wait is as long as the maximum.
    let asked = Duration::from_secs(60 * 60);
    assert_eq!(wait_after(&FAST, 0, &HubError::Busy(asked)), MAX_BUSY);
    // Below it, the Hub gets the pause it asks for.
    let asked = Duration::from_secs(60);
    assert_eq!(wait_after(&FAST, 0, &HubError::Busy(asked)), asked);
    // Without a Busy error, the wait grows with the failures as before.
    assert_eq!(wait_after(&FAST, 0, &HubError::NotFound), FAST.retry[0]);
    assert_eq!(wait_after(&FAST, 3, &HubError::NotFound), FAST.retry[1]);
}

#[test]
fn test_changes_appear_on_the_other_computer() {
    let setup = Setup::new();
    let a = Computer::new(&setup, true);
    let b = Computer::new(&setup, false);
    let photo = a.add_photo("photo");
    wait_for("the photo", || b.ratings() == [0]);
    a.catalog.set_rating(&[photo], 4).unwrap();
    wait_for("the rating", || b.ratings() == [4]);
    let mut photos = 0;
    wait_for("both reports", || {
        while let Some(report) = b.watch.next_report() {
            assert_eq!(report.project, setup.hub.project);
            photos += report.changes.images.len();
        }
        photos >= 2
    });

    // And back. The rights that the Hub told are stored.
    let copy = b.catalog.list_images().unwrap()[0].id;
    b.catalog.set_rating(&[copy], 2).unwrap();
    wait_for("the way back", || a.ratings() == [2]);
    let project = a.catalog.shared_project(setup.hub.project).unwrap();
    let project = project.unwrap();
    assert_eq!(
        (project.rights, project.has_originals),
        (MemberRights::Edit, false)
    );

    // Then it is quiet.
    let synced = Some(&ProjectState::Synced);
    let is_synced =
        |computer: &Computer| computer.watch.status().projects.get(&setup.hub.project) == synced;
    wait_for("the end", || is_synced(&a) && is_synced(&b));
    let pushes = *setup.hub.pushes.lock().unwrap();
    let revision = a.watch.status().revision;
    std::thread::sleep(FAST.tick * 10);
    assert_eq!(*setup.hub.pushes.lock().unwrap(), pushes);
    assert_eq!(a.watch.status().revision, revision);
}

#[test]
fn test_changes_wait_while_the_hub_is_off() {
    let setup = Setup::new();
    let a = Computer::new(&setup, true);
    let photo = a.add_photo("photo");
    wait_for("the photo", || !setup.hub.log.lock().unwrap().is_empty());
    setup.hub.is_down.store(true, Ordering::SeqCst);
    wait_for("the problem", || a.watch.status().problem.is_some());
    assert!(!a.watch.status().has_stopped);
    a.catalog.set_rating(&[photo], 3).unwrap();
    let sent = setup.hub.log.lock().unwrap().len();
    std::thread::sleep(FAST.tick * 10);
    assert_eq!(setup.hub.log.lock().unwrap().len(), sent);

    setup.hub.is_down.store(false, Ordering::SeqCst);
    wait_for("the rating", || setup.hub.log.lock().unwrap().len() > sent);
    wait_for("the connection", || a.watch.status().problem.is_none());
}

#[test]
fn test_end_of_the_access() {
    let setup = Setup::new();
    let a = Computer::new(&setup, true);
    let photo = a.add_photo("photo");
    wait_for("the photo", || !setup.hub.log.lock().unwrap().is_empty());
    setup.hub.has_ended.store(true, Ordering::SeqCst);
    a.catalog.set_rating(&[photo], 3).unwrap();
    let mut report = None;
    wait_for("the report", || {
        report = a.watch.next_report();
        report.as_ref().is_some_and(|report| report.has_ended)
    });
    let project = a.catalog.shared_project(setup.hub.project).unwrap();
    assert!(project.unwrap().has_ended);
    assert_eq!(a.ratings(), [3]);

    // Without a key, the user has to do something.
    setup.hub.refuses_key.store(true, Ordering::SeqCst);
    let b = Computer::new(&setup, false);
    wait_for("the key", || b.watch.status().has_stopped);
    assert_eq!(b.watch.status().problem, Some(HubError::KeyRefused));

    // It ends at once, so that a backup can replace the catalog.
    let start = Instant::now();
    drop((a, b));
    assert!(start.elapsed() < Duration::from_secs(5));
}

#[test]
fn test_files_arrive() {
    let setup = Setup::new();
    let project = setup.hub.project;
    setup.hub.has_originals.store(true, Ordering::SeqCst);
    setup.hub.damages.store(true, Ordering::SeqCst);
    let a = Computer::new(&setup, true);
    let own = a.add_real_photo();
    let copy = a.catalog.create_variant(own.id).unwrap();
    a.catalog.add_to_folder(a.folder, &[copy.id]).unwrap();
    let b = Computer::new(&setup, false);
    let is_here = || {
        let photos = b.catalog.list_images().unwrap();
        photos.len() == 2 && b.catalog.awaited_photos().unwrap().is_empty()
    };
    wait_for("the originals", is_here);

    // The first one was damaged, so it was sent again. Both photos use it.
    let files = setup.hub.files.lock().unwrap();
    let originals = files.iter().filter(|file| file.kind == "original").count();
    assert_eq!(originals, 2);
    drop(files);
    let photos = b.catalog.list_images().unwrap();
    assert_eq!(photos[0].path, photos[1].path);
    assert!(photos[0].path.starts_with(b.dir.path().join("shared")));
    let read = |path: &PathBuf| std::fs::read(path).unwrap();
    assert_eq!(read(&photos[0].path), read(&own.path));
    let mut has_told = false;
    wait_for("the report", || {
        while let Some(report) = b.watch.next_report() {
            has_told |= report.is_files && report.changes.images.len() == 2;
        }
        has_told
    });
    wait_for("the end", || b.has_no_open_requests(project));
    let previews = b.dir.path().join(format!("shared/{project}/previews"));
    wait_for("no leftovers", || {
        std::fs::read_dir(&previews).unwrap().count() < 2
    });

    // Now it can be edited there as well.
    let set = |graph: &mut EditGraph| {
        graph.base.light.exposure = 1.0;
        Ok(())
    };
    assert!(crate::change_edit_graph(&b.catalog, photos[0].id, set).unwrap());
}

/// The Hub does not tell the other computers of the same person what this one needs.
#[test]
fn test_many_files_arrive_without_breaks() {
    let mut setup = Setup::new();
    // Too long for this test. So the first computer has to look sooner while it sends files.
    setup.times.files = Duration::from_secs(600);
    let mut a = Computer::new(&setup, true);
    let photo = a.add_real_photo();
    let others = 3 * MAX_REQUESTS + 5;
    let day = chrono::NaiveDate::from_ymd_opt(2026, 6, 1).unwrap();
    for i in 0..others {
        let mut image = ImageRef {
            id: ImageId::new(),
            variant: i as u32 + 1,
            ..photo.clone()
        };
        // Neither in the order of the import nor in that of the names.
        image.captured_at = day.and_hms_opt(12, (i * 31 % 60) as u32, i as u32 / 60);
        image.has_capture_time = true;
        a.catalog.insert_image(&image).unwrap();
        a.catalog.add_to_folder(a.folder, &[image.id]).unwrap();
    }
    wait_for("the photos", || {
        setup.hub.log.lock().unwrap().len() > others && !a.has_unsent_changes(&setup)
    });
    drop(a.watch);
    // Long enough to send everything that it knows about.
    setup.times.tick = Duration::from_secs(1);
    a.watch = Computer::watch(&setup, &a.catalog, &a.dir);
    setup.times.tick = FAST.tick;
    let b = Computer::new(&setup, false);
    wait_for("the requests", || {
        setup.hub.files.lock().unwrap().len() == MAX_REQUESTS
    });

    // Those at the top of the library are the first ones.
    let asked: HashSet<_> = {
        let files = setup.hub.files.lock().unwrap();
        files.iter().map(|file| file.record.to_string()).collect()
    };
    let awaited = b.catalog.awaited_photos().unwrap();
    let library = Library::load(&b.catalog).unwrap();
    assert_eq!(library.images().len(), others + 1);
    let top = library.images()[..MAX_REQUESTS].iter();
    let top: HashSet<_> = top
        .map(|image| json!(awaited[&image.id].record).to_string())
        .collect();
    assert_eq!(asked, top);

    // It is told only once.
    setup.hub.calls.fetch_add(1, Ordering::SeqCst);
    wait_for("all previews", || {
        let photos = b.catalog.awaited_photos().unwrap();
        photos.values().all(|photo| photo.has_preview)
    });
}

#[test]
fn test_previews_instead_of_originals() {
    let setup = Setup::new();
    let project = setup.hub.project;
    let a = Computer::new(&setup, true);
    let own = a.add_real_photo();
    let b = Computer::new(&setup, false);
    let state = || {
        let photo = b.only_photo()?;
        b.catalog.awaited_photos().unwrap().remove(&photo.id)
    };
    wait_for("the preview", || state().is_some_and(|s| s.has_preview));
    let photo = b.only_photo().unwrap();
    let awaited = state().unwrap();
    assert!(!awaited.is_waiting() && !photo.path.exists());
    let path = crate::preview_path(&b.dir.path().join("shared"), project, awaited.record);
    let brightness = || image::open(&path).unwrap().to_rgb8().get_pixel(45, 30).0[1];
    let before = brightness();

    // Edits need the original.
    let set = |graph: &mut EditGraph| {
        graph.base.light.exposure = 1.0;
        Ok(())
    };
    let result = crate::change_edit_graph(&b.catalog, photo.id, set);
    let is_refused = |e| matches!(e, ServiceError::Catalog(CatalogError::NoOriginal));
    assert!(result.is_err_and(is_refused));
    b.catalog.set_rating(&[photo.id], 3).unwrap();
    wait_for("the rating", || a.ratings() == [3]);

    // Those of others come with a new preview.
    assert!(crate::change_edit_graph(&a.catalog, own.id, set).unwrap());
    wait_for("the new preview", || brightness() > before + 6);
    wait_for("the end", || !state().unwrap().is_waiting());

    // Nobody gets an original by asking for it.
    let files = &setup.hub.files;
    assert!(files.lock().unwrap().iter().all(|f| f.kind == "rendition"));
    files.lock().unwrap().push(FakeFile {
        id: Uuid::new_v4(),
        record: json!(awaited.record),
        kind: "original".into(),
        bytes: None,
        was_sent: false,
    });
    std::thread::sleep(FAST.files * 6);
    assert!(files.lock().unwrap().last().unwrap().bytes.is_none());

    // The photo stays with its preview if somebody removes it.
    a.catalog
        .remove_from_folders(&[a.folder], &[own.id])
        .unwrap();
    wait_for("the removal", || {
        !b.catalog.removed_by_others().unwrap().is_empty()
    });
    assert!(b.only_photo().is_some() && path.exists());
}

#[test]
fn test_changed_file_is_not_sent() {
    let setup = Setup::new();
    setup.hub.has_originals.store(true, Ordering::SeqCst);
    let a = Computer::new(&setup, true);
    let own = a.add_real_photo();
    std::fs::write(&own.path, "something else").unwrap();
    let b = Computer::new(&setup, false);
    wait_for("the requests", || {
        setup.hub.files.lock().unwrap().len() == 2
    });
    std::thread::sleep(FAST.files * 6);
    let files = setup.hub.files.lock().unwrap();
    assert!(
        files
            .iter()
            .all(|file| file.bytes.is_none() && !file.was_sent)
    );
    assert_eq!(b.catalog.awaited_photos().unwrap().len(), 1);
}

#[test]
fn test_files_arrive_after_joining_again() {
    let setup = Setup::new();
    let project = setup.hub.project;
    let a = Computer::new(&setup, true);
    a.add_real_photo();
    let b = Computer::new(&setup, false);
    let has_preview = || {
        let photos = b.catalog.awaited_photos().unwrap();
        photos.into_values().any(|photo| photo.has_preview)
    };
    wait_for("the preview", has_preview);
    b.catalog.stop_sharing(project).unwrap();
    assert!(b.catalog.awaited_photos().unwrap().is_empty());

    setup.hub.has_originals.store(true, Ordering::SeqCst);
    let settings = SharedSettings {
        rights: MemberRights::Edit,
        has_originals: true,
        deletes_files: false,
    };
    a.catalog.update_shared_project(project, settings).unwrap();
    let server = setup.connection.server();
    b.catalog
        .join_project("Again", project, server, settings)
        .unwrap();
    wait_for("the original", || {
        let photos = b.catalog.list_images().unwrap();
        photos.len() == 2 && photos.iter().all(|photo| photo.path.exists())
    });
    wait_for("the end", || b.catalog.awaited_photos().unwrap().is_empty());
}

#[test]
fn test_files_removed_for_everyone_go_to_the_trash() {
    let setup = Setup::new();
    setup.hub.has_originals.store(true, Ordering::SeqCst);
    let a = Computer::new(&setup, true);
    let photo = a.add_real_photo();
    let b = Computer::new(&setup, false);
    wait_for("the original", || {
        b.only_photo().is_some_and(|photo| photo.path.exists())
    });
    let received = b.only_photo().unwrap().path;

    setup.hub.deletes_files.store(true, Ordering::SeqCst);
    a.catalog.remove_images(&[photo.id]).unwrap();
    wait_for("the photo to go", || b.only_photo().is_none());
    assert!(!received.exists());
    let trash = b.dir.path().join("trash");
    assert!(trash.join(received.file_name().unwrap()).exists());
    assert!(photo.path.exists(), "the file of the owner is their own");
    wait_for("the report", || {
        let report = b.watch.next_report();
        report.is_some_and(|report| report.deleted.len() == 1)
    });
}

#[test]
fn test_deleting_received_files_after_the_access_has_ended() {
    let setup = Setup::new();
    setup.hub.has_originals.store(true, Ordering::SeqCst);
    let project = setup.hub.project;
    let a = Computer::new(&setup, true);
    a.add_real_photo();
    let b = Computer::new(&setup, false);
    wait_for("the original", || {
        b.only_photo().is_some_and(|photo| photo.path.exists())
    });
    let received = b.only_photo().unwrap();
    let own = b.add_photo("own");
    let copy = b.catalog.create_variant(received.id).unwrap();
    let (path, files) = (
        b.dir.path().join("test.lumcat"),
        b.dir.path().join("shared"),
    );
    let trash = TestTrash(b.dir.path().join("trash"));
    let delete = |mover: &dyn TrashMover| delete_received_photos(&path, &files, project, mover);
    assert!(matches!(delete(&trash), Err(ServiceError::StillShared)));

    setup.hub.has_ended.store(true, Ordering::SeqCst);
    b.watch.sync_now();
    let has_ended = || {
        b.catalog
            .shared_project(project)
            .unwrap()
            .unwrap()
            .has_ended
    };
    wait_for("the end", has_ended);
    // The user has an own version of it, so the file stays.
    let deleted = delete(&trash).unwrap();
    assert_eq!(deleted.failed, 0);
    assert!(deleted.photos.contains(&received.id));
    assert!(!deleted.photos.contains(&own) && !deleted.photos.contains(&copy.id));
    assert!(received.path.exists());
    assert_eq!(b.catalog.image(copy.id).unwrap().path, received.path);
    assert_eq!(b.catalog.shared_project(project).unwrap(), None);
    let folders = b.catalog.folders().unwrap();
    assert_eq!(folders.len(), 1, "there are photos of the user in it");
}

/// A trash that does not work, for example on a network drive.
struct NoTrash;

impl TrashMover for NoTrash {
    fn move_to_trash(&self, _: &std::path::Path) -> std::io::Result<()> {
        Err(std::io::Error::other("No trash"))
    }
}

#[test]
fn test_received_photos_stay_if_their_file_cannot_be_deleted() {
    let setup = Setup::new();
    setup.hub.has_originals.store(true, Ordering::SeqCst);
    let project = setup.hub.project;
    let a = Computer::new(&setup, true);
    a.add_real_photo();
    let b = Computer::new(&setup, false);
    wait_for("the original", || {
        b.only_photo().is_some_and(|photo| photo.path.exists())
    });
    wait_for("the synchronization", || {
        b.catalog.awaited_photos().unwrap().is_empty()
    });
    let received = b.only_photo().unwrap();
    setup.hub.has_ended.store(true, Ordering::SeqCst);
    b.watch.sync_now();
    let has_ended = || {
        b.catalog
            .shared_project(project)
            .unwrap()
            .unwrap()
            .has_ended
    };
    wait_for("the end", has_ended);

    let (path, files) = (
        b.dir.path().join("test.lumcat"),
        b.dir.path().join("shared"),
    );
    let deleted = delete_received_photos(&path, &files, project, &NoTrash).unwrap();
    assert_eq!((deleted.photos.len(), deleted.failed), (0, 1));
    assert!(deleted.problem.unwrap().to_string().contains("No trash"));
    assert!(received.path.exists() && b.only_photo().is_some());

    let trash = TestTrash(b.dir.path().join("trash"));
    let deleted = delete_received_photos(&path, &files, project, &trash).unwrap();
    assert_eq!((deleted.photos, deleted.failed), (vec![received.id], 0));
    assert!(b.catalog.folders().unwrap().is_empty());
    assert!(!files.join(project.to_string()).exists());
}

/// A mask with this many points.
fn painted(count: usize) -> Mask {
    let point = |index: usize| {
        let [x, y] = [index as f32 * 0.618_034, index as f32 * 0.414_214];
        [x.fract(), y.fract()]
    };
    let points: Vec<_> = (0..count).map(point).collect();
    let strokes = points.chunks(500).map(|points| BrushStroke {
        points: points.to_vec(),
        radius: 0.02,
        hardness: 0.5,
        strength: 1.0,
        erase: false,
        builds_up: false,
        sizes: Vec::new(),
        strengths: Vec::new(),
    });
    Mask {
        components: vec![MaskComponent {
            combine: MaskCombine::Add,
            shape: MaskShape::Brush {
                strokes: strokes.collect(),
            },
        }],
        inverted: false,
        feather: 0.0,
        edge_smoothness: 0.0,
        density: 1.0,
    }
}

#[test]
fn test_large_painted_mask_arrives() {
    let setup = Setup::new();
    let a = Computer::new(&setup, true);
    let b = Computer::new(&setup, false);
    let photo = a.add_photo("photo");
    a.add_photo("other");
    let mut graph = EditGraph::new(photo);
    let mut layer = Layer::exposure(1.0);
    layer.mask = Some(painted(450_000));
    graph.layers.push(layer);
    // The time to write this depends on the drive.
    a.catalog.set_patient().unwrap();
    b.catalog.set_patient().unwrap();
    let size = graph.to_json().unwrap().len();
    assert!(size > lumenark_hub::MAX_CHANGE_BYTES, "{size}");
    a.catalog.update_edit_graph(photo, &graph).unwrap();
    wait_for("the mask", || {
        let images = b.catalog.list_images().unwrap();
        let mut layers = images
            .iter()
            .flat_map(|image| b.catalog.get_image(image.id).unwrap().1.layers);
        layers.next().is_some_and(|layer| layer == graph.layers[0])
    });
}

#[test]
fn test_slow_changes_are_sent_less_often() {
    let setup = Setup::new();
    let a = Computer::new(&setup, true);
    let photo = a.add_photo("photo");
    wait_for("the photo", || !setup.hub.log.lock().unwrap().is_empty());
    *setup.hub.push_time.lock().unwrap() = FAST.longest_break / 2;
    setup.hub.push_times.lock().unwrap().clear();
    let mut rating = 0;
    wait_for("changes", || {
        rating = rating % 5 + 1;
        a.catalog.set_rating(&[photo], rating).unwrap();
        std::thread::sleep(FAST.tick * 3);
        setup.hub.push_times.lock().unwrap().len() >= 4
    });
    let times = setup.hub.push_times.lock().unwrap().clone();
    for pair in times.windows(2) {
        let pause = pair[1][0] - pair[0][1];
        assert!(pause >= FAST.longest_break.mul_f32(0.9), "{pause:?}");
    }
    // The last one is not forgotten.
    wait_for("the end", || {
        let log = setup.hub.log.lock().unwrap();
        log.last().unwrap()["payload"]["value"] == rating
    });
}

#[test]
fn test_feedback_of_visitors_is_told() {
    let setup = Setup::new();
    let a = Computer::new(&setup, true);
    // Something could have happened before.
    wait_for("the connection", || a.watch.take_feedback_news().is_unknown);
    let share = Uuid::new_v4();
    setup.hub.feedback.lock().unwrap().push(share);
    let mut news = FeedbackNews::default();
    wait_for("the feedback", || {
        news = a.watch.take_feedback_news();
        news != FeedbackNews::default()
    });
    assert!(!news.is_unknown);
    assert_eq!(news.shares, HashSet::from([share]));
    assert_eq!(a.watch.take_feedback_news(), FeedbackNews::default());
}
