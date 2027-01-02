//! The audit log, and what clients learn when writing to it fails.

use lumenark_catalog::AuditOutcome;
use lumenark_core::{EditGraph, ImageFormat, ImageId, ImageRef};
use lumenark_services::{DevelopPreset, PresetStore};
use rmcp::handler::server::wrapper::{Json, Parameters};

use super::{assert_in_order, expect_error, set_rating, test_server, test_server_with_options};
use crate::dto::{
    AddTagsRequest, ApplyPresetRequest, AuditListRequest, GetImageRequest, SetLabelRequest,
    SetRatingRequest,
};
use crate::error::McpError;
use crate::server::{LumenarkMcp, PostCommitFailure};
use crate::settings::McpOptions;

#[test]
fn restart_marks_interrupted_audit_outcome_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("restart.lumcat");
    {
        let catalog = lumenark_catalog::Catalog::create(&path).unwrap();
        catalog
            .begin_audit(lumenark_catalog::AuditRecord {
                transport: "stdio",
                actor: "local",
                tool: "library_set_rating",
                target_ids: &[],
                detail: Some("rating=5"),
            })
            .unwrap();
    }

    let server = LumenarkMcp::open(&path, McpOptions::default()).unwrap();
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "unknown");
    assert!(
        audit.entries[0]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("may have committed"))
    );
    drop(server);

    let server = LumenarkMcp::open(&path, McpOptions::default()).unwrap();
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "unknown");
}

/// Older versions of the app cannot read what assistants edit from now on.
#[test]
fn file_backed_open_backs_up_a_catalog_with_an_older_edit_format_once() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("older.lumcat");
    drop(lumenark_catalog::Catalog::create(&path).unwrap());
    // `PRAGMA user_version` in the header of the file, which this crate cannot set with SQL.
    let mut content = std::fs::read(&path).unwrap();
    content[60..64].copy_from_slice(&1_u32.to_be_bytes());
    std::fs::write(&path, content).unwrap();

    for _ in 0..2 {
        drop(LumenarkMcp::open(&path, McpOptions::default()).unwrap());
        let backups = std::fs::read_dir(dir.path().join("backups")).unwrap();
        let names: Vec<_> = backups.map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(names.len(), 1);
        let name = names[0].to_string_lossy();
        assert!(name.ends_with("-before-update.lumcat"), "{name}");
    }
}

#[test]
fn file_backed_open_stops_if_an_older_edit_format_cannot_be_backed_up() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("older.lumcat");
    drop(lumenark_catalog::Catalog::create(&path).unwrap());
    let mut content = std::fs::read(&path).unwrap();
    content[60..64].copy_from_slice(&1_u32.to_be_bytes());
    std::fs::write(&path, &content).unwrap();
    std::fs::write(dir.path().join("backups"), "not a folder").unwrap();

    let result = LumenarkMcp::open(&path, McpOptions::default());
    assert!(matches!(result, Err(McpError::Backup(_))));
    assert_eq!(std::fs::read(&path).unwrap(), content);
}

#[test]
fn committed_write_reports_and_retries_audit_finalization_failure() {
    let (server, ids) = test_server(&["a.jpg"]);
    server.lock_state().unwrap().fail_audit_finishes = true;
    let error = match server.library_set_rating(Parameters(SetRatingRequest {
        ids: vec![ids[0].to_string()],
        rating: 5,
    })) {
        Err(error) => error,
        Ok(_) => panic!("injected audit failure must be returned"),
    };
    assert!(error.message.contains("operation committed"));
    assert!(error.message.contains("do not retry"));

    {
        let mut state = server.lock_state().unwrap();
        assert_eq!(state.pending_audits.len(), 1);
        state.fail_audit_finishes = false;
    }
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "success");
    assert!(
        audit.entries[0]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("rating=5"))
    );
    assert!(server.lock_state().unwrap().pending_audits.is_empty());
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: ids[0].to_string(),
        }))
        .unwrap();
    assert_eq!(detail.rating, 5);
}

