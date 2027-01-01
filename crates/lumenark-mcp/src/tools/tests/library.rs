//! Searching, organizing, and metadata.

use std::sync::Arc;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use lumenark_catalog::AuditOutcome;
use lumenark_core::{CameraInfo, CustomFieldDefinition, CustomFieldId, Layer, PhotoFilter, Place};
use rmcp::handler::server::wrapper::{Json, Parameters};
use serde_json::Value;

use super::{expect_error, real_server, string_ids, test_catalog, test_server};
use crate::dto::{
    AddTagsRequest, AuditListRequest, CreateFolderRequest, CustomMetadataUpdate,
    DEFAULT_SEARCH_THUMBNAILS, FlagRequest, GetImageRequest, MAX_SEARCH_THUMBNAILS, SearchRequest,
    SetCustomMetadataRequest, SetLabelRequest, SetRatingRequest,
};
use crate::render::SEARCH_THUMBNAIL_BYTES;
use crate::server::LumenarkMcp;
use crate::tools::library::count_layers;

#[tokio::test]
async fn search_filters_camera_metadata_and_validates_options() {
    let (catalog, ids) = test_catalog(&["a.jpg", "b.jpg", "c.jpg"]);
    for (id, camera) in [
        (
            ids[0],
            CameraInfo {
                maker: Some("Canon".into()),
                model: Some("EOS R5".into()),
                lens: Some("RF 50mm f/1.2L".into()),
            },
        ),
        (
            ids[1],
            CameraInfo {
                maker: Some("Nikon".into()),
                model: Some("Z6".into()),
                lens: None,
            },
        ),
    ] {
        let (image, _) = catalog.get_image(id).unwrap();
        catalog
            .update_file_info(
                &image.path,
                [image.width, image.height],
                lumenark_catalog::FileCaptureTime {
                    captured_at: image.captured_at,
                    has_capture_time: image.has_capture_time,
                    details: image.capture_time_details.as_ref(),
                    file_hash: &image.file_hash,
                },
                Some(&camera),
            )
            .unwrap();
    }
    let server = LumenarkMcp::new(catalog).unwrap();
    server.use_cpu_renderer();

    let Json(response) = server
        .library_search(Parameters(SearchRequest {
            camera: Some("eos r5".into()),
            lens: Some("50MM".into()),
            thumbnails: 0.into(),
            ..SearchRequest::default()
        }))
        .await
        .unwrap();
    assert_eq!((response.total, response.thumbnail_limit), (1, 0));
    assert_eq!(response.thumbnails_returned, 0);
    assert_eq!(response.images.len(), 1);
    assert_eq!(response.images[0].id, ids[0].to_string());
    let camera = response.images[0].camera.as_ref().unwrap();
    assert_eq!(camera.maker.as_deref(), Some("Canon"));
    assert_eq!(camera.lens.as_deref(), Some("RF 50mm f/1.2L"));
    assert!(response.images[0].thumbnail.is_none());
    assert!(response.images[0].thumbnail_error.is_none());

    // Plain words find the camera and the lens as well.
    let Json(response) = server
        .library_search(Parameters(SearchRequest {
            query: Some("canon r5 50mm".into()),
            ..SearchRequest::default()
        }))
        .await
        .unwrap();
    assert_eq!(response.total, 1);
    assert_eq!(response.images[0].id, ids[0].to_string());

    // A structured value overrides the query term and supports a multiword model.
    let Json(response) = server
        .library_search(Parameters(SearchRequest {
            query: Some("camera:Canon".into()),
            camera: Some("Nikon".into()),
            thumbnails: 0.into(),
            ..SearchRequest::default()
        }))
        .await
        .unwrap();
    assert_eq!(response.total, 1);
    assert_eq!(response.images[0].id, ids[1].to_string());

    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: ids[1].to_string(),
        }))
        .unwrap();
    let camera = detail.camera.unwrap();
    assert_eq!(camera.maker.as_deref(), Some("Nikon"));
    assert_eq!(camera.lens, None);
    let Json(legacy) = server
        .library_get_image(Parameters(GetImageRequest {
            id: ids[2].to_string(),
        }))
        .unwrap();
    assert!(legacy.camera.is_none());

    let error = expect_error(
        server
            .library_search(Parameters(SearchRequest {
                camera: Some("  ".into()),
                thumbnails: 0.into(),
                ..SearchRequest::default()
            }))
            .await,
    );
    assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
    let error = expect_error(
        server
            .library_search(Parameters(SearchRequest {
                thumbnails: (MAX_SEARCH_THUMBNAILS + 1).into(),
                ..SearchRequest::default()
            }))
            .await,
    );
    assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS);
}

