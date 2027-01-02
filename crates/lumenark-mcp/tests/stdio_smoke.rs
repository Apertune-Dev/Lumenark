//! End-to-end smoke test: spawn the `lumenark-mcp` binary and speak MCP over
//! its stdio, the way a real client (e.g. an AI agent) would.

#![allow(clippy::unwrap_used)] // clippy.toml only exempts #[test] functions

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

use base64::{Engine as _, engine::general_purpose::STANDARD};
use image::{Rgba, RgbaImage};
use lumenark_catalog::CatalogError;
use lumenark_core::{CameraInfo, EditGraph, ImageFormat, ImageId, ImageRef, compute_file_hash};
use lumenark_services::{DevelopPreset, Library, PresetStore, ServiceError, read_edits};
use serde_json::{Value, json};

/// Create a file-based catalog with two photos and one folder. Returns one image ID.
fn create_catalog(path: &std::path::Path) -> String {
    let catalog = lumenark_catalog::Catalog::create(path).unwrap();
    let mut first_id = None;
    for name in ["a.jpg", "b.jpg"] {
        let image = ImageRef::new(
            format!("/photos/{name}").into(),
            60,
            40,
            ImageFormat::Jpeg,
            String::new(),
        );
        if first_id.is_none() {
            first_id = Some(image.id.to_string());
        }
        catalog.insert_image(&image).unwrap();
    }
    catalog.create_folder(None, "Trips").unwrap();
    first_id.unwrap()
}

fn server_command(catalog: &std::path::Path, config: &std::path::Path) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_lumenark-mcp"));
    command
        .arg("--catalog")
        .arg(catalog)
        .arg("--settings")
        .arg(config.join("mcp-settings.json"))
        .arg("--develop-presets")
        .arg(config.join("presets.json"))
        .arg("--export-presets")
        .arg(config.join("export-presets.json"));
    command
}

struct McpChild {
    child: Child,
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
}

impl McpChild {
    fn spawn(catalog: &std::path::Path, config: &std::path::Path) -> Self {
        Self::spawn_with_read_only(catalog, config, false)
    }

    fn spawn_with_read_only(
        catalog: &std::path::Path,
        config: &std::path::Path,
        read_only: bool,
    ) -> Self {
        let mut command = server_command(catalog, config);
        if read_only {
            command.arg("--read-only");
        }
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn lumenark-mcp");
        let stdin = child.stdin.take().unwrap();
        let stdout = BufReader::new(child.stdout.take().unwrap());
        Self {
            child,
            stdin,
            stdout,
        }
    }

    fn send(&mut self, message: &str) {
        writeln!(self.stdin, "{message}").unwrap();
        self.stdin.flush().unwrap();
    }

    /// Read one JSON-RPC response line.
    fn read_response(&mut self) -> String {
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        line
    }

    fn request_value(&mut self, id: Value, method: &str, params: Value) -> String {
        self.send(
            &json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string(),
        );
        self.read_response()
    }

    fn request(&mut self, id: i64, method: &str, params: Value) -> String {
        let response = self.request_value(json!(id), method, params);
        assert!(
            response.contains(&format!("\"id\":{id}")),
            "{method} response: {response}"
        );
        response
    }

    fn call(&mut self, id: i64, tool: &str, arguments: Value) -> String {
        self.request(
            id,
            "tools/call",
            json!({"name": tool, "arguments": arguments}),
        )
    }
}

fn error_code(response: &str) -> i64 {
    let value: Value = serde_json::from_str(response).unwrap();
    value
        .pointer("/error/code")
        .and_then(Value::as_i64)
        .unwrap_or_else(|| panic!("expected JSON-RPC error: {response}"))
}

fn tool_error_text(response: &str) -> String {
    let value: Value = serde_json::from_str(response).unwrap();
    assert_eq!(
        value.pointer("/result/isError"),
        Some(&Value::Bool(true)),
        "{response}"
    );
    value
        .pointer("/result/content/0/text")
        .and_then(Value::as_str)
        .unwrap_or_else(|| panic!("expected tool error text: {response}"))
        .to_string()
}

fn audit_entries(response: &str) -> Vec<Value> {
    let value: Value = serde_json::from_str(response).unwrap();
    value
        .pointer("/result/structuredContent/entries")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_else(|| panic!("expected structured audit entries: {response}"))
}