#[test]
fn persisted_audit_outcome_recovers_from_ambiguous_finish_error() {
    let (server, ids) = test_server(&["a.jpg"]);
    server.lock_state().unwrap().fail_audit_after_finish = true;
    let error = expect_error(set_rating(&server, ids[0], 5));
    assert!(error.message.contains("audit finalization failed"));
    assert!(error.message.contains("after the outcome was persisted"));
    assert_eq!(
        error.data.as_ref().unwrap()["commit_status"],
        serde_json::json!("committed")
    );
    {
        let state = server.lock_state().unwrap();
        assert_eq!(state.pending_audits.len(), 1);
        let pending = &state.pending_audits[0];
        let persisted = state.catalog.get_audit(pending.id).unwrap().unwrap();
        assert_eq!(persisted.outcome, AuditOutcome::Success);
        assert!(persisted.finished_at.is_some());
        assert_eq!(persisted.detail, pending.detail);
    }

    // Keep the post-finish fault enabled. Reconciliation must recognize the
    // exact persisted row instead of calling the single-use finish again.
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "success");
    assert!(server.lock_state().unwrap().pending_audits.is_empty());
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: ids[0].to_string(),
        }))
        .unwrap();
    assert_eq!(detail.rating, 5);
}

#[test]
fn mismatched_finished_audit_outcome_remains_blocked() {
    let (server, ids) = test_server(&["a.jpg"]);
    server.lock_state().unwrap().fail_audit_finishes = true;
    assert!(set_rating(&server, ids[0], 5).is_err());
    {
        let mut state = server.lock_state().unwrap();
        state.fail_audit_finishes = false;
        let pending = state.pending_audits[0].clone();
        state
            .catalog
            .finish_audit(pending.id, AuditOutcome::Error, Some("different outcome"))
            .unwrap();
    }

    let error =
        expect_error(server.mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) })));
    assert!(error.message.contains("still failing"));
    assert!(error.message.contains("already finished"));
    assert_eq!(server.lock_state().unwrap().pending_audits.len(), 1);
}

#[test]
fn rejected_write_reports_and_retries_audit_finalization_failure() {
    let (server, ids) = test_server(&["a.jpg"]);
    server.lock_state().unwrap().fail_audit_finishes = true;
    let error = match server.library_set_rating(Parameters(SetRatingRequest {
        ids: vec![ids[0].to_string()],
        rating: 6,
    })) {
        Err(error) => error,
        Ok(_) => panic!("invalid rating must be rejected"),
    };
    assert!(error.message.contains("operation failed"));
    assert!(error.message.contains("audit finalization"));

    {
        let mut state = server.lock_state().unwrap();
        assert_eq!(state.pending_audits.len(), 1);
        state.fail_audit_finishes = false;
    }
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "rejected");
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: ids[0].to_string(),
        }))
        .unwrap();
    assert_eq!(detail.rating, 0);
}

#[test]
fn read_only_audit_failure_reports_clean_and_eventually_rejected() {
    let (server, ids) = test_server_with_options(
        &["a.jpg"],
        McpOptions {
            read_only: true,
            ..McpOptions::default()
        },
    );
    server.lock_state().unwrap().fail_audit_finishes = true;
    let error = expect_error(set_rating(&server, ids[0], 5));
    assert!(error.message.contains("write was rejected"));
    assert!(error.message.contains("no mutation occurred"));
    assert!(error.message.contains("audit finalization failed"));
    let data = error.data.as_ref().unwrap();
    assert_eq!(data["commit_status"], serde_json::json!("clean"));
    assert!(
        data["original_error"]
            .as_str()
            .is_some_and(|message| message.contains("read-only"))
    );
    assert_eq!(server.lock_state().unwrap().pending_audits.len(), 1);

    server.lock_state().unwrap().fail_audit_finishes = false;
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "rejected");
    assert!(server.lock_state().unwrap().pending_audits.is_empty());
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: ids[0].to_string(),
        }))
        .unwrap();
    assert_eq!(detail.rating, 0);
}

#[test]
fn definite_post_commit_error_does_not_advise_retry() {
    let (server, ids) = test_server(&["a.jpg"]);
    server.lock_state().unwrap().post_commit_failure = Some(PostCommitFailure::Committed);
    let error = expect_error(set_rating(&server, ids[0], 5));
    assert!(error.message.contains("operation committed"));
    assert!(error.message.contains("do not retry"));
    assert_eq!(
        error.data.as_ref().unwrap()["commit_status"],
        serde_json::json!("committed")
    );
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: ids[0].to_string(),
        }))
        .unwrap();
    assert_eq!(detail.rating, 5);
    assert!(set_rating(&server, ids[0], 4).is_ok());
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert!(audit.entries.iter().any(|entry| {
        entry
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("commit_status=committed"))
    }));
}

