//! AI features: noise removal, masks, and keywords from a provider.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use lumenark_catalog::AuditOutcome;
use lumenark_core::{Adjustments, AiSharpening, LayerId, LayerType, MaskShape};
use lumenark_services::{DevelopCommand, apply_develop_command_detailed};
use tokio_util::sync::CancellationToken;

use super::*;
use crate::dto::{
    AiDenoiseRequest, AiEnlargeRequest, AiSharpenRequest, AutoTagRequest, AutoTagResponse,
    MaskLayer, MaskPeopleRequest, MaskSkyRequest, MaskSubjectRequest,
};
use crate::tools::develop::merge_adjustments;

fn graph(server: &LumenarkMcp, id: ImageId) -> EditGraph {
    let state = server.lock_state().unwrap();
    state.catalog.get_image(id).unwrap().1
}

fn denoise(server: &LumenarkMcp, ids: &[ImageId], amount: Option<f32>) -> Result<usize, ErrorData> {
    let ids = string_ids(ids);
    let response = server.ai_denoise(Parameters(AiDenoiseRequest { ids, amount }))?;
    Ok(response.0.results.iter().filter(|r| r.changed).count())
}

#[test]
fn noise_removal_is_an_edit() {
    let (server, ids) = test_server(&["a.jpg", "b.jpg"]);
    assert_eq!(denoise(&server, &ids, None).unwrap(), 2);
    assert_eq!(graph(&server, ids[0]).ai_denoise.unwrap().amount, 85.0);
    assert_eq!(denoise(&server, &ids, Some(85.0)).unwrap(), 0);
    assert_eq!(denoise(&server, &ids[..1], Some(0.0)).unwrap(), 1);
    assert!(graph(&server, ids[0]).ai_denoise.is_none());
    for amount in [-1.0, 101.0, f32::NAN] {
        assert!(denoise(&server, &ids, Some(amount)).is_err());
    }
    assert!(denoise(&server, &[ImageId::new()], None).is_err());
}

#[test]
fn sharpening_is_an_edit_of_the_photo_or_of_a_layer() {
    let (server, ids) = test_server(&["a.jpg", "b.jpg"]);
    let sharpen = |ids: &[ImageId], amount, layer: Option<LayerId>| {
        let response = server.ai_sharpen(Parameters(AiSharpenRequest {
            ids: string_ids(ids),
            amount,
            layer_id: layer.map(|layer| layer.0.to_string()),
        }))?;
        Ok::<_, ErrorData>(response.0.results.iter().filter(|r| r.changed).count())
    };
    let amount = |adjustments: &Adjustments| adjustments.sharpening.ai.map(|ai| ai.amount);
    assert_eq!(sharpen(&ids, None, None).unwrap(), 2);
    let default = AiSharpening::DEFAULT_AMOUNT;
    assert_eq!(amount(&graph(&server, ids[0]).base), Some(default));
    assert_eq!(sharpen(&ids, Some(default), None).unwrap(), 0);
    assert_eq!(sharpen(&ids[..1], Some(0.0), None).unwrap(), 1);
    assert_eq!(amount(&graph(&server, ids[0]).base), None);

    let id = {
        let state = server.lock_state().unwrap();
        let command = DevelopCommand::AddLayer(Box::default());
        let outcome = apply_develop_command_detailed(&state.catalog, ids[0], command);
        outcome.unwrap().layer_id.unwrap()
    };
    assert_eq!(sharpen(&ids[..1], Some(40.0), Some(id)).unwrap(), 1);
    let changed = graph(&server, ids[0]);
    assert_eq!(amount(&changed.base), None);
    let LayerType::Adjustments(adjustments) = &changed.layers[0].layer_type else {
        panic!("another layer");
    };
    assert_eq!(amount(adjustments), Some(40.0));
    // The layer belongs to one photo.
    assert!(sharpen(&ids, None, Some(id)).is_err());
    assert_eq!(sharpen(&ids[1..], None, Some(id)).unwrap(), 0);

    // The tools for layers can change it as well.
    let patch = serde_json::json!({ "sharpening": { "ai": { "amount": 70.0 } } });
    let merged = merge_adjustments(&Adjustments::default(), &patch).unwrap();
    assert_eq!(amount(&merged), Some(70.0));
    for amount in [-1.0, 101.0, f32::NAN] {
        assert!(sharpen(&ids, Some(amount), None).is_err());
    }
}

#[test]
fn enlargement_is_an_edit() {
    let (server, ids) = test_server(&["a.jpg", "b.jpg"]);
    let enlarge = |ids: &[ImageId], times| {
        let ids = string_ids(ids);
        let response = server.ai_enlarge(Parameters(AiEnlargeRequest { ids, times }))?;
        Ok::<_, ErrorData>(response.0.results.iter().filter(|r| r.changed).count())
    };
    let times = || graph(&server, ids[0]).enlargement.map(|edit| edit.times);
    assert_eq!(enlarge(&ids, None).unwrap(), 2);
    assert_eq!(times(), Some(2));
    assert_eq!(enlarge(&ids[..1], Some(4)).unwrap(), 1);
    assert_eq!(times(), Some(4));
    assert_eq!(enlarge(&ids[..1], Some(1)).unwrap(), 1);
    assert_eq!(times(), None);
    for times in [0, 5] {
        assert!(enlarge(&ids, Some(times)).is_err());
    }
}

