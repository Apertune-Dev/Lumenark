use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Mutex;
use std::sync::atomic::{AtomicU32, Ordering};

use keyring_core::{CredentialStore, Error};
use lumenark_ai::ApiKeySource;
use serde_json::{Value, json};

use super::*;

/// The part of a Hub that connections need.
#[derive(Default)]
struct FakeHub {
    /// Key, name, and ID of the computers.
    computers: Vec<(String, String, Uuid)>,
    name: String,
    /// Do what is asked, but hang up instead of answering a setup.
    loses_answers: bool,
    /// Whether somebody joined with an invitation.
    has_guest: bool,
    requests: Vec<String>,
}

impl FakeHub {
    fn answer(&mut self, line: &str, auth: &str, body: &Value) -> Option<(u16, Value)> {
        self.requests.push(line.to_string());
        let error = |status, code: &str| Some((status, json!({"error": {"code": code}})));
        let is_known = self.computers.iter().any(|(key, ..)| key == auth);
        let text = |name: &str| body[name].as_str().unwrap_or_default().to_string();
        match line {
            "GET /api/v1/version" => {
                Some((200, json!({"api_version": "1", "hub_version": "0.1.0"})))
            }
            "POST /api/v1/enroll" | "POST /api/v1/pair" | "POST /api/v1/recover" => {
                if line.ends_with("enroll") && !self.computers.is_empty() {
                    return error(403, "already_enrolled");
                }
                if !line.ends_with("enroll") && text("code") != "G00D" {
                    return error(403, "invalid_code");
                }
                if line.ends_with("recover") {
                    self.computers.clear();
                }
                let id = Uuid::new_v4();
                self.computers.push((text("api_key"), text("label"), id));
                let answer = json!({"key_id": id, "recovery_code": "RECOVERY"});
                (!self.loses_answers).then_some((200, answer))
            }
            "POST /api/v1/projects/invitations/join" => {
                if text("code") != "G00D" {
                    return error(403, "invalid_code");
                }
                let id = Uuid::new_v4();
                self.computers.push((text("api_key"), text("label"), id));
                self.name = text("display_name");
                self.has_guest = true;
                let answer = json!({"key_id": id, "project_id": Uuid::nil()});
                (!self.loses_answers).then_some((200, answer))
            }
            _ if !is_known => error(401, "unauthorized"),
            "GET /api/v1/projects" => Some((
                200,
                json!([{"id": Uuid::nil(), "name": "Trip", "role": "view",
                        "original_sync_enabled": true}]),
            )),
            _ if line.starts_with("GET /api/v1/audit") && self.has_guest => error(403, "forbidden"),
            _ if line.starts_with("GET /api/v1/audit") => Some((200, json!([]))),
            "DELETE /api/v1/projects/00000000-0000-0000-0000-000000000000/membership" => {
                error(403, "membership_ended")
            }
            "GET /api/v1/keys" => {
                let computers = self.computers.iter().map(|(_, label, id)| {
                    json!({"id": id, "label": label, "created_at": "2026-12-27T10:00:00Z"})
                });
                Some((200, computers.collect()))
            }
            "POST /api/v1/recovery-code" => Some((200, json!({"recovery_code": "NEW"}))),
            "PATCH /api/v1/identity/display-name" => {
                self.name = text("display_name");
                Some((200, json!({})))
            }
            _ => {
                let id = line.strip_prefix("DELETE /api/v1/keys/")?.to_string();
                self.computers.retain(|(.., other)| other.to_string() != id);
                Some((204, Value::Null))
            }
        }
    }
}

fn handle(hub: &Mutex<FakeHub>, mut stream: TcpStream) {
    let mut reader = BufReader::new(&stream);
    let mut line = String::new();
    // Tests end while the client still holds connections.
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return;
    }
    let (mut auth, mut length) = (String::new(), 0);
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        let header = header.trim().to_lowercase();
        if header.is_empty() {
            break;
        }
        if let Some(value) = header.strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        } else if let Some(value) = header.strip_prefix("authorization: bearer ") {
            auth = value.to_string();
        }
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let body = serde_json::from_slice(&body).unwrap_or_default();
    let line = line.trim().trim_end_matches(" HTTP/1.1");
    let answer = hub.lock().unwrap().answer(line, &auth, &body);
    if let Some((status, body)) = answer {
        let body = if body.is_null() {
            String::new()
        } else {
            body.to_string()
        };
        let length = body.len();
        let head = format!("HTTP/1.1 {status} X\r\nContent-Length: {length}");
        write!(stream, "{head}\r\nConnection: close\r\n\r\n{body}").unwrap();
    }
}