#[test]
fn uncertain_post_commit_error_reloads_or_poisons_state() {
    let (server, ids) = test_server(&["a.jpg"]);
    server.lock_state().unwrap().post_commit_failure = Some(PostCommitFailure::Unknown);
    let error = expect_error(set_rating(&server, ids[0], 5));
    assert!(error.message.contains("outcome is unknown"));
    assert!(error.message.contains("library was reloaded"));
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: ids[0].to_string(),
        }))
        .unwrap();
    assert_eq!(detail.rating, 5);

    {
        let mut state = server.lock_state().unwrap();
        state.post_commit_failure = Some(PostCommitFailure::Unknown);
        state.fail_library_reload = true;
    }
    let error = expect_error(set_rating(&server, ids[0], 4));
    assert!(error.message.contains("reconciliation failed"));
    assert!(error.message.contains("restart"));
    assert!(server.lock_state().is_err());
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 2);
}

#[test]
fn all_failed_batch_preserves_results_when_audit_finalization_fails() {
    let (server, ids) = test_server(&["a.jpg"]);
    server.lock_state().unwrap().fail_audit_finishes = true;
    let error = expect_error(server.library_add_tags(Parameters(AddTagsRequest {
        ids: vec![ids[0].to_string()],
        tags: vec!["/".into(), "/".into()],
    })));
    assert!(error.message.contains("without a catalog mutation"));
    let data = error.data.as_ref().unwrap();
    assert_eq!(data["commit_status"], serde_json::json!("clean"));
    assert_eq!(data["result"]["results"].as_array().unwrap().len(), 2);
    assert!(
        data["result"]["results"]
            .as_array()
            .unwrap()
            .iter()
            .all(|result| result["error"].is_string())
    );
    server.lock_state().unwrap().fail_audit_finishes = false;
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "error");
    let Json(keywords) = server.library_list_keywords().unwrap();
    assert!(keywords.keywords.is_empty());
}

#[test]
fn deferred_batch_errors_preserve_results_status_and_audit() {
    for (failure, expected_status) in [
        (PostCommitFailure::Committed, "committed"),
        (PostCommitFailure::Unknown, "unknown"),
    ] {
        for fail_audit in [false, true] {
            let (server, ids) = test_server(&["a.jpg"]);
            {
                let mut state = server.lock_state().unwrap();
                state.post_commit_failure_on_call = Some((2, failure));
                state.fail_audit_finishes = fail_audit;
            }
            let error = expect_error(server.library_add_tags(Parameters(AddTagsRequest {
                ids: vec![ids[0].to_string()],
                tags: vec!["first".into(), "second".into()],
            })));
            assert!(error.message.contains("deferred"));
            assert!(error.message.contains("Item results are included"));
            assert_eq!(
                error.message.contains("audit finalization also failed"),
                fail_audit
            );
            let data = error.data.as_ref().unwrap();
            assert_eq!(data["commit_status"], serde_json::json!(expected_status));
            let results = data["result"]["results"].as_array().unwrap();
            assert_eq!(results.len(), 2);
            assert!(results[0]["error"].is_null());
            assert!(results[0]["keyword_id"].is_i64());
            assert!(results[1]["error"].is_string());
            assert!(results[1]["keyword_id"].is_null());
            assert_eq!(
                server.lock_state().unwrap().pending_audits.len(),
                usize::from(fail_audit)
            );

            server.lock_state().unwrap().fail_audit_finishes = false;
            let Json(audit) = server
                .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
                .unwrap();
            assert_eq!(audit.entries.len(), 1);
            assert_eq!(audit.entries[0].outcome, "partial");
            let detail = audit.entries[0].detail.as_deref().unwrap();
            assert!(detail.contains(&format!("commit_status={expected_status}")));
            assert!(detail.contains("deferred_error=injected"));
            assert!(server.lock_state().unwrap().pending_audits.is_empty());

            // The injected failure happens after the service call. Especially for
            // an unknown outcome, verify the reloaded catalog instead of trusting
            // the per-item error to describe whether the second tag was written.
            let Json(detail) = server
                .library_get_image(Parameters(GetImageRequest {
                    id: ids[0].to_string(),
                }))
                .unwrap();
            assert!(detail.keywords.iter().any(|keyword| keyword == "first"));
            assert!(detail.keywords.iter().any(|keyword| keyword == "second"));
        }
    }
}

