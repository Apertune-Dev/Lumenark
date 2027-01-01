use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::mpsc::{Receiver, channel};

use lumenark_core::{
    ColorLabel, FeedbackKind, FeedbackValue, MemberRights, NewSharedChange, SharedField,
    SharedFileKind, SharedKind, SharedOutcome, SharedValue, VisitorRights,
};

use super::*;
use crate::certificate::fingerprint;
use crate::{HubEvent, NewShare, PictureFormat, SharePicture};

const KEY: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const ID: &str = "11111111-2222-4333-8444-555555555555";
const VERSION: &str = r#"{"api_version": "1", "hub_version": "0.1.0", "new": true}"#;

/// The first line, the headers in lower case, and the content of a request.
fn receive(stream: &TcpStream) -> (String, String, Value) {
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line).unwrap();
    let (mut headers, mut length) = (String::new(), 0);
    loop {
        let mut header = String::new();
        reader.read_line(&mut header).unwrap();
        let header = header.to_lowercase();
        if header.trim().is_empty() {
            break;
        }
        if let Some(value) = header.strip_prefix("content-length:") {
            length = value.trim().parse().unwrap();
        }
        headers += &header;
    }
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let line = line.trim().trim_end_matches(" HTTP/1.1").to_string();
    (
        line,
        headers,
        serde_json::from_slice(&body).unwrap_or_default(),
    )
}