#[test]
fn test_stdio_phase2_tools_resources_prompts_and_audit() {
    let dir = tempfile::tempdir().unwrap();
    let catalog_path = dir.path().join("test.lumcat");
    let image_id = create_catalog(&catalog_path);
    let mut mcp = McpChild::spawn(&catalog_path, dir.path());

    mcp.send(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"smoke","version":"0.1"}}}"#,
    );
    let init = mcp.read_response();
    assert!(init.contains("\"id\":1"), "initialize response: {init}");
    assert!(
        init.contains("lumenark-mcp"),
        "server should identify as lumenark-mcp: {init}"
    );
    mcp.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);

    let tools = mcp.request(2, "tools/list", json!({}));
    for name in [
        "library_search",
        "library_get_image",
        "library_list_custom_fields",
        "library_get_custom_metadata",
        "library_set_custom_metadata",
        "library_list_folders",
        "library_list_keywords",
        "library_create_folder",
        "library_add_tags",
        "library_set_rating",
        "library_set_label",
        "library_flag",
        "develop_get_edit_graph",
        "develop_apply_preset",
        "develop_create_layer",
        "develop_set_layer_param",
        "develop_export_render",
        "ai_denoise",
        "ai_enlarge",
        "ai_sharpen",
        "ai_mask_sky",
        "ai_mask_subject",
        "ai_mask_people",
        "ai_auto_tag",
        "import_folder",
        "import_stop",
        "import_status",
        "mcp_audit_list",
        "settings_list",
        "settings_get",
        "settings_set",
    ] {
        assert!(
            tools.contains(name),
            "tools/list must include {name}: {tools}"
        );
    }
    for unavailable in ["export_images", "ai_cull"] {
        assert!(
            !tools.contains(unavailable),
            "follow-up tool must not be a placeholder: {unavailable}"
        );
    }

    let resources = mcp.request(3, "resources/list", json!({}));
    assert!(resources.contains("lumenark://catalog/schema"));
    assert!(resources.contains("lumenark://presets"));
    let templates = mcp.request(4, "resources/templates/list", json!({}));
    assert!(templates.contains("lumenark://image/{id}/edit-graph"));
    assert!(templates.contains("lumenark://image/{id}/thumbnail"));
    assert!(templates.contains("image/jpeg"));
    let prompts = mcp.request(5, "prompts/list", json!({}));
    for name in ["cull-shoot", "export-web-gallery", "batch-retouch"] {
        assert!(prompts.contains(name), "missing prompt {name}: {prompts}");
    }

    let rating = mcp.call(
        6,
        "library_set_rating",
        json!({"ids": [image_id], "rating": 4}),
    );
    assert!(rating.contains("affected"), "rating result: {rating}");
    let detail = mcp.call(7, "library_get_image", json!({"id": image_id}));
    assert!(detail.contains("\"rating\":4"), "image result: {detail}");
    let audit = mcp.call(8, "mcp_audit_list", json!({"limit": 5}));
    assert!(
        audit.contains("library_set_rating"),
        "audit result: {audit}"
    );
    assert!(audit.contains("success"), "audit outcome: {audit}");

    let schema = mcp.request(
        9,
        "resources/read",
        json!({"uri": "lumenark://catalog/schema"}),
    );
    assert!(schema.contains("audit_log"), "schema resource: {schema}");
    let graph = mcp.request(
        10,
        "resources/read",
        json!({"uri": format!("lumenark://image/{image_id}/edit-graph")}),
    );
    assert!(graph.contains(&image_id), "graph resource: {graph}");
    let prompt = mcp.request(
        11,
        "prompts/get",
        json!({
            "name": "batch-retouch",
            "arguments": {"image_ids": image_id, "preset": "Portrait"}
        }),
    );
    assert!(
        prompt.contains("develop_apply_preset"),
        "prompt result: {prompt}"
    );
    let settings = mcp.call(12, "settings_get", json!({"key": "read_only"}));
    assert!(
        settings.contains("read_only"),
        "settings result: {settings}"
    );

    check_negative_contracts(&mut mcp, &image_id);

    // Closing stdin ends the session cleanly.
    drop(mcp.stdin);
    let status = mcp.child.wait().unwrap();
    assert!(
        status.success(),
        "server should exit cleanly on stdin close"
    );
}

fn check_negative_contracts(mcp: &mut McpChild, image_id: &str) {
    // DTO decoding failures happen before the handler and are deliberately
    // outside the handler-level audit guarantee.
    let malformed = mcp.call(
        13,
        "library_set_rating",
        json!({"ids": [image_id], "rating": 5, "unknown": true}),
    );
    assert!(
        tool_error_text(&malformed).contains("unknown field"),
        "{malformed}"
    );
    let audit = mcp.call(14, "mcp_audit_list", json!({"limit": 20}));
    assert_eq!(audit_entries(&audit).len(), 1, "{audit}");

    let missing = mcp.request(
        15,
        "resources/read",
        json!({"uri": "lumenark://image/00000000-0000-0000-0000-000000000000/edit-graph"}),
    );
    assert_eq!(error_code(&missing), -32002, "{missing}");
    let malformed_id = mcp.request(
        16,
        "resources/read",
        json!({"uri": "lumenark://image/not-a-uuid/edit-graph"}),
    );
    assert_eq!(error_code(&malformed_id), -32602, "{malformed_id}");
    let missing_argument = mcp.request(
        17,
        "prompts/get",
        json!({
            "name": "batch-retouch",
            "arguments": {"image_ids": "", "preset": "Portrait"}
        }),
    );
    assert_eq!(error_code(&missing_argument), -32602, "{missing_argument}");
    let non_string_argument = mcp.request(
        18,
        "prompts/get",
        json!({
            "name": "batch-retouch",
            "arguments": {"image_ids": image_id, "preset": 42}
        }),
    );
    assert_eq!(
        error_code(&non_string_argument),
        -32602,
        "{non_string_argument}"
    );

    // This valid DTO reaches the handler and therefore is audited as rejected.
    let operator_only = mcp.call(
        19,
        "settings_set",
        json!({"key": "audit_limit", "value": 1}),
    );
    assert_eq!(error_code(&operator_only), -32602, "{operator_only}");
    let audit = mcp.call(20, "mcp_audit_list", json!({"limit": 20}));
    let entries = audit_entries(&audit);
    assert_eq!(entries.len(), 2, "{audit}");
    assert_eq!(entries[0]["tool"], "settings_set");
    assert_eq!(entries[0]["outcome"], "rejected");
}