fn subject(id: ImageId, area: [[f32; 2]; 2]) -> Parameters<MaskSubjectRequest> {
    let adjustments = serde_json::json!({"light": {"exposure": 0.5}});
    Parameters(MaskSubjectRequest {
        id: id.to_string(),
        area,
        layer: MaskLayer {
            adjustments: Some(adjustments),
            ..Default::default()
        },
    })
}

#[tokio::test]
async fn a_subject_becomes_a_layer() {
    let (dir, server, ids, _) = real_server(false, true);
    let area = [[0.1, 0.1], [0.5, 0.9]];
    // Nothing stands out in a photo with one color, and the file of the other one changed.
    let error = expect_error(server.ai_mask_subject(subject(ids[0], area)).await);
    assert_eq!(error.data.unwrap()["kind"], "nothing_found");
    let error = expect_error(server.ai_mask_subject(subject(ids[1], area)).await);
    assert_eq!(error.data.unwrap()["kind"], "source_changed");
    assert!(
        server
            .ai_mask_subject(subject(ids[0], [[0.5; 2]; 2]))
            .await
            .is_err()
    );

    let picture = RgbaImage::from_fn(1000, 500, |x, y| {
        let is_subject = (200..400).contains(&x) && (100..400).contains(&y);
        Rgba(if is_subject {
            [220, 30, 30, 255]
        } else {
            [120, 120, 120, 255]
        })
    });
    let path = dir.path().join("c.png");
    picture.save(&path).unwrap();
    let hash = compute_file_hash(&path).unwrap();
    let image = ImageRef::new(path, 1000, 500, ImageFormat::Png, hash);
    {
        let mut state = server.lock_state().unwrap();
        state.catalog.insert_image(&image).unwrap();
        state.library = lumenark_services::Library::load(&state.catalog).unwrap();
    }
    let request = subject(image.id, area);
    let Json(response) = server.ai_mask_subject(request).await.unwrap();
    let layer = &graph(&server, image.id).layers[0];
    assert_eq!(layer.id.0.to_string(), response.layer_id);
    assert_eq!(layer.name, "Subject");
    let lumenark_core::LayerType::Adjustments(adjustments) = &layer.layer_type else {
        panic!("not an adjustment layer");
    };
    assert_eq!(adjustments, &lumenark_core::Adjustments::with_exposure(0.5));
    let shape = &layer.mask.as_ref().unwrap().components[0].shape;
    assert!(matches!(shape, MaskShape::Subject { .. }));
}

#[tokio::test]
async fn sky_and_people_need_to_be_there() {
    let (_dir, server, ids, _) = real_server(false, false);
    let before = graph(&server, ids[0]);
    let id = ids[0].to_string();
    let people = |parts: &[&str]| {
        let parts = parts.iter().map(ToString::to_string).collect();
        Parameters(MaskPeopleRequest {
            id: id.clone(),
            parts,
            layer: MaskLayer::default(),
        })
    };
    let error = expect_error(server.ai_mask_people(people(&["eyes"])).await);
    assert_eq!(error.data.unwrap()["kind"], "nothing_found");
    assert!(server.ai_mask_people(people(&["wings"])).await.is_err());
    assert!(server.ai_mask_people(people(&[])).await.is_err());
    assert_eq!(graph(&server, ids[0]), before);
}

#[tokio::test]
async fn read_only_mode_refuses_ai_edits_at_once() {
    let (_dir, server, ids, _) = real_server(true, false);
    let request = Parameters(MaskSkyRequest {
        id: ids[0].to_string(),
        layer: MaskLayer::default(),
    });
    let error = expect_error(server.ai_mask_sky(request).await);
    assert!(error.message.contains("read-only"));
    assert!(denoise(&server, &ids, None).is_err());
    let state = server.lock_state().unwrap();
    let audits = state.catalog.list_audit(10).unwrap();
    assert_eq!(audits.len(), 2);
    assert!(audits.iter().all(|a| a.outcome == AuditOutcome::Rejected));
}