fn start() -> (Arc<Mutex<FakeHub>>, HubAddress) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let hub = Arc::new(Mutex::new(FakeHub::default()));
    let shared = Arc::clone(&hub);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            handle(&shared, stream.unwrap());
        }
    });
    (hub, HubAddress::parse("127.0.0.1", Some(port)).unwrap())
}

/// A keychain in memory, not the one of the user. Each server has its own port and so its own name.
fn computer(address: &HubAddress) -> HubConnection {
    let open =
        || -> keyring_core::Result<Arc<CredentialStore>> { Ok(keyring_core::mock::Store::new()?) };
    let keys = Arc::new(ApiKeyStore::with_keychain(open));
    HubConnection::new(address.clone(), keys, Vec::new())
}

fn block_on<T>(work: impl Future<Output = T>) -> T {
    let mut runtime = tokio::runtime::Builder::new_multi_thread();
    runtime.enable_all().build().unwrap().block_on(work)
}

#[test]
fn test_first_computer() {
    let (hub, address) = start();
    let studio = computer(&address);
    block_on(async {
        let check = studio.check().await.unwrap();
        assert_eq!(check, HubCheck::NeedsSetup(HubVersion("0.1.0".into())));
        let new = studio
            .set_up(HubSetup::First, "Studio", "Anna")
            .await
            .unwrap();
        assert_eq!(new.recovery_code.as_deref(), Some("RECOVERY"));
        assert_eq!(new.status.computers.len(), 1);
        assert_eq!(new.key_id, Some(new.status.computers[0].id));
        assert!(matches!(studio.check().await, Ok(HubCheck::Connected(_))));
    });
    let hub = hub.lock().unwrap();
    assert_eq!(hub.name, "Anna");
    let key = &hub.computers[0].0;
    assert_eq!(key.len(), 2 * KEY_BYTES);
    assert!(key.chars().all(|c| c.is_ascii_hexdigit()));
}

#[test]
fn test_another_computer_and_disconnecting() {
    let (hub, address) = start();
    let (studio, laptop) = (computer(&address), computer(&address));
    block_on(async {
        studio
            .set_up(HubSetup::First, "Studio", "Anna")
            .await
            .unwrap();
        // The Hub has an owner already.
        let e = laptop.set_up(HubSetup::First, "Laptop", "Anna").await.err();
        assert_eq!(e, Some(HubError::AlreadySetUp));
        let add = |code: &str| HubSetup::Add { code: code.into() };
        let e = laptop.set_up(add("bad"), "Laptop", "Anna").await.err();
        assert_eq!(e, Some(HubError::InvalidCode));
        // A refused key is not kept.
        assert_eq!(laptop.with_keys(ApiKeyStore::find).await, Ok(None));

        let new = laptop.set_up(add("g00d"), "Laptop", "Anna").await.unwrap();
        assert_eq!(new.recovery_code, None);
        assert_eq!(new.status.computers.len(), 2);
        laptop.disconnect(new.key_id.unwrap()).await.unwrap();
        assert_eq!(laptop.with_keys(ApiKeyStore::find).await, Ok(None));
        assert!(matches!(laptop.check().await, Ok(HubCheck::NeedsSetup(_))));
        assert!(matches!(studio.check().await, Ok(HubCheck::Connected(_))));
    });
    assert_eq!(hub.lock().unwrap().computers.len(), 1);
}

#[test]
fn test_recovery_and_revoked_keys() {
    let (_hub, address) = start();
    let (studio, laptop) = (computer(&address), computer(&address));
    block_on(async {
        let old = studio
            .set_up(HubSetup::First, "Studio", "Anna")
            .await
            .unwrap();
        let code = "G00D".into();
        let recover = HubSetup::Recover { code };
        let new = laptop.set_up(recover, "Laptop", "Anna").await.unwrap();
        // The earlier one is used up.
        assert_eq!(new.recovery_code.as_deref(), Some("RECOVERY"));
        assert!(!new.lost_recovery_code);
        assert_eq!(laptop.create_recovery_code().await.unwrap(), "NEW");
        // The other one can be set up again, and disconnecting works without access.
        assert!(matches!(studio.check().await, Ok(HubCheck::NeedsSetup(_))));
        assert_eq!(studio.set_name("Anna").await, Err(HubError::KeyRefused));
        studio.disconnect(old.key_id.unwrap()).await.unwrap();
    });
}