fn assert_native_payload(
    response: &str,
    pointer: &str,
    data_field: &str,
    mime: &str,
    expected_format: image::ImageFormat,
    expected_dimensions: (u32, u32),
) {
    let value: Value = serde_json::from_str(response).unwrap();
    let content = value
        .pointer(pointer)
        .unwrap_or_else(|| panic!("missing native content at {pointer}: {response}"));
    assert_eq!(content["mimeType"], serde_json::json!(mime));
    assert!(content.get("text").is_none(), "{response}");
    let encoded = content[data_field]
        .as_str()
        .unwrap_or_else(|| panic!("missing {data_field}: {response}"));
    assert!(!encoded.starts_with("data:"), "{response}");
    let bytes = STANDARD.decode(encoded).unwrap();
    assert_eq!(STANDARD.encode(&bytes), encoded);
    assert_eq!(image::guess_format(&bytes).unwrap(), expected_format);
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!(
        (decoded.width(), decoded.height()),
        expected_dimensions,
        "{response}"
    );
}

fn assert_error_kind(response: &str, expected_code: i64, expected_kind: &str) {
    assert_eq!(error_code(response), expected_code, "{response}");
    let value: Value = serde_json::from_str(response).unwrap();
    assert_eq!(
        value.pointer("/error/data/kind"),
        Some(&serde_json::json!(expected_kind)),
        "{response}"
    );
    let message = value
        .pointer("/error/message")
        .and_then(Value::as_str)
        .unwrap();
    assert!(message.chars().count() <= 1024, "{response}");
}

fn assert_oversized_frame(response: &str, budget: usize, expected_id: Value) {
    assert!(
        response.len() <= budget,
        "frame has {} bytes, budget is {budget}",
        response.len()
    );
    let value: Value = serde_json::from_str(response).unwrap();
    assert_eq!(value.get("id"), Some(&expected_id), "{response}");
    assert_eq!(value.pointer("/error/code"), Some(&json!(-32603)));
    assert_eq!(
        value.pointer("/error/data/kind"),
        Some(&json!("response_too_large"))
    );
    assert_eq!(value.pointer("/error/data/limit"), Some(&json!(budget)));
    assert!(
        value
            .pointer("/error/data/actual")
            .and_then(Value::as_u64)
            .is_some_and(|actual| actual > budget as u64),
        "{response}"
    );
    let message = value
        .pointer("/error/message")
        .and_then(Value::as_str)
        .unwrap();
    assert!(message.chars().count() <= 1024);
}

fn exercise_search(mcp: &mut McpChild, image_id: &str) {
    let search = mcp.call(
        40,
        "library_search",
        json!({"camera": "eos r5", "lens": "50mm"}),
    );
    let value: Value = serde_json::from_str(&search).unwrap();
    let structured = value
        .pointer("/result/structuredContent")
        .unwrap_or_else(|| panic!("missing search result: {search}"));
    assert_eq!(structured["total"], json!(1));
    assert_eq!(structured["thumbnail_limit"], json!(12));
    assert_eq!(structured["thumbnails_returned"], json!(1));
    let summary = &structured["images"][0];
    assert_eq!(summary["id"].as_str(), Some(image_id));
    assert_eq!(summary["camera"]["maker"], json!("Canon"));
    assert_eq!(summary["camera"]["model"], json!("EOS R5"));
    assert_eq!(summary["camera"]["lens"], json!("RF 50mm f/1.2L"));
    assert!(summary["thumbnail_error"].is_null());
    let thumbnail = &summary["thumbnail"];
    assert_eq!(thumbnail["mime_type"], json!("image/jpeg"));
    assert_eq!(thumbnail["width"], json!(384));
    assert_eq!(thumbnail["height"], json!(192));
    let encoded = thumbnail["data"].as_str().unwrap();
    assert!(!encoded.starts_with("data:"));
    let bytes = STANDARD.decode(encoded).unwrap();
    assert!(bytes.len() <= 64 * 1024);
    assert_eq!(STANDARD.encode(&bytes), encoded);
    assert_eq!(
        image::guess_format(&bytes).unwrap(),
        image::ImageFormat::Jpeg
    );
    let decoded = image::load_from_memory(&bytes).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (384, 192));

    let zero = mcp.call(41, "library_search", json!({"thumbnails": 0}));
    let value: Value = serde_json::from_str(&zero).unwrap();
    let structured = value.pointer("/result/structuredContent").unwrap();
    assert_eq!(structured["thumbnail_limit"], json!(0));
    assert_eq!(structured["thumbnails_returned"], json!(0));
    assert!(structured["images"][0]["thumbnail"].is_null());
    assert!(structured["images"][0]["thumbnail_error"].is_null());

    exercise_search_validation(mcp, image_id);
}

