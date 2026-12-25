//! End-to-end smoke test: spawn the `lumenark-mcp` binary and speak MCP over
//! its stdio, the way a real client (e.g. an AI agent) would.

#![allow(clippy::unwrap_used)] // clippy.toml only exempts #[test] functions

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

use lumenark_core::{ImageFormat, ImageRef};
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
        let mut child = server_command(catalog, config)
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

    fn request(&mut self, id: i64, method: &str, params: Value) -> String {
        self.send(
            &json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string(),
        );
        let response = self.read_response();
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
    for unavailable in [
        "develop_export_render",
        "export_images",
        "import_folder",
        "ai_cull",
    ] {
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