/// A Hub that sends these answers one after another: status, further headers, and content. An
/// answer with the status 0 only closes the connection.
fn serve(
    answers: Vec<(u16, &'static str, String)>,
) -> (HubClient, Receiver<(String, String, Value)>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let (sender, receiver) = channel();
    std::thread::spawn(move || {
        for (status, headers, body) in answers {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = sender.send(receive(&stream));
            if status == 0 {
                continue;
            }
            let mut head = format!("HTTP/1.1 {status} X\r\n{headers}");
            if !headers.contains("Content-Length") {
                head += &format!("Content-Length: {}\r\n", body.len());
            }
            // The client may have hung up, for example because there was too much.
            let _ = write!(stream, "{head}Connection: close\r\n\r\n{body}");
        }
    });
    let address = HubAddress::parse("127.0.0.1", Some(port)).unwrap();
    (HubClient::new(address, &[]).unwrap(), receiver)
}

fn with_key(client: HubClient) -> HubClient {
    client.with_key(ApiKey::new(KEY).unwrap())
}

fn error(code: &str, message: &str) -> String {
    json!({"error": {"code": code, "message": message}}).to_string()
}

fn block_on<T>(work: impl Future<Output = T>) -> T {
    let mut runtime = tokio::runtime::Builder::new_multi_thread();
    runtime.enable_all().build().unwrap().block_on(work)
}

#[test]
fn test_version_is_checked_without_the_key() {
    let (client, received) = serve(vec![(200, "", VERSION.into())]);
    let version = block_on(with_key(client).version());
    assert_eq!(version, Ok(HubVersion("0.1.0".into())));
    let (line, headers, _) = received.recv().unwrap();
    assert_eq!(line, "GET /api/v1/version");
    assert!(!headers.contains("authorization") && !headers.contains(KEY));

    let version = |api: &str| json!({"api_version": api, "hub_version": "9.0"}).to_string();
    let check = |status, body| block_on(serve(vec![(status, "", body)]).0.version());
    assert_eq!(
        check(200, version("2")),
        Err(HubError::HubIsNewer("9.0".into()))
    );
    assert_eq!(
        check(200, version("0")),
        Err(HubError::HubIsOlder("9.0".into()))
    );
    for (status, body) in [(200, "<html>"), (200, "{}"), (404, ""), (301, "")] {
        assert!(matches!(
            check(status, body.into()),
            Err(HubError::NotAHub(_))
        ));
    }
    assert!(matches!(check(502, String::new()), Err(HubError::Hub(_))));
}

#[test]
fn test_setup_requests() {
    let enrolled = json!({"user_id": ID, "key_id": ID, "recovery_code": "ABC", "warning": "Keep"});
    let paired = json!({"key_id": ID}).to_string();
    let (client, received) = serve(vec![
        (200, "", enrolled.to_string()),
        (200, "", paired.clone()),
        (200, "", enrolled.to_string()),
        (200, "", paired),
        (200, "", json!({"recovery_code": "DEF"}).to_string()),
    ]);
    let client = with_key(client);
    block_on(async {
        let enrolled = client.enroll("Studio").await.unwrap();
        assert_eq!(enrolled.recovery_code, "ABC");
        let id = client.pair("Laptop", " abcde-o1il ").await.unwrap();
        assert_eq!(id.to_string(), ID);
        let recovered = client.recover("Laptop", "ABCDE FGHJK").await.unwrap();
        assert_eq!(recovered.recovery_code.as_deref(), Some("ABC"));
        // From an older Hub.
        let recovered = client.recover("Laptop", "ABCDE FGHJK").await.unwrap();
        assert_eq!(recovered.recovery_code, None);
        assert_eq!(client.create_recovery_code().await.unwrap(), "DEF");
    });
    let (line, _, body) = received.recv().unwrap();
    assert_eq!(line, "POST /api/v1/enroll");
    assert_eq!(body, json!({"api_key": KEY, "label": "Studio"}));
    let (line, _, body) = received.recv().unwrap();
    assert_eq!(line, "POST /api/v1/pair");
    assert_eq!(body["code"], "ABCDE0111");
    let (line, _, body) = received.recv().unwrap();
    assert_eq!(line, "POST /api/v1/recover");
    assert_eq!(body["code"], "ABCDEFGHJK");
    received.recv().unwrap();
    let (line, _, _) = received.recv().unwrap();
    assert_eq!(line, "POST /api/v1/recovery-code");
}

#[test]
fn test_requests_with_the_key() {
    let computer = |label: &str, revoked: bool| {
        json!({"id": ID, "label": label, "algorithm": "bearer-v1",
               "created_at": "2026-12-27T10:00:00.5Z", "revoked": revoked})
    };
    let (client, received) = serve(vec![
        (
            200,
            "",
            json!([computer("Studio", false), computer("Old", true)]).to_string(),
        ),
        (204, "", String::new()),
        (
            200,
            "",
            json!({"code": "ABC", "expires_in_seconds": 600}).to_string(),
        ),
        (200, "", "{}".into()),
    ]);
    let client = with_key(client);
    block_on(async {
        let computers = client.computers().await.unwrap();
        assert_eq!(computers.len(), 1);
        assert_eq!(computers[0].label, "Studio");
        client.revoke(computers[0].id).await.unwrap();
        assert_eq!(client.create_pairing_code().await.unwrap().code, "ABC");
        let name = format!("Anna\nMaria {}", "é".repeat(200));
        client.set_name(&name).await.unwrap();
    });
    let lines = [
        "GET /api/v1/keys".to_string(),
        format!("DELETE /api/v1/keys/{ID}"),
        "POST /api/v1/pairing-codes".into(),
        "PATCH /api/v1/identity/display-name".into(),
    ];
    let mut last = Value::Null;
    for expected in lines {
        let (line, headers, body) = received.recv().unwrap();
        assert_eq!(line, expected);
        assert!(headers.contains(&format!("authorization: bearer {KEY}")));
        last = body;
    }
    let name = last["display_name"].as_str().unwrap();
    assert!(name.starts_with("Anna Maria é"));
    assert_eq!(name.chars().count(), MAX_NAME);
}

#[test]
fn test_errors_are_explained() {
    let ask = |status, headers, body| {
        block_on(with_key(serve(vec![(status, headers, body)]).0).computers()).unwrap_err()
    };
    let unauthorized = error("unauthorized", "invalid or revoked API key");
    assert_eq!(ask(401, "", unauthorized), HubError::KeyRefused);
    assert_eq!(
        ask(426, "", error("tls_required", "")),
        HubError::NeedsHttps
    );
    let enrolled = error("already_enrolled", "the Hub is enrolled");
    assert_eq!(ask(403, "", enrolled), HubError::AlreadySetUp);
    assert_eq!(
        ask(403, "", error("invalid_code", "")),
        HubError::InvalidCode
    );
    let busy = |seconds| HubError::Busy(Duration::from_secs(seconds));
    assert_eq!(ask(429, "", error("rate_limited", "")), busy(60));
    assert_eq!(ask(429, "Retry-After: 7\r\n", String::new()), busy(7));
    // An answer must not bring the key into a message, also not a part of it.
    let e = ask(
        400,
        "",
        error("bad_request", &format!("{}{KEY}", "x".repeat(180))),
    );
    assert!(matches!(e, HubError::Refused(_)) && !e.is_uncertain());
    assert!(!format!("{e} {e:?}").contains(&KEY[..8]));
    let e = ask(500, "", error("internal_error", "database error"));
    assert_eq!(e, HubError::Hub("database error".into()));
    assert!(e.is_uncertain());
    assert!(ask(200, "", "[{}]".into()).is_uncertain());
    let e = ask(200, "", " ".repeat(MAX_ANSWER_BYTES + 1));
    assert!(e.to_string().contains("too much"), "{e}");
}

#[test]
fn test_redirects_are_not_followed() {
    let (other, received) = serve(vec![(200, "", "[]".into())]);
    let location = format!("Location: {}/api/v1/keys\r\n", other.address.origin());
    let (client, _) = serve(vec![(307, location.leak(), String::new())]);
    assert!(block_on(with_key(client).computers()).is_err());
    assert!(received.recv_timeout(Duration::from_millis(200)).is_err());
}

#[test]
fn test_lost_answers_are_uncertain() {
    let (client, _received) = serve(vec![(0, "", String::new())]);
    let e = block_on(with_key(client).enroll("Studio")).err().unwrap();
    assert!(e.is_uncertain(), "{e:?}");

    // Nobody listens there.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);
    let address = HubAddress::parse("127.0.0.1", Some(port)).unwrap();
    let client = with_key(HubClient::new(address, &[]).unwrap());
    let e = block_on(client.enroll("Studio")).err().unwrap();
    assert!(!e.is_uncertain() && e.to_string().contains("cannot be reached"));
}

#[test]
fn test_without_a_key_nothing_is_sent() {
    let (client, received) = serve(vec![]);
    assert_eq!(block_on(client.computers()), Err(HubError::KeyRefused));
    assert!(received.recv_timeout(Duration::from_millis(50)).is_err());
}

#[test]
fn test_links_only_lead_to_the_hub() {
    let id = Uuid::new_v4();
    let answer = |url: &str| (201, "", json!({"id": id, "url": url}).to_string());
    let urls = [
        "/s/T0KEN",
        "https://evil.example/s/T0KEN",
        "/s/@evil.example",
        "/api",
    ];
    let (client, received) = serve(urls.map(answer).to_vec());
    let client = with_key(client);
    let share = NewShare {
        collection: Uuid::new_v4(),
        rights: VisitorRights::CommentAndRate,
        expires_at: "2027-01-26T10:00:00Z".parse().unwrap(),
        allows_location: false,
        fields: vec!["Camera".into()],
    };
    let created = block_on(client.create_share(&share)).unwrap();
    assert!(created.link.starts_with("http://127.0.0.1:") && created.link.ends_with("/s/T0KEN"));
    let (_, _, body) = received.recv().unwrap();
    assert_eq!(
        body,
        json!({
            "collection_id": share.collection,
            "tier": "comment+rate",
            "expires_at": "2027-01-26T10:00:00Z",
            "allow_location": false,
            "metadata_visibility": {"fields": ["Camera"]},
        })
    );
    for _ in 1..urls.len() {
        let result = block_on(client.create_share(&share));
        assert!(matches!(result, Err(HubError::Hub(_))), "{result:?}");
    }
}

#[test]
fn test_photos_that_are_gone_can_be_deleted() {
    let gone = error("not_found", "photo not found");
    let answers = vec![
        (404, "", gone.clone()),
        (404, "", gone),
        (413, "", error("too_large", "")),
    ];
    let (client, _received) = serve(answers);
    let client = with_key(client);
    let id = Uuid::new_v4();
    assert_eq!(block_on(client.delete_photo(id)), Ok(()));
    let picture = SharePicture {
        format: PictureFormat::Jpeg,
        size: (6, 4),
        bytes: b"{}".to_vec(),
    };
    let send = || block_on(client.put_picture(id, &picture));
    assert_eq!(send(), Err(HubError::NotFound));
    assert_eq!(send(), Err(HubError::TooLarge));
}

#[test]
fn test_feedback_is_read_and_hidden() {
    let id = Uuid::new_v4();
    let photo = Uuid::new_v4();
    let entry = |extra: serde_json::Value| {
        let mut entry = json!({"id": id, "share_id": id, "photo_id": photo, "revision": 1,
                               "author_name": " Anna\u{7} "});
        let extra = extra.as_object().unwrap().clone();
        entry.as_object_mut().unwrap().extend(extra);
        entry
    };
    let time = "2026-12-27T10:00:00Z";
    let rating = |value: i64| entry(json!({"value": value, "updated_at": time, "hidden": true}));
    let color = |name: &str| entry(json!({"color": name, "updated_at": time, "hidden": false}));
    let comment = json!({"body": " Nice\r\none\u{1b} ", "created_at": time, "tombstone": false});
    let answer = json!({"share_id": id, "comments": [entry(comment)],
                        "ratings": [rating(4), rating(9), rating(-1)],
                        "color_tags": [color("blue"), color("mauve")]});
    let (client, received) = serve(vec![
        (200, "", answer.to_string()),
        (200, "", json!({"id": id}).to_string()),
    ]);
    let client = with_key(client);
    let feedback = block_on(client.feedback(id)).unwrap();
    let values: Vec<_> = feedback.iter().map(|one| one.value.clone()).collect();
    assert_eq!(
        values,
        [
            FeedbackValue::Comment("Nice\none".into()),
            FeedbackValue::Rating(4),
            FeedbackValue::Color(ColorLabel::Blue)
        ]
    );
    assert!(
        feedback
            .iter()
            .all(|one| one.author == "Anna" && one.photo == photo)
    );
    let hidden: Vec<_> = feedback.iter().map(|one| one.is_hidden).collect();
    assert_eq!(hidden, [false, true, false]);

    received.recv().unwrap();
    block_on(client.hide_feedback(FeedbackKind::Color, id, true)).unwrap();
    let (line, _, body) = received.recv().unwrap();
    assert!(
        line.contains(&format!("/contributions/color_tags/{id}")),
        "{line}"
    );
    assert_eq!(body, json!({"hidden": true}));
}

#[test]
fn test_projects_and_their_changes() {
    let id: uuid::Uuid = ID.parse().unwrap();
    let project =
        |role: &str| json!({"id": ID, "name": "Trip", "role": role, "original_sync_enabled": true});
    let mut early = project("");
    early.as_object_mut().unwrap().remove("role");
    let change = |seq: i64, field: Value, tombstone: bool| {
        json!({"seq": seq, "id": ID, "record_id": ID, "record_type": "photo", "field": field,
               "author_display_name": "Anna", "client_timestamp": "2026-12-27T10:00:00Z",
               "schema_version": 3, "payload": {"value": 4}, "tombstone": tombstone,
               "delete_files": tombstone})
    };
    let mut later = change(9, "new".into(), false);
    later["record_type"] = "something".into();
    let changes = [
        change(5, "rating".into(), false),
        change(7, Value::Null, true),
        later,
    ];
    let page = json!({"changes": changes, "cursor": 9, "pending_file_requests": []});
    let (client, received) = serve(vec![
        (
            200,
            "",
            json!([project("edit"), project("later"), early]).to_string(),
        ),
        (200, "", page.to_string()),
        (403, "", error("membership_ended", "Gone")),
    ]);
    let client = with_key(client);
    let projects = block_on(client.projects()).unwrap();
    let rights: Vec<_> = projects.iter().map(|project| project.rights).collect();
    let edit = MemberRights::Edit;
    assert_eq!(rights, [edit, MemberRights::View, edit]);

    let page = block_on(client.changes(id, 4, &mut 200)).unwrap();
    assert_eq!((page.cursor, page.has_more), (9, false));
    let [rating, removal, later] = &page.changes[..] else {
        panic!("{page:?}");
    };
    let value = rating.value.as_ref().unwrap();
    assert_eq!((value.version, &value.value), (3, &json!(4)));
    assert_eq!((rating.seq, rating.author.as_str()), (5, "Anna"));
    assert!(removal.value.is_none() && removal.field.is_empty() && removal.deletes_files);
    assert_eq!((rating.kind, later.kind), (Some(SharedKind::Photo), None));

    let ended = block_on(client.changes(id, 9, &mut 200));
    assert_eq!(ended, Err(HubError::AccessEnded));
    received.recv().unwrap();
    let (line, ..) = received.recv().unwrap();
    assert!(line.contains("/changes?since=4&limit="), "{line}");
}

#[test]
fn test_sent_changes() {
    let project = uuid::Uuid::new_v4();
    let changes: Vec<_> = (0..5)
        .map(|number| NewSharedChange {
            id: uuid::Uuid::new_v4(),
            record: project,
            kind: SharedKind::Photo,
            field: if number == 0 {
                String::new()
            } else {
                SharedField::Title.name()
            },
            revision: 1,
            value: (number > 0).then(|| SharedValue::new("Sea")),
            time: chrono::Utc::now(),
        })
        .collect();
    let states = ["accepted", "duplicate", "conflict", "forbidden", "invalid"];
    let results = changes.iter().zip(states).map(
        |(change, status)| json!({"id": change.id, "status": status, "seq": 8, "message": "Bad"}),
    );
    let results = json!({"results": results.collect::<Vec<_>>(), "cursor": 8}).to_string();
    let (client, received) = serve(vec![(200, "", results)]);
    let client = with_key(client);
    let outcomes = block_on(client.send_changes(project, 3, &changes)).unwrap();
    assert!(
        outcomes
            .iter()
            .zip(&changes)
            .all(|(outcome, change)| outcome.0 == change.id)
    );
    assert!(matches!(
        outcomes
            .iter()
            .map(|outcome| &outcome.1)
            .collect::<Vec<_>>()[..],
        [
            SharedOutcome::Accepted(Some(8)),
            SharedOutcome::Accepted(None),
            SharedOutcome::Conflict,
            SharedOutcome::Refused(_),
            SharedOutcome::Refused(_)
        ]
    ));
    let (_, _, body) = received.recv().unwrap();
    assert_eq!(body["base_cursor"], 3);
    let [removal, title] = [0, 1].map(|index| &body["changes"][index]);
    assert_eq!(
        (&removal["tombstone"], &removal["field"]),
        (&json!(true), &Value::Null)
    );
    assert_eq!(
        (&title["field"], &title["payload"]["value"]),
        (&json!("title"), &json!("Sea"))
    );
}

/// A Hub that accepts changes in requests up to a size, and hangs up at the end.
fn serve_small(
    changes: &[NewSharedChange],
    answers: &[(u16, std::ops::Range<usize>)],
) -> (HubClient, Receiver<(String, String, Value)>) {
    let answers = answers.iter().map(|(status, range)| {
        let results = changes[range.clone()].iter();
        let results = results.map(|c| json!({"id": c.id, "status": "accepted", "seq": 8}));
        let results = json!({"results": results.collect::<Vec<_>>()});
        (*status, "", results.to_string())
    });
    let (client, received) = serve(answers.collect());
    (with_key(client), received)
}

#[test]
fn test_too_many_changes_are_sent_in_parts() {
    let project = uuid::Uuid::new_v4();
    let change = |text: &str| NewSharedChange {
        id: uuid::Uuid::new_v4(),
        record: project,
        kind: SharedKind::MetadataField,
        field: SharedField::Title.name(),
        revision: 1,
        value: Some(SharedValue::new(text)),
        time: chrono::Utc::now(),
    };
    let mut changes: Vec<_> = (0..5).map(|_| change("Sea")).collect();
    let send = |client: &HubClient, changes: &[NewSharedChange]| {
        block_on(client.send_changes(project, 3, changes))
    };
    // The second one is too large, and the others are sent without it.
    let answers = [
        (413, 0..0),
        (413, 0..0),
        (413, 0..0),
        (200, 0..1),
        (413, 0..0),
        (413, 0..0),
        (200, 2..4),
        (200, 4..5),
    ];
    let (client, received) = serve_small(&changes, &answers);
    let outcomes = send(&client, &changes).unwrap();
    let ids: Vec<_> = outcomes.iter().map(|(id, _)| *id).collect();
    assert_eq!(ids, changes.iter().map(|c| c.id).collect::<Vec<_>>());
    for (index, (_, outcome)) in outcomes.iter().enumerate() {
        let is_refused = matches!(outcome, SharedOutcome::Refused(_));
        assert_eq!(is_refused, index == 1, "{index}: {outcome:?}");
    }
    let counts = received.iter().take(8);
    let counts = counts.map(|(_, _, body)| body["changes"].as_array().unwrap().len());
    assert_eq!(counts.collect::<Vec<_>>(), [5, 3, 2, 1, 2, 1, 2, 1]);

    // What was accepted before a problem is known.
    let (client, _received) = serve_small(&changes, &[(413, 0..0), (200, 0..3), (0, 0..0)]);
    assert_eq!(send(&client, &changes).unwrap().len(), 3);

    // Others could not receive this one, so it is not even sent.
    changes.truncate(1);
    changes[0] = change(&"x".repeat(33 * 1024 * 1024));
    let (client, _received) = serve_small(&changes, &[]);
    let outcomes = send(&client, &changes).unwrap();
    assert!(matches!(&outcomes[..], [(_, SharedOutcome::Refused(_))]));
}

#[test]
fn test_pages_are_smaller_if_changes_are_large() {
    let project = uuid::Uuid::new_v4();
    // Only the length matters, because nothing of it is received.
    let huge = "Content-Length: 99000000\r\n";
    let page = json!({"changes": [], "cursor": 4}).to_string();
    let too_much = || (200, huge, String::new());
    let answers = vec![
        too_much(),
        too_much(),
        (200, "", page.clone()),
        (200, "", page),
    ];
    let (client, received) = serve(answers);
    let client = with_key(client);
    let mut limit = 200;
    for _ in 0..2 {
        block_on(client.changes(project, 4, &mut limit)).unwrap();
    }
    assert_eq!(limit, 48);
    let lines = received.iter().take(4).map(|(line, ..)| line);
    let limits = lines.map(|line| line.rsplit_once('=').unwrap().1.to_string());
    assert_eq!(limits.collect::<Vec<_>>(), ["200", "50", "12", "24"]);
}

#[test]
fn test_events() {
    let id: uuid::Uuid = ID.parse().unwrap();
    let project = json!({"project_id": ID, "seq": 12, "request_id": ID});
    let share = json!({"share_id": ID});
    let text = format!(
        ": ping\n\nevent: head\ndata: {project}\n\nevent: later\ndata: {project}\n\n\
         event: changes\r\ndata: {project}\r\n\r\nevent: changes\ndata: nothing\n\n\
         event: file_requested\ndata: {project}\n\nevent: file_ready\ndata: {project}\n\n\
         event: membership\ndata: {project}\n\nevent: feedback\ndata: {share}\n\n"
    );
    let (client, _received) = serve(vec![(200, "", text)]);
    let client = with_key(client);
    block_on(async {
        let mut events = client.events().await.unwrap();
        let changes = HubEvent::Changes {
            project: id,
            last: 12,
        };
        for expected in [
            changes,
            changes,
            HubEvent::FileRequested {
                project: id,
                request: id,
            },
            HubEvent::FileReady {
                project: id,
                request: id,
            },
            HubEvent::Membership { project: id },
            HubEvent::Feedback { share: id },
        ] {
            assert_eq!(events.next().await, Ok(expected));
        }
        assert!(events.next().await.is_err(), "the connection has ended");
    });
}

#[test]
fn test_files_of_shared_projects() {
    let id: Uuid = ID.parse().unwrap();
    let open = json!({"changes": [{"any": 1}], "cursor": 9, "pending_file_requests": [
        {"id": ID, "record_id": ID, "file_kind": "rendition"},
        {"id": ID, "record_id": ID, "file_kind": "of a later Hub"},
    ]});
    let (client, received) = serve(vec![
        (201, "", json!({"id": ID}).to_string()),
        (200, "", open.to_string()),
        (200, "", json!({"id": ID}).to_string()),
        (409, "", error("not_pending", "")),
        (409, "", error("not_ready", "")),
        (200, "", "content".into()),
        (200, "", "too much".into()),
        (404, "", error("not_found", "")),
    ]);
    let client = with_key(client);
    let kind = SharedFileKind::Original;
    assert_eq!(block_on(client.request_file(id, id, kind)), Ok(id));
    let (line, _, body) = received.recv().unwrap();
    assert_eq!(line, format!("POST /api/v1/projects/{ID}/file-requests"));
    assert_eq!(body, json!({"record_id": ID, "file_kind": "original"}));

    let requests = block_on(client.file_requests(id, 8)).unwrap();
    assert!(requests.has_changes);
    assert_eq!(requests.open.len(), 1);
    assert_eq!(requests.open[0].kind, SharedFileKind::Preview);

    assert_eq!(block_on(client.send_file(id, vec![1, 2, 3])), Ok(()));
    let late = block_on(client.send_file(id, vec![1, 2, 3]));
    assert_eq!(late, Err(HubError::NotFound));

    let mut file = Vec::new();
    let result = block_on(client.receive_file(id, 7, &mut file));
    assert_eq!((result, file.len()), (Err(HubError::NotReady), 0));
    assert_eq!(block_on(client.receive_file(id, 7, &mut file)), Ok(()));
    assert_eq!(file, b"content");
    let result = block_on(client.receive_file(id, 7, &mut Vec::new()));
    assert!(matches!(result, Err(HubError::Hub(_))));
    assert_eq!(block_on(client.cancel_file_request(id)), Ok(()));
}

#[test]
fn test_invitations_and_members() {
    let id: uuid::Uuid = ID.parse().unwrap();
    let other = "99999999-2222-4333-8444-555555555555";
    let member = |key: &str, name: &str| {
        json!({"key_id": key, "user_id": ID, "key_label": "Laptop", "display_name": name,
               "role": "comment+rate", "added_at": "2026-12-27T10:00:00Z"})
    };
    let project = json!({"id": ID, "name": "Trip", "role": "edit", "original_sync_enabled": false,
                         "propagate_file_deletion": true});
    let (client, received) = serve(vec![
        (
            201,
            "",
            json!({"code": "ABCD", "expires_in_seconds": 900}).to_string(),
        ),
        (201, "", json!({"key_id": ID, "project_id": ID}).to_string()),
        (200, "", json!({"project_id": ID}).to_string()),
        (
            200,
            "",
            json!([member(other, " "), member(ID, "Ben")]).to_string(),
        ),
        (204, "", String::new()),
        (204, "", String::new()),
        (204, "", String::new()),
        (200, "", project.to_string()),
        (204, "", String::new()),
        (403, "", error("invalid_code", "expired")),
        (403, "", error("forbidden", "hub owner only")),
        (200, "", "[]".into()),
    ]);
    let client = with_key(client);
    let next = || {
        let (line, headers, body) = received.recv().unwrap();
        (line, headers.contains("authorization:"), body)
    };

    let code = block_on(client.invite(id, MemberRights::CommentAndRate)).unwrap();
    assert_eq!((code.code.as_str(), code.expires_in_seconds), ("ABCD", 900));
    let (line, _, body) = next();
    assert_eq!(line, format!("POST /api/v1/projects/{ID}/invite-codes"));
    assert_eq!(body, json!({"role": "comment+rate"}));

    // The key is only in the content, because the Hub does not know it yet.
    let key = block_on(client.join("Laptop", "ab-cd o", " Ben \n B ")).unwrap();
    assert_eq!(key, id);
    let (line, has_key, body) = next();
    assert_eq!(line, "POST /api/v1/projects/invitations/join");
    assert!(!has_key);
    assert_eq!(
        body,
        json!({"api_key": KEY, "label": "Laptop", "code": "ABCD0", "display_name": "Ben B"})
    );

    assert_eq!(block_on(client.accept_invitation("ab cd")), Ok(id));
    let (line, has_key, body) = next();
    assert_eq!(line, "POST /api/v1/projects/invitations/redeem");
    assert!(has_key && body == json!({"code": "ABCD"}));

    // Two computers of the same person.
    let members = block_on(client.members(id)).unwrap();
    let [found] = &members[..] else {
        panic!("{members:?}");
    };
    assert_eq!((found.name.as_str(), found.id), ("Laptop", id));
    assert_eq!(found.rights, MemberRights::CommentAndRate);
    next();
    block_on(client.set_member_rights(id, found, MemberRights::View)).unwrap();
    let (line, _, body) = next();
    let path = format!("/api/v1/projects/{ID}/collaborators/{other}");
    assert_eq!(line, format!("PATCH {path}"));
    assert_eq!(body, json!({"role": "view"}));
    block_on(client.remove_member(id, found)).unwrap();
    assert_eq!(next().0, format!("DELETE {path}"));
    block_on(client.leave_project(id)).unwrap();
    assert_eq!(next().0, format!("DELETE /api/v1/projects/{ID}/membership"));

    let project = block_on(client.project(id)).unwrap();
    assert!(project.deletes_files && project.has_member_rights && !project.has_originals);
    next();
    block_on(client.set_deletes_files(id, false)).unwrap();
    assert_eq!(next().2, json!({"propagate_file_deletion": false}));

    let expired = block_on(client.accept_invitation("x"));
    assert_eq!(expired, Err(HubError::InvalidCode));
    assert_eq!(block_on(client.is_hub_owner()), Ok(false));
    assert_eq!(block_on(client.is_hub_owner()), Ok(true));
}

/// A Hub over HTTPS with a self-signed certificate, which no system trusts (ADR-069). Answers
/// every request with the version, so that a trusted client can connect.
fn serve_tls(certificate: &rcgen::Certificate, key: &rcgen::KeyPair) -> HubAddress {
    use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};

    let config = rustls::ServerConfig::builder_with_provider(crate::certificate::provider())
        .with_protocol_versions(rustls::DEFAULT_VERSIONS)
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(certificate.der().to_vec())],
            PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(key.serialize_der())),
        )
        .unwrap();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let Ok(mut connection) = rustls::ServerConnection::new(Arc::new(config.clone())) else {
                continue;
            };
            let mut tls = rustls::Stream::new(&mut connection, &mut stream);
            // Read the request, up to the empty line that ends the headers.
            let mut reader = BufReader::new(tls);
            let mut line = String::new();
            loop {
                line.clear();
                if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
                    break;
                }
            }
            let body = VERSION;
            let head = format!("HTTP/1.1 200 X\r\nContent-Length: {}\r\n", body.len());
            let _ = write!(reader.get_mut(), "{head}Connection: close\r\n\r\n{body}");
        }
    });
    HubAddress::parse("https://127.0.0.1", Some(port)).unwrap()
}