fn exercise_search_validation(mcp: &mut McpChild, image_id: &str) {
    let query = mcp.call(
        42,
        "library_search",
        json!({"query": "camera:Canon lens=50mm", "thumbnails": 0}),
    );
    let value: Value = serde_json::from_str(&query).unwrap();
    assert_eq!(
        value.pointer("/result/structuredContent/total"),
        Some(&json!(1))
    );
    for (request_id, value) in [
        (43, json!(21)),
        (47, json!(-1)),
        (48, json!(4_294_967_296u64)),
    ] {
        let invalid = mcp.call(request_id, "library_search", json!({"thumbnails": value}));
        assert_eq!(error_code(&invalid), -32602, "{invalid}");
        assert!(invalid.contains("thumbnails"), "{invalid}");
    }
    let empty = mcp.call(44, "library_search", json!({"camera": "  "}));
    assert_eq!(error_code(&empty), -32602, "{empty}");
    for (request_id, value) in [(45, json!("many")), (49, json!(1.5)), (50, json!(null))] {
        let wrong_type = mcp.call(request_id, "library_search", json!({"thumbnails": value}));
        let wrong_type = tool_error_text(&wrong_type);
        assert!(wrong_type.contains("thumbnails"), "{wrong_type}");
        assert!(wrong_type.contains("integer"), "{wrong_type}");
    }

    exercise_search_exact_numbers(mcp);

    let detail = mcp.call(46, "library_get_image", json!({"id": image_id}));
    let value: Value = serde_json::from_str(&detail).unwrap();
    assert_eq!(
        value.pointer("/result/structuredContent/camera/lens"),
        Some(&json!("RF 50mm f/1.2L"))
    );
}