#[tokio::test]
async fn search_thumbnails_succeed_and_isolate_source_changes() {
    let (_dir, server, ids, paths) = real_server(true, true);
    let originals: Vec<Vec<u8>> = paths
        .iter()
        .map(|path| std::fs::read(path).unwrap())
        .collect();
    let Json(response) = server
        .library_search(Parameters(SearchRequest::default()))
        .await
        .unwrap();
    assert_eq!(response.total, 2);
    assert_eq!(response.thumbnail_limit, DEFAULT_SEARCH_THUMBNAILS as usize);
    assert_eq!(response.thumbnails_returned, 1);
    let good = response
        .images
        .iter()
        .find(|image| image.id == ids[0].to_string())
        .unwrap();
    let changed = response
        .images
        .iter()
        .find(|image| image.id == ids[1].to_string())
        .unwrap();
    let thumbnail = good.thumbnail.as_ref().unwrap();
    assert_eq!(thumbnail.mime_type, "image/jpeg");
    assert_eq!((thumbnail.width, thumbnail.height), (384, 192));
    assert!(good.thumbnail_error.is_none());
    assert!(good.camera.is_some());
    let bytes = STANDARD.decode(&thumbnail.data).unwrap();
    assert!(bytes.len() <= SEARCH_THUMBNAIL_BYTES);
    assert_eq!(STANDARD.encode(&bytes), thumbnail.data);
    assert_eq!(
        image::guess_format(&bytes).unwrap(),
        image::ImageFormat::Jpeg
    );
    assert!(changed.thumbnail.is_none());
    assert!(changed.camera.is_none());
    let error = changed.thumbnail_error.as_ref().unwrap();
    assert_eq!(error.kind, "source_changed");
    assert!(error.message.chars().count() <= 1024);

    {
        let state = server.lock_state().unwrap();
        assert!(state.catalog.list_audit(10).unwrap().is_empty());
        let (_, graph) = state.catalog.get_image(ids[0]).unwrap();
        assert_eq!(graph.base.light.exposure, 0.5);
    }
    for (path, original) in paths.iter().zip(originals) {
        assert_eq!(std::fs::read(path).unwrap(), original);
    }

    let Json(zero) = server
        .library_search(Parameters(SearchRequest {
            thumbnails: 0.into(),
            ..SearchRequest::default()
        }))
        .await
        .unwrap();
    assert_eq!((zero.thumbnail_limit, zero.thumbnails_returned), (0, 0));
    assert!(
        zero.images
            .iter()
            .all(|image| image.thumbnail.is_none() && image.thumbnail_error.is_none())
    );

    let Json(one) = server
        .library_search(Parameters(SearchRequest {
            thumbnails: 1.into(),
            ..SearchRequest::default()
        }))
        .await
        .unwrap();
    assert_eq!(one.thumbnail_limit, 1);
    assert!(
        one.images[0].thumbnail.is_some() || one.images[0].thumbnail_error.is_some(),
        "the first page item must be selected"
    );
    assert!(
        one.images[1].thumbnail.is_none() && one.images[1].thumbnail_error.is_none(),
        "the second page item must not be rendered"
    );
    assert_eq!(
        one.thumbnails_returned,
        usize::from(one.images[0].thumbnail.is_some())
    );
}

#[tokio::test]
async fn search_render_releases_state_and_shares_one_permit() {
    let (_dir, mut server, _ids, _paths) = real_server(false, false);
    let (events, mut received) = tokio::sync::mpsc::unbounded_channel();
    server.render_waiting = Some(Arc::new(events));
    let server = Arc::new(server);
    let permit = server.render_permit.clone().acquire_owned().await.unwrap();
    let search_server = Arc::clone(&server);
    let task = tokio::spawn(async move {
        search_server
            .library_search(Parameters(SearchRequest {
                limit: Some(1),
                ..SearchRequest::default()
            }))
            .await
    });
    tokio::time::timeout(std::time::Duration::from_secs(5), received.recv())
        .await
        .unwrap()
        .unwrap();
    assert!(server.lock_state().is_ok());
    assert!(!task.is_finished());

    drop(permit);
    let Json(response) = tokio::time::timeout(std::time::Duration::from_secs(10), task)
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    assert_eq!(response.images.len(), 1);
    assert_eq!(response.thumbnails_returned, 1);
}

#[test]
fn recursive_layer_count_includes_groups() {
    let group = Layer::group("group", vec![Layer::exposure(1.0)]);
    assert_eq!(count_layers(&[group, Layer::exposure(0.5)]), 3);
}