/// A self-signed certificate for this computer, with the name that a client checks.
fn offered_certificate() -> (rcgen::Certificate, rcgen::KeyPair) {
    let key = rcgen::KeyPair::generate().unwrap();
    let mut params = rcgen::CertificateParams::new(Vec::<String>::new()).unwrap();
    params.subject_alt_names = vec![rcgen::SanType::IpAddress("127.0.0.1".parse().unwrap())];
    params
        .distinguished_name
        .push(rcgen::DnType::CommonName, "Offered Hub");
    params.not_before = rcgen::date_time_ymd(2020, 1, 1);
    params.not_after = rcgen::date_time_ymd(2049, 1, 1);
    let certificate = params.self_signed(&key).unwrap();
    (certificate, key)
}

#[test]
fn test_offered_certificate_is_shown_and_can_be_trusted() {
    let (certificate, key) = offered_certificate();
    let address = serve_tls(&certificate, &key);

    // Without trust, the connection fails, and the error carries the offered certificate.
    let client = HubClient::new(address.clone(), &[]).unwrap();
    let error = block_on(client.version()).unwrap_err();
    let HubError::Connection {
        problem:
            ConnectionProblem::Certificate {
                certificate: Some(info),
                ..
            },
        ..
    } = error
    else {
        panic!("expected a certificate error with the offered certificate, got {error:?}");
    };
    assert_eq!(info.subject, "Offered Hub");
    assert_eq!(info.fingerprint, fingerprint(certificate.der().as_ref()));

    // With the saved fingerprint, the same certificate is accepted, and the Hub answers.
    let trusted = [TrustedCertificate {
        server: address.origin().to_string(),
        fingerprint: info.fingerprint.clone(),
    }];
    let client = HubClient::new(address.clone(), &trusted).unwrap();
    assert_eq!(block_on(client.version()), Ok(HubVersion("0.1.0".into())));

    // A different saved fingerprint does not accept the certificate.
    let trusted = [TrustedCertificate {
        server: address.origin().to_string(),
        fingerprint: "00".repeat(32),
    }];
    let client = HubClient::new(address.clone(), &trusted).unwrap();
    assert!(matches!(
        block_on(client.version()),
        Err(HubError::Connection {
            problem: ConnectionProblem::Certificate { .. },
            ..
        })
    ));

    // A fingerprint saved for another server does not count either.
    let trusted = [TrustedCertificate {
        server: "https://other.example.com".into(),
        fingerprint: info.fingerprint.clone(),
    }];
    let client = HubClient::new(address.clone(), &trusted).unwrap();
    assert!(matches!(
        block_on(client.version()),
        Err(HubError::Connection {
            problem: ConnectionProblem::Certificate { .. },
            ..
        })
    ));
}