fn exercise_search_exact_numbers(mcp: &mut McpChild) {
    for (request_id, literal) in [
        (51, "1.0000000000000001"),
        (52, "-1.5"),
        (53, "21.5"),
        (54, "1e-999999999999999999999"),
    ] {
        let arguments = format!(r#"{{"thumbnails":{literal}}}"#);
        let request = format!(
            r#"{{"jsonrpc":"2.0","id":{request_id},"method":"tools/call","params":{{"name":"library_search","arguments":{arguments}}}}}"#
        );
        mcp.send(&request);
        let response = mcp.read_response();
        let error = tool_error_text(&response);
        assert!(error.contains("thumbnails"), "{error}");
        assert!(error.contains("integer"), "{error}");
    }

    for (request_id, literal) in [(56, "-0"), (57, "-0.0"), (58, "-0e10")] {
        let arguments = format!(r#"{{"thumbnails":{literal}}}"#);
        let request = format!(
            r#"{{"jsonrpc":"2.0","id":{request_id},"method":"tools/call","params":{{"name":"library_search","arguments":{arguments}}}}}"#
        );
        mcp.send(&request);
        let response = mcp.read_response();
        let value: Value = serde_json::from_str(&response).unwrap();
        assert_eq!(
            value.pointer("/result/structuredContent/thumbnail_limit"),
            Some(&json!(0)),
            "{response}"
        );
        assert_eq!(
            value.pointer("/result/structuredContent/thumbnails_returned"),
            Some(&json!(0)),
            "{response}"
        );
    }

    let arguments = r#"{"thumbnails":1e999999999999999999999}"#;
    let request = format!(
        r#"{{"jsonrpc":"2.0","id":55,"method":"tools/call","params":{{"name":"library_search","arguments":{arguments}}}}}"#
    );
    mcp.send(&request);
    let response = mcp.read_response();
    assert_eq!(error_code(&response), -32602, "{response}");
}

fn exercise_render_number_forms(mcp: &mut McpChild, image_id: &str) {
    for (request_id, max_edge, quality) in [
        (24, "64.0", "80.0"),
        (25, "6.4e1", "8e1"),
        (26, "64.0000000000000000", "80.0000000000000000"),
        (27, "64000e-3", "80e0"),
    ] {
        let arguments =
            format!(r#"{{"id":"{image_id}","max_edge":{max_edge},"quality":{quality}}}"#);
        let request = format!(
            r#"{{"jsonrpc":"2.0","id":{request_id},"method":"tools/call","params":{{"name":"develop_export_render","arguments":{arguments}}}}}"#
        );
        mcp.send(&request);
        let response = mcp.read_response();
        assert_native_payload(
            &response,
            "/result/content/0",
            "data",
            "image/jpeg",
            image::ImageFormat::Jpeg,
            (64, 32),
        );
    }
    for (request_id, arguments) in [
        (
            28,
            format!(r#"{{"id":"{image_id}","max_edge":1.0000000000000001}}"#),
        ),
        (
            29,
            format!(r#"{{"id":"{image_id}","quality":100.0000000000000001}}"#),
        ),
        (
            30,
            format!(r#"{{"id":"{image_id}","max_edge":1e999999999999999999999}}"#),
        ),
    ] {
        let request = format!(
            r#"{{"jsonrpc":"2.0","id":{request_id},"method":"tools/call","params":{{"name":"develop_export_render","arguments":{arguments}}}}}"#
        );
        mcp.send(&request);
        let response = mcp.read_response();
        assert_error_kind(&response, -32602, "invalid_render_options");
    }
    for (request_id, max_edge, valid) in [(31, "64.0", true), (32, "1.0000000000000001", false)] {
        let arguments = format!(r#"{{"id":"{image_id}","max_edge":{max_edge},"quality":80.0}}"#);
        let request = format!(
            r#"{{"jsonrpc":"2.0","id":{request_id},"method":"tools/call","params":{{"name":"develop_export_render","_meta":{{"$serde_json::private::RawValue":null}},"arguments":{arguments}}}}}"#
        );
        mcp.send(&request);
        let response = mcp.read_response();
        if valid {
            assert_native_payload(
                &response,
                "/result/content/0",
                "data",
                "image/jpeg",
                image::ImageFormat::Jpeg,
                (64, 32),
            );
        } else {
            assert_error_kind(&response, -32602, "invalid_render_options");
        }
    }
}

#[test]
fn test_stdio_phase3_native_rendering_is_side_effect_free() {
    let dir = tempfile::tempdir().unwrap();
    let catalog_path = dir.path().join("render.lumcat");
    let source_path = dir.path().join("source.png");
    RgbaImage::from_pixel(800, 400, Rgba([100, 120, 140, 255]))
        .save(&source_path)
        .unwrap();
    let original = std::fs::read(&source_path).unwrap();
    let hash = compute_file_hash(&source_path).unwrap();
    let mut image = ImageRef::new(
        source_path.clone(),
        800,
        400,
        ImageFormat::Png,
        hash.clone(),
    );
    image.camera = Some(CameraInfo {
        maker: Some("Canon".into()),
        model: Some("EOS R5".into()),
        lens: Some("RF 50mm f/1.2L".into()),
    });
    let image_id = image.id.to_string();
    let mut graph = EditGraph::new(image.id);
    graph.base.light.exposure = 0.5;
    let catalog = lumenark_catalog::Catalog::create(&catalog_path).unwrap();
    catalog.insert_image_with_graph(&image, &graph).unwrap();
    drop(catalog);

    let mut mcp = McpChild::spawn_with_read_only(&catalog_path, dir.path(), true);
    mcp.send(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"render-smoke","version":"0.1"}}}"#,
    );
    assert!(mcp.read_response().contains("\"id\":1"));
    mcp.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);

    let tools = mcp.request(2, "tools/list", json!({}));
    assert!(tools.contains("develop_export_render"), "{tools}");
    let templates = mcp.request(3, "resources/templates/list", json!({}));
    assert!(
        templates.contains("lumenark://image/{id}/thumbnail"),
        "{templates}"
    );

    let jpeg = mcp.call(
        4,
        "develop_export_render",
        json!({"id": image_id, "max_edge": 64, "format": "jpeg", "quality": 80}),
    );
    assert_native_payload(
        &jpeg,
        "/result/content/0",
        "data",
        "image/jpeg",
        image::ImageFormat::Jpeg,
        (64, 32),
    );
    let png = mcp.call(
        5,
        "develop_export_render",
        json!({"id": image_id, "max_edge": 64, "format": "png"}),
    );
    assert_native_payload(
        &png,
        "/result/content/0",
        "data",
        "image/png",
        image::ImageFormat::Png,
        (64, 32),
    );

    let uri = format!("lumenark://image/{image_id}/thumbnail");
    let thumbnail = mcp.request(6, "resources/read", json!({"uri": uri}));
    assert_native_payload(
        &thumbnail,
        "/result/contents/0",
        "blob",
        "image/jpeg",
        image::ImageFormat::Jpeg,
        (384, 192),
    );

    exercise_search(&mut mcp, &image_id);

    let audit = mcp.call(7, "mcp_audit_list", json!({"limit": 20}));
    assert!(audit_entries(&audit).is_empty(), "{audit}");
    assert_eq!(std::fs::read(&source_path).unwrap(), original);

    let invalid = mcp.call(
        8,
        "develop_export_render",
        json!({"id": image_id, "max_edge": 0}),
    );
    assert_error_kind(&invalid, -32602, "invalid_render_options");
    let malformed = mcp.call(9, "develop_export_render", json!({"id": "not-a-uuid"}));
    assert_error_kind(&malformed, -32602, "invalid_image_id");
    let unknown_id = "00000000-0000-0000-0000-000000000000";
    let missing = mcp.call(10, "develop_export_render", json!({"id": unknown_id}));
    assert_error_kind(&missing, -32602, "image_not_found");
    let missing_thumbnail = mcp.request(
        11,
        "resources/read",
        json!({"uri": format!("lumenark://image/{unknown_id}/thumbnail")}),
    );
    assert_error_kind(&missing_thumbnail, -32002, "image_not_found");
    let oversized_uri = mcp.request(
        12,
        "resources/read",
        json!({"uri": format!("lumenark://image/{}/thumbnail", "x".repeat(600))}),
    );
    assert_error_kind(&oversized_uri, -32602, "invalid_resource_uri");

    for (request_id, arguments, kind) in [
        (
            13,
            json!({"id": image_id, "quality": 256}),
            "invalid_render_options",
        ),
        (
            14,
            json!({"id": image_id, "max_edge": -1}),
            "invalid_render_options",
        ),
        (
            15,
            json!({"id": image_id, "format": "png", "quality": null}),
            "invalid_render_options",
        ),
        (
            16,
            json!({"id": image_id, "quality": "high"}),
            "invalid_render_options",
        ),
        (17, json!({"max_edge": 32}), "invalid_image_id"),
    ] {
        let response = mcp.call(request_id, "develop_export_render", arguments);
        assert_error_kind(&response, -32602, kind);
    }
    let mut arguments = serde_json::Map::new();
    arguments.insert("id".to_string(), json!(image_id));
    arguments.insert("x".repeat(2048), json!(true));
    let huge_field = mcp.call(20, "develop_export_render", Value::Object(arguments));
    assert_error_kind(&huge_field, -32602, "invalid_render_options");

    exercise_render_number_forms(&mut mcp, &image_id);

    RgbaImage::from_pixel(800, 400, Rgba([1, 2, 3, 255]))
        .save(&source_path)
        .unwrap();
    let changed = mcp.call(21, "develop_export_render", json!({"id": image_id}));
    assert_error_kind(&changed, -32603, "source_changed");
    std::fs::remove_file(&source_path).unwrap();
    let missing_source = mcp.call(22, "develop_export_render", json!({"id": image_id}));
    assert_error_kind(&missing_source, -32603, "render_failed");
    let audit = mcp.call(23, "mcp_audit_list", json!({"limit": 20}));
    assert!(audit_entries(&audit).is_empty(), "{audit}");

    drop(mcp.stdin);
    assert!(mcp.child.wait().unwrap().success());
    assert_render_catalog(&catalog_path, &source_path, &image, &hash, &graph);
}

fn assert_render_catalog(
    catalog_path: &std::path::Path,
    source_path: &std::path::Path,
    image: &ImageRef,
    hash: &str,
    graph: &EditGraph,
) {
    let catalog = lumenark_catalog::Catalog::open(catalog_path).unwrap();
    assert!(catalog.list_audit(20).unwrap().is_empty());
    let (stored, stored_graph) = catalog.get_image(image.id).unwrap();
    assert_eq!(stored.path.as_path(), source_path);
    assert_eq!(stored.file_hash, hash);
    assert_eq!((stored.width, stored.height), (800, 400));
    assert_eq!(&stored_graph, graph);
}

fn spawn_frame_server(dir: &std::path::Path) -> (McpChild, String) {
    let catalog_path = dir.join("frames.lumcat");
    let source_path = dir.join("source.png");
    let mut random = 0x1234_5678u32;
    RgbaImage::from_fn(512, 512, |_, _| {
        random = random.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        Rgba([
            (random >> 24) as u8,
            (random >> 16) as u8,
            (random >> 8) as u8,
            255,
        ])
    })
    .save(&source_path)
    .unwrap();
    let hash = compute_file_hash(&source_path).unwrap();
    let image = ImageRef::new(source_path, 512, 512, ImageFormat::Png, hash);
    let image_id = image.id.to_string();
    let catalog = lumenark_catalog::Catalog::create(&catalog_path).unwrap();
    catalog.insert_image(&image).unwrap();
    drop(catalog);

    let mut mcp = McpChild::spawn_with_read_only(&catalog_path, dir, true);
    mcp.send(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"frame-smoke","version":"0.1"}}}"#,
    );
    assert!(mcp.read_response().contains("\"id\":1"));
    mcp.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    (mcp, image_id)
}

