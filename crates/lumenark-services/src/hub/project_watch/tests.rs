use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};

use lumenark_core::{ApiKey, FolderId, ImageFormat, ImageRef, MemberRights};
use lumenark_hub::HubAddress;
use serde_json::{Value, json};
use tokio::runtime::Runtime;

use super::*;
use crate::ApiKeyStore;

const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const LONG: Duration = Duration::from_secs(30);

const FAST: Times = Times {
    tick: Duration::from_millis(20),
    longest_wait: Duration::from_millis(200),
    without_events: Duration::from_secs(600),
    thorough: Duration::from_secs(600),
    retry: [Duration::from_millis(20), Duration::from_millis(100)],
};

/// The part of a Hub that shared projects need. The conflicts are tested with `sync`.
struct FakeHub {
    project: Uuid,
    log: Mutex<Vec<Value>>,
    is_down: AtomicBool,
    refuses_key: AtomicBool,
    has_ended: AtomicBool,
    pushes: Mutex<usize>,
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
                                 "original_sync_enabled": false});
            return (200, json!([project]));
        }
        if self.has_ended.load(Ordering::SeqCst) {
            return error(403, "membership_ended");
        }
        if let Some((_, query)) = line.split_once("changes?since=") {
            let since = query.split('&').next().unwrap().parse::<usize>().unwrap();
            let new = &log[since.min(last)..];
            return (200, json!({"changes": new, "cursor": last}));
        }
        assert!(line.starts_with("POST"), "{line}");
        *self.pushes.lock().unwrap() += 1;
        let mut results = Vec::new();
        for change in body["changes"].as_array().unwrap() {
            let mut change = change.clone();
            change["seq"] = json!(log.len() + 1);
            change["author_display_name"] = "Anna".into();
            results.push(json!({"id": change["id"], "status": "accepted", "seq": change["seq"]}));
            log.push(change);
        }
        (200, json!({"results": results, "cursor": log.len()}))
    }

    fn send_events(&self, mut stream: TcpStream) {
        let head = "HTTP/1.1 200 X\r\nContent-Type: text/event-stream\r\nConnection: close\r\n\r\n";
        let mut sent = None;
        let _ = stream.write_all(head.as_bytes());
        while !self.is_down.load(Ordering::SeqCst) {
            let last = self.log.lock().unwrap().len();
            if sent.replace(last) != Some(last) {
                let data = json!({"project_id": self.project, "seq": last});
                if write!(stream, "event: changes\ndata: {data}\n\n").is_err() {
                    return;
                }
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
        let body = serde_json::from_slice(&body).unwrap_or_default();
        let (status, answer) = self.answer(line, &body);
        let answer = answer.to_string();
        let length = answer.len();
        let head = format!("HTTP/1.1 {status} X\r\nContent-Length: {length}");
        let _ = write!(stream, "{head}\r\nConnection: close\r\n\r\n{answer}");
    }
}

struct Setup {
    hub: Arc<FakeHub>,
    runtime: Runtime,
    connection: HubConnection,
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
        let connection = HubConnection::new(address, Arc::clone(&keys));
        let key = ApiKey::new(KEY).unwrap();
        keys.save_permanently(&connection.key_name(), &key).unwrap();
        Self {
            hub,
            runtime: Runtime::new().unwrap(),
            connection,
        }
    }
}

struct Computer {
    _dir: tempfile::TempDir,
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
            let rights = MemberRights::Edit;
            catalog
                .join_project("Trip", id, server, rights, false)
                .unwrap()
        };
        let watch = ProjectWatch::start_with(
            &catalog,
            setup.connection.clone(),
            dir.path().join("shared"),
            setup.runtime.handle().clone(),
            || {},
            FAST,
        );
        Self {
            _dir: dir,
            catalog,
            folder,
            watch: watch.unwrap(),
        }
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
