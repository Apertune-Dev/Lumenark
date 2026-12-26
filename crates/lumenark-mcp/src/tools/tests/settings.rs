//! Settings and read-only mode.

use lumenark_core::{ImageFormat, ImageRef};
use rmcp::handler::server::wrapper::{Json, Parameters};
use serde_json::Value;

use super::{expect_error, test_server, test_server_with_options};
use crate::dto::{
    AuditListRequest, FlagRequest, GetImageRequest, SetRatingRequest, SettingsGetRequest,
    SettingsSetRequest,
};
use crate::server::LumenarkMcp;
use crate::settings::McpOptions;

#[test]
fn read_only_rejects_write_and_settings_cannot_loosen_it() {
    let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
    let image = ImageRef::new(
        "/photos/a.jpg".into(),
        60,
        40,
        ImageFormat::Jpeg,
        String::new(),
    );
    let id = image.id;
    catalog.insert_image(&image).unwrap();
    let server = LumenarkMcp::with_options(
        catalog,
        McpOptions {
            read_only: true,
            ..McpOptions::default()
        },
    )
    .unwrap();
    let target = id.to_string();
    let result = server.library_set_rating(Parameters(SetRatingRequest {
        ids: vec![target.clone()],
        rating: 5,
    }));
    assert!(result.is_err());
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest { id: target.clone() }))
        .unwrap();
    assert_eq!(detail.rating, 0);
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: None }))
        .unwrap();
    assert_eq!(audit.entries[0].outcome, "rejected");

    let result = server.settings_set(Parameters(SettingsSetRequest {
        key: "read_only".into(),
        value: Value::Bool(false),
    }));
    assert!(result.is_err());
    let result = server.settings_set(Parameters(SettingsSetRequest {
        key: "audit_limit".into(),
        value: serde_json::json!(42),
    }));
    assert!(result.is_err());
    let Json(info) = server
        .settings_get(Parameters(SettingsGetRequest {
            key: "read_only".into(),
        }))
        .unwrap();
    assert_eq!(info.value, Value::Bool(true));
    assert_eq!(info.source, "startup-override");
    assert!(!info.persisted);
}

#[test]
fn settings_provenance_distinguishes_default_file_and_cli_values() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("settings.json");
    let (server, _) = test_server_with_options(
        &[],
        McpOptions {
            settings_path: Some(path.clone()),
            ..McpOptions::default()
        },
    );
    let Json(info) = server
        .settings_get(Parameters(SettingsGetRequest {
            key: "audit_limit".into(),
        }))
        .unwrap();
    assert_eq!(info.source, "default");
    assert!(!info.persisted);
    drop(server);

    std::fs::write(&path, "{\"read_only\":true}").unwrap();
    let (server, _) = test_server_with_options(
        &[],
        McpOptions {
            settings_path: Some(path.clone()),
            ..McpOptions::default()
        },
    );
    let Json(info) = server
        .settings_get(Parameters(SettingsGetRequest {
            key: "read_only".into(),
        }))
        .unwrap();
    assert_eq!(info.source, "file");
    assert!(info.persisted);
    let Json(info) = server
        .settings_get(Parameters(SettingsGetRequest {
            key: "audit_limit".into(),
        }))
        .unwrap();
    assert_eq!(info.source, "default");
    assert!(!info.persisted);
    drop(server);

    let (server, _) = test_server_with_options(
        &[],
        McpOptions {
            settings_path: Some(path),
            read_only: true,
            ..McpOptions::default()
        },
    );
    let Json(info) = server
        .settings_get(Parameters(SettingsGetRequest {
            key: "read_only".into(),
        }))
        .unwrap();
    assert_eq!(info.source, "startup-override");
    assert!(!info.persisted);
}