/// Answers like Ollama with these keywords, and counts the requests. Without keywords, it fails.
fn ollama(keywords: Option<&'static str>) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let count = Arc::new(AtomicUsize::new(0));
    let counted = Arc::clone(&count);
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let mut stream = stream.unwrap();
            let mut request = Vec::new();
            let mut part = [0; 65536];
            loop {
                let length = stream.read(&mut part).unwrap();
                request.extend_from_slice(&part[..length]);
                let text = String::from_utf8_lossy(&request).to_lowercase();
                let body = text.find("\r\n\r\n").map(|at| text.len() - at - 4);
                let wanted = text
                    .split("content-length: ")
                    .nth(1)
                    .and_then(|rest| rest.split("\r\n").next()?.parse::<usize>().ok());
                if length == 0 || body.is_some_and(|body| body >= wanted.unwrap_or(0)) {
                    break;
                }
            }
            counted.fetch_add(1, Ordering::Relaxed);
            let (code, body) = match keywords {
                Some(text) => (
                    "200 OK",
                    serde_json::json!({
                        "response": text,
                        "message": {"role": "assistant", "content": text},
                        "done": true,
                    })
                    .to_string(),
                ),
                None => ("500 Error", "{}".to_string()),
            };
            let length = body.len();
            let _ = write!(
                stream,
                "HTTP/1.1 {code}\r\nContent-Type: application/json\r\nContent-Length: {length}\r\nConnection: close\r\n\r\n{body}"
            );
        }
    });
    (address, count)
}

/// Let the server use Ollama at this address.
fn choose(server: &mut LumenarkMcp, dir: &std::path::Path, address: &str) {
    let path = dir.join("settings.json");
    let settings = serde_json::json!({"ai": {
        "routing": {"auto_tagging": "ollama-local"},
        "providers": {"ollama-local": {"endpoint": address}},
    }});
    std::fs::write(&path, settings.to_string()).unwrap();
    server.options.app_settings_path = Some(path);
}

async fn tag(
    server: &LumenarkMcp,
    ids: &[ImageId],
    apply: bool,
) -> Result<AutoTagResponse, ErrorData> {
    let request = AutoTagRequest {
        ids: string_ids(ids),
        apply: Some(apply),
    };
    let result = server.ai_auto_tag(Parameters(request), CancellationToken::new());
    result.await.map(|response| response.0)
}

fn keyword_names(server: &LumenarkMcp) -> Vec<String> {
    let state = server.lock_state().unwrap();
    let names = state.library.keywords().iter().map(|k| k.name.clone());
    names.collect()
}

#[tokio::test]
async fn keywords_come_from_the_provider_of_the_user() {
    let (dir, mut server, ids, _) = real_server(false, false);
    let error = expect_error(tag(&server, &ids, false).await);
    assert!(error.message.contains("not chosen a provider"));

    let (address, count) = ollama(Some("sea, beach"));
    choose(&mut server, dir.path(), &address);
    let found = tag(&server, &ids, false).await.unwrap();
    assert!(found.server.is_none());
    assert_eq!(found.results[1].keywords, ["sea", "beach"]);
    assert!(
        found
            .results
            .iter()
            .all(|r| !r.applied && r.error.is_none())
    );
    assert_eq!(count.load(Ordering::Relaxed), 2);
    assert!(keyword_names(&server).is_empty());

    let found = tag(&server, &ids[..1], true).await.unwrap();
    assert!(found.results[0].applied);
    let mut names = keyword_names(&server);
    names.sort();
    assert_eq!(names, ["beach", "sea"]);
    let state = server.lock_state().unwrap();
    let last = &state.catalog.list_audit(1).unwrap()[0];
    assert_eq!(last.tool, "ai_keywords_added");
    assert_eq!(last.target_ids, [ids[0].to_string()]);
}

#[tokio::test]
async fn photos_only_leave_the_computer_if_the_user_allows_it_for_assistants() {
    let (dir, mut server, ids, _) = real_server(false, false);
    choose(&mut server, dir.path(), "studio.invalid:11434");
    let path = dir.path().join("settings.json");
    let mut settings: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    // The permission for the user's own requests is not enough.
    settings["ai"]["allowed_servers"] =
        serde_json::json!({"ollama-local": "http://studio.invalid:11434"});
    std::fs::write(&path, settings.to_string()).unwrap();
    let error = expect_error(tag(&server, &ids, false).await);
    assert!(error.message.contains("not allowed"), "{}", error.message);
    assert!(error.message.contains("studio.invalid"));
    let state = server.lock_state().unwrap();
    let last = &state.catalog.list_audit(1).unwrap()[0];
    assert_eq!(last.outcome, AuditOutcome::Rejected);
}

#[tokio::test]
async fn failing_and_canceled_requests_change_nothing() {
    let (dir, mut server, ids, _) = real_server(false, false);
    let (address, count) = ollama(None);
    choose(&mut server, dir.path(), &address);
    let found = tag(&server, &ids, true).await.unwrap();
    assert!(
        found
            .results
            .iter()
            .all(|r| r.error.is_some() && !r.applied)
    );
    let asked = count.load(Ordering::Relaxed);
    assert!(asked >= 1);

    let canceled = CancellationToken::new();
    canceled.cancel();
    let request = AutoTagRequest {
        ids: string_ids(&ids),
        apply: Some(true),
    };
    let result = server.ai_auto_tag(Parameters(request), canceled).await;
    assert!(result.unwrap().0.results.iter().all(|r| r.error.is_some()));
    assert_eq!(count.load(Ordering::Relaxed), asked);
    assert!(keyword_names(&server).is_empty());

    let too_many: Vec<_> = (0..21).map(|_| ImageId::new()).collect();
    assert!(tag(&server, &too_many, false).await.is_err());
}