#[test]
fn ordinary_audit_detail_preserves_counts_and_ids_before_oversized_tags() {
    let (server, ids) = test_server(&["a.jpg"]);
    let Json(response) = server
        .library_add_tags(Parameters(AddTagsRequest {
            ids: vec![ids[0].to_string()],
            tags: vec!["x".repeat(5_000)],
        }))
        .unwrap();
    assert!(response.results[0].keyword_id.is_some());

    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    let detail = audit.entries[0].detail.as_deref().unwrap();
    assert_in_order(
        detail,
        &[
            "requested=1 images",
            "failed=0 tags",
            "created_count=1",
            "created_keyword_ids=[",
            "tags=",
        ],
    );
    assert!(detail.contains('…'), "{detail}");
    assert!(!detail.contains(&"x".repeat(513)));
    assert!(detail.chars().count() <= 4_096);
}

#[test]
fn deferred_error_survives_oversized_operation_detail() {
    let (server, ids) = test_server(&["a.jpg"]);
    server.lock_state().unwrap().post_commit_failure_on_call =
        Some((2, PostCommitFailure::Committed));
    let error = expect_error(server.library_add_tags(Parameters(AddTagsRequest {
        ids: vec![ids[0].to_string()],
        tags: vec!["x".repeat(5_000), "second".into()],
    })));
    assert_eq!(
        error.data.as_ref().unwrap()["commit_status"],
        serde_json::json!("committed")
    );

    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    let detail = audit.entries[0].detail.as_deref().unwrap();
    assert!(
        detail.starts_with(
            "commit_status=committed; deferred_error=injected definite post-commit failure"
        ),
        "{detail}"
    );
    assert_in_order(
        detail,
        &[
            "commit_status=committed",
            "deferred_error=injected",
            "requested=1 images",
            "failed=1 tags",
            "created_count=1",
            "created_keyword_ids=[",
            "tags=",
        ],
    );
    assert!(detail.contains('…'), "{detail}");
    assert!(!detail.contains(&"x".repeat(513)));
    assert!(detail.chars().count() <= 4_096);
}

#[test]
fn deferred_error_survives_reconciliation_failure_in_audit() {
    let (server, ids) = test_server(&["a.jpg"]);
    {
        let mut state = server.lock_state().unwrap();
        state.post_commit_failure_on_call = Some((1, PostCommitFailure::Unknown));
        state.fail_library_reload = true;
    }
    let error = expect_error(server.library_add_tags(Parameters(AddTagsRequest {
        ids: vec![ids[0].to_string()],
        tags: vec!["x".repeat(5_000)],
    })));
    assert!(error.message.contains("reconciliation"));
    assert!(server.lock_state().is_err());

    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries[0].outcome, "error");
    let detail = audit.entries[0].detail.as_deref().unwrap();
    assert!(
        detail.starts_with(
            "commit_status=unknown; deferred_error=injected uncertain post-commit failure"
        ),
        "{detail}"
    );
    assert_in_order(
        detail,
        &[
            "commit_status=unknown",
            "deferred_error=injected",
            "reconciliation failed: injected library reconciliation failure",
            "requested=1 images",
            "failed=1 tags",
            "created_count=0",
            "created_keyword_ids=[]",
            "tags=",
        ],
    );
    assert!(detail.contains('…'), "{detail}");
    assert!(!detail.contains(&"x".repeat(513)));
    assert!(detail.chars().count() <= 4_096);
}

#[test]
fn audit_metadata_is_bounded_and_duplicate_ids_are_rejected() {
    let (server, ids) = test_server(&["a.jpg"]);
    let oversized = vec!["x".repeat(10_000); 201];
    assert!(
        server
            .library_set_rating(Parameters(SetRatingRequest {
                ids: oversized,
                rating: 4,
            }))
            .is_err()
    );
    let target = ids[0].to_string();
    assert!(
        server
            .library_set_rating(Parameters(SetRatingRequest {
                ids: vec![target.clone(), target.clone()],
                rating: 4,
            }))
            .is_err()
    );
    assert!(
        server
            .library_set_label(Parameters(SetLabelRequest {
                ids: vec![target.clone()],
                label: String::new(),
            }))
            .is_err()
    );
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 3);
    let bounded = audit
        .entries
        .iter()
        .find(|entry| entry.target_ids.len() == 200)
        .unwrap();
    assert!(bounded.target_ids.iter().all(|id| id.len() == 128));
    assert!(
        bounded
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("audit targets bounded"))
    );
    assert!(bounded.detail.as_ref().unwrap().chars().count() <= 4_096);
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest { id: target }))
        .unwrap();
    assert_eq!(detail.rating, 0);
    assert_eq!(detail.label, None);
}