#[test]
fn library_writes_update_memory_and_audit() {
    let (server, ids) = test_server(&["a.jpg", "b.jpg"]);
    let targets = string_ids(&ids[..1]);
    let Json(rating) = server
        .library_set_rating(Parameters(SetRatingRequest {
            ids: targets.clone(),
            rating: 4,
        }))
        .unwrap();
    assert_eq!(rating.affected, 1);
    server
        .library_set_label(Parameters(SetLabelRequest {
            ids: targets.clone(),
            label: "green".into(),
        }))
        .unwrap();
    server
        .library_flag(Parameters(FlagRequest {
            ids: targets.clone(),
            flag: "pick".into(),
        }))
        .unwrap();
    let Json(tags) = server
        .library_add_tags(Parameters(AddTagsRequest {
            ids: targets.clone(),
            tags: vec!["Places/Paris".into()],
        }))
        .unwrap();
    assert_eq!(tags.results[0].error, None);

    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: targets[0].clone(),
        }))
        .unwrap();
    assert_eq!(detail.rating, 4);
    assert_eq!(detail.label.as_deref(), Some("green"));
    assert_eq!(detail.flag, "pick");
    assert!(detail.keywords.iter().any(|keyword| keyword == "Paris"));
    let Json(keywords) = server.library_list_keywords().unwrap();
    assert!(
        keywords
            .keywords
            .iter()
            .any(|keyword| keyword.name == "Places")
    );

    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 4);
    assert!(audit.entries.iter().all(|entry| entry.outcome == "success"));
    assert_eq!(audit.entries[0].tool, "library_add_tags");
    assert_eq!(audit.entries[0].target_ids, targets);
    assert!(
        audit.entries[0]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("Places/Paris"))
    );
    assert!(
        audit.entries[1]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("flag=pick"))
    );
    assert!(
        audit.entries[2]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("label=green"))
    );
    assert!(
        audit.entries[3]
            .detail
            .as_deref()
            .is_some_and(|detail| detail.contains("rating=4"))
    );
}

#[test]
fn smart_folder_client_errors_are_rejected_not_internal() {
    let (server, _) = test_server(&[]);
    let Json(smart) = server
        .library_create_folder(Parameters(CreateFolderRequest {
            name: "Smart".into(),
            parent_id: None,
            rule: Some(serde_json::json!({
                "place": "AllPhotos",
                "filter": {"min_rating": 4}
            })),
        }))
        .unwrap();
    let child = server.library_create_folder(Parameters(CreateFolderRequest {
        name: "Child".into(),
        parent_id: Some(smart.folder.id),
        rule: None,
    }));
    let nested = server.library_create_folder(Parameters(CreateFolderRequest {
        name: "Nested".into(),
        parent_id: None,
        rule: Some(serde_json::json!({
            "place": {"Folder": smart.folder.id},
            "filter": {}
        })),
    }));
    for result in [child, nested] {
        match result {
            Err(error) => assert_eq!(error.code, rmcp::model::ErrorCode::INVALID_PARAMS),
            Ok(_) => panic!("invalid smart-folder nesting must fail"),
        }
    }
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 3);
    assert!(
        audit.entries[..2]
            .iter()
            .all(|entry| entry.outcome == "rejected")
    );
}

#[test]
fn smart_rule_unknown_nested_fields_are_rejected() {
    let (server, _) = test_server(&[]);
    let result = server.library_create_folder(Parameters(CreateFolderRequest {
        name: "Typo".into(),
        parent_id: None,
        rule: Some(serde_json::json!({
            "place": "AllPhotos",
            "filter": {"min_ratin": 4}
        })),
    }));
    assert!(result.is_err());
    let Json(folders) = server.library_list_folders().unwrap();
    assert!(folders.folders.is_empty());
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 1);
    assert_eq!(audit.entries[0].outcome, "rejected");
}

#[test]
fn create_folder_returns_actual_folder_and_rejects_nested_smart_rules() {
    let (server, _) = test_server(&[]);
    let Json(created) = server
        .library_create_folder(Parameters(CreateFolderRequest {
            name: "Trips".into(),
            parent_id: None,
            rule: None,
        }))
        .unwrap();
    assert_eq!(created.folder.name, "Trips");
    assert!(!created.folder.is_smart);
    let result = server.library_create_folder(Parameters(CreateFolderRequest {
        name: "Smart".into(),
        parent_id: Some(created.folder.id),
        rule: Some(serde_json::json!({
            "place": "AllPhotos",
            "filter": {"min_rating": 4}
        })),
    }));
    assert!(result.is_err());
    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 2);
    assert!(audit.entries.iter().any(|entry| {
        entry.outcome == "success"
            && entry.detail.as_deref().is_some_and(|detail| {
                detail.contains(&format!("id={}", created.folder.id)) && detail.contains("Trips")
            })
    }));
}