#[test]
fn test_stdio_render_frame_budget_includes_the_json_rpc_id() {
    let dir = tempfile::tempdir().unwrap();
    let (mut mcp, image_id) = spawn_frame_server(dir.path());
    let echoed_id = "z".repeat(2 * 1024 * 1024 - 32 * 1024);
    let echoed = mcp.request_value(
        json!(echoed_id.clone()),
        "resources/read",
        json!({"uri": format!("lumenark://image/{image_id}/thumbnail")}),
    );
    assert_oversized_frame(&echoed, 2 * 1024 * 1024, json!(echoed_id));

    let search_id = "s".repeat(8 * 1024 * 1024 - 512);
    let searched = mcp.request_value(
        json!(search_id.clone()),
        "tools/call",
        json!({"name": "library_search", "arguments": {}}),
    );
    assert_oversized_frame(&searched, 8 * 1024 * 1024, json!(search_id));

    let audit = mcp.call(90, "mcp_audit_list", json!({"limit": 20}));
    assert!(audit_entries(&audit).is_empty(), "{audit}");
    drop(mcp.stdin);
    assert!(mcp.child.wait().unwrap().success());
}

#[test]
fn test_stdio_unechoable_frame_ids_close_the_connection() {
    let thumbnail_dir = tempfile::tempdir().unwrap();
    let (mut thumbnail_mcp, image_id) = spawn_frame_server(thumbnail_dir.path());
    let thumbnail = thumbnail_mcp.request_value(
        json!("x".repeat(3 * 1024 * 1024)),
        "resources/read",
        json!({"uri": format!("lumenark://image/{image_id}/thumbnail")}),
    );
    assert!(thumbnail.is_empty(), "expected EOF, got {thumbnail}");
    drop(thumbnail_mcp.stdin);
    let _ = thumbnail_mcp.child.wait().unwrap();

    let tool_dir = tempfile::tempdir().unwrap();
    let (mut tool_mcp, image_id) = spawn_frame_server(tool_dir.path());
    let tool = tool_mcp.request_value(
        json!("y".repeat(9 * 1024 * 1024)),
        "tools/call",
        json!({"name": "develop_export_render", "arguments": {"id": image_id}}),
    );
    assert!(tool.is_empty(), "expected EOF, got {tool}");
    drop(tool_mcp.stdin);
    let _ = tool_mcp.child.wait().unwrap();

    let malformed_dir = tempfile::tempdir().unwrap();
    let (mut malformed_mcp, _) = spawn_frame_server(malformed_dir.path());
    let malformed = malformed_mcp.request_value(
        json!("m".repeat(9 * 1024 * 1024)),
        "tools/call",
        json!({"name": "develop_export_render", "arguments": []}),
    );
    assert!(
        malformed.is_empty(),
        "expected EOF for malformed render params, got {malformed}"
    );
    drop(malformed_mcp.stdin);
    let _ = malformed_mcp.child.wait().unwrap();

    let search_dir = tempfile::tempdir().unwrap();
    let (mut search_mcp, _) = spawn_frame_server(search_dir.path());
    let search = search_mcp.request_value(
        json!("q".repeat(9 * 1024 * 1024)),
        "tools/call",
        json!({"name": "library_search", "arguments": []}),
    );
    assert!(
        search.is_empty(),
        "expected EOF for malformed search params, got {search}"
    );
    drop(search_mcp.stdin);
    let _ = search_mcp.child.wait().unwrap();
}