#[test]
fn preset_audit_counts_survive_an_oversized_preset_name() {
    let dir = tempfile::tempdir().unwrap();
    let preset_path = dir.path().join("presets.json");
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
    let mut source = EditGraph::new(ImageId::new());
    source.base.light.exposure = 1.5;
    let preset_name = "P".repeat(5_000);
    let mut store = PresetStore::load(preset_path.clone());
    store.upsert(DevelopPreset::from_graph(preset_name.clone(), &source).unwrap());
    store.save().unwrap();
    let server = LumenarkMcp::with_options(
        catalog,
        McpOptions {
            develop_presets_path: Some(preset_path),
            ..McpOptions::default()
        },
    )
    .unwrap();

    let Json(applied) = server
        .develop_apply_preset(Parameters(ApplyPresetRequest {
            ids: vec![id.to_string()],
            preset: preset_name,
        }))
        .unwrap();
    assert!(applied.results[0].changed);
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    let detail = audit.entries[0].detail.as_deref().unwrap();
    assert_in_order(
        detail,
        &["requested=1 images", "changed=1", "failed=0", "preset="],
    );
    assert!(detail.contains('…'), "{detail}");
    assert!(!detail.contains(&"P".repeat(513)));
    assert!(detail.chars().count() <= 4_096);
}

#[test]
fn identical_preset_audit_failure_reports_clean_not_committed() {
    let dir = tempfile::tempdir().unwrap();
    let preset_path = dir.path().join("presets.json");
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
    let mut source = EditGraph::new(ImageId::new());
    source.base.light.exposure = 1.5;
    let mut store = PresetStore::load(preset_path.clone());
    store.upsert(DevelopPreset::from_graph("Portrait".into(), &source).unwrap());
    store.save().unwrap();
    let server = LumenarkMcp::with_options(
        catalog,
        McpOptions {
            develop_presets_path: Some(preset_path),
            ..McpOptions::default()
        },
    )
    .unwrap();
    let request = || {
        Parameters(ApplyPresetRequest {
            ids: vec![id.to_string()],
            preset: "Portrait".into(),
        })
    };
    let Json(first) = server.develop_apply_preset(request()).unwrap();
    assert!(first.results[0].changed);
    assert_eq!(
        server
            .lock_state()
            .unwrap()
            .catalog
            .list_history(id)
            .unwrap()
            .len(),
        2
    );

    server.lock_state().unwrap().fail_audit_finishes = true;
    let error = expect_error(server.develop_apply_preset(request()));
    assert!(error.message.contains("without a catalog mutation"));
    assert!(!error.message.contains("operation committed"));
    let data = error.data.as_ref().unwrap();
    assert_eq!(data["commit_status"], serde_json::json!("clean"));
    assert_eq!(data["result"]["results"][0]["changed"], false);
    assert!(data["result"]["results"][0]["error"].is_null());
    assert_eq!(
        server
            .lock_state()
            .unwrap()
            .catalog
            .list_history(id)
            .unwrap()
            .len(),
        2
    );

    server.lock_state().unwrap().fail_audit_finishes = false;
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 2);
    assert_eq!(audit.entries[0].outcome, "success");
    assert!(
        audit.entries[0]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("changed=0"))
    );
}

#[test]
fn invalid_write_is_audited_without_mutating() {
    let (server, ids) = test_server(&["a.jpg"]);
    let target = ids[0].to_string();
    let result = server.library_set_rating(Parameters(SetRatingRequest {
        ids: vec![target.clone()],
        rating: 6,
    }));
    assert!(result.is_err());
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest { id: target }))
        .unwrap();
    assert_eq!(detail.rating, 0);
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: None }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "rejected");
    assert!(
        audit.entries[0]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("rating"))
    );
}