#[test]
fn session_read_only_does_not_persist_or_cap_audit_visibility() {
    let dir = tempfile::tempdir().unwrap();
    let settings_path = dir.path().join("settings.json");
    let original = "{\"read_only\":false,\"audit_limit\":7}\n";
    std::fs::write(&settings_path, original).unwrap();
    let (server, ids) = test_server_with_options(
        &["a.jpg"],
        McpOptions {
            settings_path: Some(settings_path.clone()),
            ..McpOptions::default()
        },
    );
    let target = ids[0].to_string();
    let Json(info) = server
        .settings_set(Parameters(SettingsSetRequest {
            key: "read_only".into(),
            value: Value::Bool(true),
        }))
        .unwrap();
    assert_eq!(info.source, "session");
    assert!(!info.persisted);
    assert_eq!(std::fs::read_to_string(&settings_path).unwrap(), original);

    for _ in 0..8 {
        assert!(
            server
                .library_flag(Parameters(FlagRequest {
                    ids: vec![target.clone()],
                    flag: "pick".into(),
                }))
                .is_err()
        );
    }
    assert!(
        server
            .settings_set(Parameters(SettingsSetRequest {
                key: "read_only".into(),
                value: Value::Bool(false),
            }))
            .is_err()
    );
    let Json(default_page) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: None }))
        .unwrap();
    assert_eq!(default_page.entries.len(), 7);
    let Json(requested_page) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(20) }))
        .unwrap();
    assert_eq!(requested_page.entries.len(), 10);
    assert!(
        requested_page
            .entries
            .iter()
            .any(|entry| entry.tool == "settings_set"
                && entry.target_ids == ["setting:read_only"]
                && entry.detail.as_deref().is_some_and(|detail| {
                    detail.contains("session only") && detail.contains("false -> true")
                }))
    );
}

#[test]
fn repeated_session_read_only_noop_audit_failure_is_clean() {
    let (server, _) = test_server(&[]);
    let request = || {
        Parameters(SettingsSetRequest {
            key: "read_only".into(),
            value: Value::Bool(true),
        })
    };
    server.settings_set(request()).unwrap();
    server.lock_state().unwrap().fail_audit_finishes = true;

    let error = expect_error(server.settings_set(request()));
    assert!(error.message.contains("without a catalog mutation"));
    assert!(!error.message.contains("operation committed"));
    let data = error.data.as_ref().unwrap();
    assert_eq!(data["commit_status"], serde_json::json!("clean"));
    assert_eq!(data["result"]["value"], Value::Bool(true));
    assert_eq!(data["result"]["source"], serde_json::json!("session"));
    assert_eq!(server.lock_state().unwrap().pending_audits.len(), 1);

    server.lock_state().unwrap().fail_audit_finishes = false;
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 2);
    assert_eq!(audit.entries[0].tool, "settings_set");
    assert_eq!(audit.entries[0].outcome, "success");
    assert!(
        audit.entries[0]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("true -> true"))
    );
}

#[test]
fn read_only_change_cannot_overtake_a_paused_write() {
    use std::sync::{Arc, Barrier, mpsc};
    use std::time::Duration;

    let (mut server, ids) = test_server(&["a.jpg"]);
    let write_started = Arc::new(Barrier::new(2));
    let write_release = Arc::new(Barrier::new(2));
    server.write_started = Some(write_started.clone());
    server.write_release = Some(write_release.clone());
    let server = Arc::new(server);
    let target = ids[0].to_string();

    let writer_server = server.clone();
    let writer_target = target.clone();
    let writer = std::thread::spawn(move || {
        writer_server.library_set_rating(Parameters(SetRatingRequest {
            ids: vec![writer_target],
            rating: 5,
        }))
    });
    write_started.wait();

    let settings_started = Arc::new(Barrier::new(2));
    let (settings_tx, settings_rx) = mpsc::channel();
    let settings_server = server.clone();
    let thread_started = settings_started.clone();
    std::thread::spawn(move || {
        thread_started.wait();
        let result = settings_server.settings_set(Parameters(SettingsSetRequest {
            key: "read_only".into(),
            value: Value::Bool(true),
        }));
        settings_tx.send(result).unwrap();
    });
    settings_started.wait();
    assert!(matches!(
        settings_rx.recv_timeout(Duration::from_millis(150)),
        Err(mpsc::RecvTimeoutError::Timeout)
    ));

    write_release.wait();
    writer.join().unwrap().unwrap();
    let Json(info) = settings_rx
        .recv_timeout(Duration::from_secs(2))
        .unwrap()
        .unwrap();
    assert_eq!(info.source, "session");
    assert!(
        server
            .library_flag(Parameters(FlagRequest {
                ids: vec![target.clone()],
                flag: "pick".into(),
            }))
            .is_err()
    );
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest { id: target }))
        .unwrap();
    assert_eq!(detail.rating, 5);
    assert_eq!(detail.flag, "none");
}