#[test]
fn test_second_process_cannot_own_the_same_files() {
    let dir = tempfile::tempdir().unwrap();
    let catalog_path = dir.path().join("test.lumcat");
    create_catalog(&catalog_path);
    let mut first = McpChild::spawn(&catalog_path, dir.path());
    first.send(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"lock-smoke","version":"0.1"}}}"#,
    );
    assert!(first.read_response().contains("\"id\":1"));
    first.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    assert!(first.child.try_wait().unwrap().is_none());

    let second = server_command(&catalog_path, dir.path())
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert!(!second.status.success());
    let stderr = String::from_utf8_lossy(&second.stderr);
    assert!(
        stderr.contains("already in use"),
        "second server should report lock ownership: {stderr}"
    );

    #[cfg(unix)]
    {
        let alias = dir.path().join("alias.lumcat");
        std::os::unix::fs::symlink(&catalog_path, &alias).unwrap();
        let aliased = server_command(&alias, dir.path())
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(!aliased.status.success());
        let stderr = String::from_utf8_lossy(&aliased.stderr);
        assert!(
            stderr.contains("already in use"),
            "a symlink alias must share the same lock: {stderr}"
        );
    }

    #[cfg(unix)]
    {
        let alias = dir.path().join("hard-link.lumcat");
        std::fs::hard_link(&catalog_path, &alias).unwrap();
        let aliased = server_command(&alias, dir.path())
            .stdin(Stdio::null())
            .output()
            .unwrap();
        assert!(!aliased.status.success());
        let stderr = String::from_utf8_lossy(&aliased.stderr);
        assert!(
            stderr.contains("already in use"),
            "a hard-link alias must share the same lock: {stderr}"
        );
    }

    drop(first.stdin);
    assert!(first.child.wait().unwrap().success());
    let mut third = McpChild::spawn(&catalog_path, dir.path());
    third.send(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"lock-smoke","version":"0.1"}}}"#,
    );
    assert!(third.read_response().contains("\"id\":1"));
    third.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    drop(third.stdin);
    assert!(third.child.wait().unwrap().success());
}

fn initialize(mcp: &mut McpChild) {
    let client = json!({"name": "smoke", "version": "0.1"});
    let parameters =
        json!({"protocolVersion": "2025-03-26", "capabilities": {}, "clientInfo": client});
    mcp.request(1, "initialize", parameters);
    mcp.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
}

fn structured(response: &str) -> Value {
    let value: Value = serde_json::from_str(response).unwrap();
    let content = value.pointer("/result/structuredContent").cloned();
    content.unwrap_or_else(|| panic!("expected a result: {response}"))
}