#[test]
fn test_lost_answers_do_not_lock_out() {
    let (hub, address) = start();
    let studio = computer(&address);
    block_on(async {
        hub.lock().unwrap().loses_answers = true;
        let e = studio.set_up(HubSetup::First, "Studio", "Anna").await.err();
        assert!(e.unwrap().is_uncertain());
        // The key has access already, and is the only one.
        let new = studio
            .set_up(HubSetup::First, "Studio", "Anna")
            .await
            .unwrap();
        assert!(new.lost_recovery_code);
        assert_eq!(new.key_id, Some(new.status.computers[0].id));

        let laptop = computer(&address);
        let recover = || HubSetup::Recover {
            code: "G00D".into(),
        };
        let e = laptop.set_up(recover(), "Laptop", "Anna").await.err();
        assert!(e.unwrap().is_uncertain());
        let new = laptop.set_up(recover(), "Laptop", "Anna").await.unwrap();
        assert!(new.lost_recovery_code);
    });
    let requests = &hub.lock().unwrap().requests;
    let enrolled = requests.iter().filter(|line| line.ends_with("enroll"));
    assert_eq!(enrolled.count(), 1);
}

#[test]
fn test_without_a_keychain_no_key_is_sent() {
    let (hub, address) = start();
    static OPENED: AtomicU32 = AtomicU32::new(0);
    // Reading says that there is no key, and storing fails.
    let open = || {
        if OPENED.fetch_add(1, Ordering::SeqCst) == 0 {
            let store: Arc<CredentialStore> = keyring_core::mock::Store::new()?;
            return Ok(store);
        }
        Err(Error::NoStorageAccess("secret".into()))
    };
    let keys = Arc::new(ApiKeyStore::with_keychain(open));
    let studio = HubConnection::new(address, Arc::clone(&keys), Vec::new());
    let e = block_on(studio.set_up(HubSetup::First, "Studio", "Anna")).err();
    let message = e.unwrap().to_string();
    assert!(message.contains("nothing was sent") && !message.contains("secret"));
    assert!(
        keys.api_key(&format!("session:{}", studio.key_name()))
            .is_err()
    );
    let requests = &hub.lock().unwrap().requests;
    assert_eq!(*requests, ["GET /api/v1/version"]);
}

#[test]
fn test_own_key_is_only_guessed_if_it_is_clear() {
    let computer = |label: &str| Computer {
        id: Uuid::new_v4(),
        label: label.into(),
        created_at: Default::default(),
        revoked: false,
    };
    let computers = [computer("Studio"), computer("Laptop"), computer("Laptop")];
    assert_eq!(
        find_own_key(&computers, "Studio", None),
        Some(computers[0].id)
    );
    assert_eq!(find_own_key(&computers, "Laptop", None), None);
    let known = Some(computers[2].id);
    assert_eq!(find_own_key(&computers, "Laptop", known), known);
}

#[test]
fn test_joining_with_an_invitation() {
    for loses_answers in [false, true] {
        let (hub, address) = start();
        let guest = computer(&address);
        let join = |code: &str| {
            let setup = HubSetup::Join { code: code.into() };
            block_on(guest.set_up(setup, "Laptop", "Ben"))
        };
        assert!(matches!(join("BAD"), Err(HubError::InvalidCode)));

        hub.lock().unwrap().loses_answers = loses_answers;
        let mut joined = join("G00D");
        if loses_answers {
            // Trying again finds out that it worked.
            assert!(joined.is_err());
            joined = join("G00D");
        }
        let joined = joined.unwrap();
        assert!(!joined.status.is_hub_owner);
        assert_eq!(joined.recovery_code, None);
        assert_eq!(joined.projects[0].name, "Trip");
        assert_eq!(joined.projects[0].rights, MemberRights::View);
        assert_eq!(hub.lock().unwrap().name, "Ben");
        assert_eq!(hub.lock().unwrap().computers.len(), 1);

        let HubCheck::Connected(status) = block_on(guest.check()).unwrap() else {
            panic!("not connected");
        };
        assert!(!status.is_hub_owner);
        // Already removed by the owner.
        block_on(guest.leave_project(Uuid::nil())).unwrap();
    }
}
