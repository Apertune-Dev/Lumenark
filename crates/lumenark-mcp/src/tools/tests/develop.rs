//! Editing and presets.

use lumenark_core::{Adjustments, EditGraph, ImageFormat, ImageId, ImageRef};
use lumenark_services::{DevelopPreset, PresetStore};
use rmcp::handler::server::wrapper::{Json, Parameters};

use crate::dto::{
    ApplyPresetRequest, AuditListRequest, CreateLayerRequest, GetImageRequest, SetLayerParamRequest,
};
use crate::server::LumenarkMcp;
use crate::settings::McpOptions;
use crate::tools::develop::{merge_adjustments, parse_adjustments};

#[test]
fn adjustment_patch_preserves_unspecified_values() {
    let mut current = Adjustments::default();
    current.light.exposure = 1.0;
    current.light.contrast = 20.0;
    let merged =
        merge_adjustments(&current, &serde_json::json!({"light": {"exposure": 2.0}})).unwrap();
    assert_eq!(merged.light.exposure, 2.0);
    assert_eq!(merged.light.contrast, 20.0);

    let lights = serde_json::json!({"curves": {"blue": {"regions": {"lights": 30.0}}}});
    let merged = merge_adjustments(&current, &lights).unwrap();
    let mut expected = current.clone();
    expected.curves.blue.regions.lights = 30.0;
    assert_eq!(merged, expected);
}

#[test]
fn adjustment_json_rejects_unknown_keys() {
    let current = Adjustments::default();
    let result = merge_adjustments(&current, &serde_json::json!({"light": {"contrst": 15.0}}));
    assert!(result.is_err());
    let mut full = serde_json::to_value(Adjustments::default()).unwrap();
    full["light"]
        .as_object_mut()
        .unwrap()
        .insert("contrst".into(), serde_json::json!(15.0));
    assert!(parse_adjustments(full).is_err());
}

#[test]
fn strict_headless_preset_loading_rejects_nested_unknown_fields() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("presets.json");
    let mut source = EditGraph::new(ImageId::new());
    source.base.light.exposure = 1.0;
    let preset = DevelopPreset::from_graph("Portrait".into(), &source).unwrap();
    let mut value = serde_json::to_value(vec![preset]).unwrap();
    value[0]["adjustments"]["light"]
        .as_object_mut()
        .unwrap()
        .insert("contrst".into(), serde_json::json!(10.0));
    std::fs::write(&path, serde_json::to_string(&value).unwrap()).unwrap();
    let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
    let result = LumenarkMcp::with_options(
        catalog,
        McpOptions {
            develop_presets_path: Some(path),
            ..McpOptions::default()
        },
    );
    assert!(result.is_err());
}

#[test]
fn develop_presets_and_layers_use_history() {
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
    let target = id.to_string();
    let Json(applied) = server
        .develop_apply_preset(Parameters(ApplyPresetRequest {
            ids: vec![target.clone()],
            preset: "Portrait".into(),
        }))
        .unwrap();
    assert!(applied.results[0].changed);
    let Json(graph) = server
        .develop_get_edit_graph(Parameters(GetImageRequest { id: target.clone() }))
        .unwrap();
    assert_eq!(
        graph.graph["base"]["light"]["exposure"],
        serde_json::json!(1.5)
    );

    let adjustments = serde_json::to_value(Adjustments::with_exposure(0.5)).unwrap();
    let Json(created) = server
        .develop_create_layer(Parameters(CreateLayerRequest {
            id: target.clone(),
            name: "Local contrast".into(),
            adjustments: Some(adjustments),
            mask: None,
            enabled: None,
            opacity: Some(0.8),
            blend_mode: None,
        }))
        .unwrap();
    assert!(created.changed);
    let Json(changed) = server
        .develop_set_layer_param(Parameters(SetLayerParamRequest {
            id: target.clone(),
            layer_id: created.layer_id.clone(),
            parameter: "adjustments".into(),
            value: serde_json::json!({"light": {"contrast": 15.0}}),
        }))
        .unwrap();
    assert!(changed.changed);
    let Json(graph) = server
        .develop_get_edit_graph(Parameters(GetImageRequest { id: target.clone() }))
        .unwrap();
    assert!((graph.graph["layers"][0]["opacity"].as_f64().unwrap() - 0.8).abs() < 0.0001);
    assert_eq!(
        graph.graph["layers"][0]["layer_type"]["light"]["contrast"],
        serde_json::json!(15.0)
    );
    let state = server.lock_state().unwrap();
    let (_, graph) = state.catalog.get_image(id).unwrap();
    assert_eq!(state.catalog.list_history(id).unwrap().len(), 4);
    assert_eq!(graph.layers.len(), 1);
    drop(state);

    let Json(audit) = server
        .mcp_audit_list(Parameters(AuditListRequest { limit: Some(10) }))
        .unwrap();
    assert_eq!(audit.entries.len(), 3);
    assert!(audit.entries.iter().any(|entry| {
        entry.tool == "develop_apply_preset"
            && entry.detail.as_deref().is_some_and(|detail| {
                detail.contains("Portrait")
                    && detail.contains("requested=1")
                    && detail.contains("changed=1")
            })
    }));
    assert!(audit.entries.iter().any(|entry| {
        entry.tool == "develop_create_layer"
            && entry.detail.as_deref().is_some_and(|detail| {
                detail.contains(&created.layer_id) && detail.contains("Local contrast")
            })
    }));
    assert!(audit.entries.iter().any(|entry| {
        entry.tool == "develop_set_layer_param"
            && entry.detail.as_deref().is_some_and(|detail| {
                detail.contains("parameter=adjustments") && detail.contains("contrast")
            })
    }));
}