#[test]
fn test_the_app_can_use_the_same_catalog() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.lumcat");
    let image_id = create_catalog(&path);
    let id = ImageId(image_id.parse().unwrap());
    let mut mcp = McpChild::spawn(&path, dir.path());
    initialize(&mut mcp);
    // What the app does when it starts, while the server is running.
    let app = lumenark_catalog::Catalog::open(&path).unwrap();
    let mut library = Library::load(&app).unwrap();
    let (_, mut graph, mut history) = read_edits(&app, id).unwrap();

    // The server sees what the user does.
    library.set_rating(&app, &[id], 4).unwrap();
    let new = ImageRef::new(
        "/photos/new.jpg".into(),
        60,
        40,
        ImageFormat::Jpeg,
        String::new(),
    );
    app.insert_image(&new).unwrap();
    let found = structured(&mcp.call(2, "library_search", json!({"thumbnails": 0})));
    assert_eq!(found["total"], 3, "{found}");
    let image = structured(&mcp.call(3, "library_get_image", json!({"id": image_id})));
    assert!(image.to_string().contains("\"rating\":4"), "{image}");

    // The user sees what an assistant does.
    let rating = json!({"ids": [new.id.to_string()], "rating": 2});
    structured(&mcp.call(4, "library_set_rating", rating));
    library.reload(&app).unwrap();
    assert_eq!(library.image(new.id).unwrap().rating, 2);
    assert_eq!(library.image(id).unwrap().rating, 4);

    // Both edit the same photo.
    let layer = json!({"id": image_id, "name": "Sky"});
    structured(&mcp.call(5, "develop_create_layer", layer));
    graph.base.light.exposure = 1.0;
    history.finish_step(&graph);
    assert!(history.save(&app, id, &graph).is_err());
    history.continue_after_others(&app, id, &graph).unwrap();
    history.save(&app, id, &graph).unwrap();
    let layer = json!({"id": image_id, "name": "Ground"});
    structured(&mcp.call(6, "develop_create_layer", layer));
    let (_, both, history) = read_edits(&app, id).unwrap();
    assert_eq!(both.base.light.exposure, 1.0);
    assert_eq!(both.layers[0].name, "Ground");
    let mut states = history.log().iter().flat_map(|entry| &entry.graph.layers);
    assert!(states.any(|layer| layer.name == "Sky"));

    // The app saves presets while the server is running.
    let mut presets = PresetStore::load(dir.path().join("presets.json"));
    let preset = DevelopPreset::from_graph("Bright".into(), &graph);
    presets.upsert(preset.unwrap());
    presets.save().unwrap();
    let preset = json!({"ids": [new.id.to_string()], "preset": "Bright"});
    structured(&mcp.call(7, "develop_apply_preset", preset));
    assert_eq!(app.get_image(new.id).unwrap().1.base.light.exposure, 1.0);

    // The user restores a backup with fewer photos.
    let backup = dir.path().join("backup.lumcat");
    create_catalog(&backup);
    drop(app);
    lumenark_catalog::replace_catalog(&path, &backup).unwrap();
    let found = structured(&mcp.call(8, "library_search", json!({"thumbnails": 0})));
    assert_eq!(found["total"], 2, "{found}");
}

#[test]
fn test_simultaneous_changes_do_not_fail() {
    const COUNT: u8 = 15;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("test.lumcat");
    let image_id = create_catalog(&path);
    let id = ImageId(image_id.parse().unwrap());
    let mut mcp = McpChild::spawn(&path, dir.path());
    initialize(&mut mcp);
    let app = std::thread::spawn(move || {
        let app = lumenark_catalog::Catalog::open(&path).unwrap();
        for step in 1..=COUNT {
            let (_, mut graph, mut history) = loop {
                if let Ok(edits) = read_edits(&app, id) {
                    break edits;
                }
            };
            graph.base.light.contrast = f32::from(step);
            history.finish_step(&graph);
            // The assistant can be faster again before the next try.
            while let Err(e) = history.save(&app, id, &graph) {
                let ServiceError::Catalog(CatalogError::EditedElsewhere) = e else {
                    panic!("{e}");
                };
                history.continue_after_others(&app, id, &graph).unwrap();
            }
        }
        app
    });
    let mut created = 0;
    for step in 0..COUNT {
        let layer = json!({"id": image_id, "name": format!("Layer {step}")});
        let response = mcp.call(10 + i64::from(step), "develop_create_layer", layer);
        // An assistant can simply try again if the user was faster.
        let is_late = response.contains("somewhere else at the same time");
        assert!(
            is_late || response.contains("structuredContent"),
            "{response}"
        );
        created += usize::from(!is_late);
    }
    let app = app.join().unwrap();
    // Nothing that was reported as done is missing.
    let (_, _, history) = read_edits(&app, id).unwrap();
    let states = history.log().iter().flat_map(|entry| &entry.graph.layers);
    let names: std::collections::HashSet<_> = states.map(|layer| &layer.name).collect();
    assert_eq!(names.len(), created);
}