#[test]
fn custom_metadata_tools_round_trip_and_audit_partial_failures() {
    let (server, ids) = test_server(&["a.jpg"]);
    let image_id = ids[0];
    let definition = {
        let state = server.lock_state().unwrap();
        state
            .catalog
            .create_custom_field(&CustomFieldDefinition::new("Client", "com.example"))
            .unwrap()
    };
    let Json(listed) = server.library_list_custom_fields().unwrap();
    assert_eq!(listed.fields.len(), 1);
    assert_eq!(listed.fields[0].id, definition.id.to_string());

    let missing = CustomFieldId::new();
    let Json(response) = server
        .library_set_custom_metadata(Parameters(SetCustomMetadataRequest {
            id: image_id.to_string(),
            values: vec![
                CustomMetadataUpdate {
                    field_id: definition.id.to_string(),
                    value: Value::String("Acme".into()),
                },
                CustomMetadataUpdate {
                    field_id: missing.to_string(),
                    value: Value::String("rejected".into()),
                },
            ],
        }))
        .unwrap();
    assert_eq!(response.changes.len(), 1);
    assert_eq!(response.changes[0].after.as_deref(), Some("Acme"));
    assert_eq!(response.failures.len(), 1);
    assert_eq!(response.failures[0].kind, "field_not_found");
    {
        let state = server.lock_state().unwrap();
        let audit = state.catalog.list_audit(1).unwrap();
        assert_eq!(audit[0].outcome, AuditOutcome::Partial);
        assert!(
            !audit[0]
                .detail
                .as_deref()
                .unwrap_or_default()
                .contains("Acme")
        );
    }

    // The search uses the new value at once.
    {
        let state = server.lock_state().unwrap();
        let filter = PhotoFilter {
            text: "acme".into(),
            ..PhotoFilter::default()
        };
        assert_eq!(state.library.photos(Place::AllPhotos, &filter), [image_id]);
    }

    let Json(noop) = server
        .library_set_custom_metadata(Parameters(SetCustomMetadataRequest {
            id: image_id.to_string(),
            values: vec![
                CustomMetadataUpdate {
                    field_id: definition.id.to_string(),
                    value: Value::String("Acme".into()),
                },
                CustomMetadataUpdate {
                    field_id: CustomFieldId::new().to_string(),
                    value: Value::String("rejected".into()),
                },
            ],
        }))
        .unwrap();
    assert!(noop.changes.is_empty());
    assert_eq!(noop.failures.len(), 1);
    {
        let state = server.lock_state().unwrap();
        let audit = state.catalog.list_audit(1).unwrap();
        assert_eq!(audit[0].outcome, AuditOutcome::Partial);
        assert!(
            audit[0]
                .detail
                .as_deref()
                .unwrap_or_default()
                .contains("accepted=1 changed=0 failed=1")
        );
    }

    let Json(values) = server
        .library_get_custom_metadata(Parameters(GetImageRequest {
            id: image_id.to_string(),
        }))
        .unwrap();
    assert_eq!(values.fields.len(), 1);
    assert_eq!(values.fields[0].value.as_deref(), Some("Acme"));
    let Json(detail) = server
        .library_get_image(Parameters(GetImageRequest {
            id: image_id.to_string(),
        }))
        .unwrap();
    assert_eq!(detail.custom_metadata.len(), 1);

    let Json(cleared) = server
        .library_set_custom_metadata(Parameters(SetCustomMetadataRequest {
            id: image_id.to_string(),
            values: vec![CustomMetadataUpdate {
                field_id: definition.id.to_string(),
                value: Value::Null,
            }],
        }))
        .unwrap();
    assert_eq!(cleared.changes[0].after, None);
    let Json(values) = server
        .library_get_custom_metadata(Parameters(GetImageRequest {
            id: image_id.to_string(),
        }))
        .unwrap();
    assert_eq!(values.fields[0].value, None);

    assert!(
        server
            .library_set_custom_metadata(Parameters(SetCustomMetadataRequest {
                id: image_id.to_string(),
                values: vec![CustomMetadataUpdate {
                    field_id: definition.id.to_string(),
                    value: Value::from(42),
                }],
            }))
            .is_err()
    );
}
