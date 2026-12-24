//! End-to-end smoke test: spawn the `lumenark-mcp` binary and speak MCP over
//! its stdio, the way a real client (e.g. an AI agent) would.

#![allow(clippy::unwrap_used)] // clippy.toml only exempts #[test] functions

use std::io::{BufRead, BufReader, Write};
use std::process::{Child, Command, Stdio};

use lumenark_core::{ImageFormat, ImageRef};

/// Create a file-based catalog with two photos and one folder.
fn create_catalog(path: &std::path::Path) {
    let catalog = lumenark_catalog::Catalog::create(path).unwrap();
    for name in ["a.jpg", "b.jpg"] {
        let image = ImageRef::new(
            format!("/photos/{name}").into(),
            60,
            40,
            ImageFormat::Jpeg,
            String::new(),
        );
        catalog.insert_image(&image).unwrap();
    }
    catalog.create_folder(None, "Trips").unwrap();
}

struct McpChild {
    child: Child,
    stdin: std::process::ChildStdin,
    stdout: BufReader<std::process::ChildStdout>,
}

impl McpChild {
    fn spawn(catalog: &std::path::Path) -> Self {
        let mut child = Command::new(env!("CARGO_BIN_EXE_lumenark-mcp"))
            .arg("--catalog")
            .arg(catalog)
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
}

#[test]
fn test_stdio_lists_and_calls_tools() {
    let dir = tempfile::tempdir().unwrap();
    let catalog_path = dir.path().join("test.lumcat");
    create_catalog(&catalog_path);

    let mut mcp = McpChild::spawn(&catalog_path);

    // initialize
    mcp.send(
        r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"smoke","version":"0.1"}}}"#,
    );
    let init = mcp.read_response();
    assert!(init.contains("\"id\":1"), "initialize response: {init}");
    assert!(
        init.contains("lumenark-mcp"),
        "server should identify as lumenark-mcp: {init}"
    );

    // initialized notification (no response), then tools/list
    mcp.send(r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#);
    mcp.send(r#"{"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}}"#);
    let tools = mcp.read_response();
    assert!(tools.contains("\"id\":2"), "tools/list response: {tools}");
    for name in [
        "library_search",
        "library_get_image",
        "library_list_folders",
    ] {
        assert!(
            tools.contains(name),
            "tools/list must include {name}: {tools}"
        );
    }

    // call library_list_folders
    mcp.send(
        r#"{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"library_list_folders","arguments":{}}}"#,
    );
    let folders = mcp.read_response();
    assert!(folders.contains("\"id\":3"), "call response: {folders}");
    assert!(folders.contains("Trips"), "folders result: {folders}");

    // call library_search
    mcp.send(
        r#"{"jsonrpc":"2.0","id":4,"method":"tools/call","params":{"name":"library_search","arguments":{"query":"a.jpg"}}}"#,
    );
    let search = mcp.read_response();
    assert!(search.contains("\"id\":4"), "search response: {search}");
    assert!(search.contains("a.jpg"), "search result: {search}");

    // closing stdin ends the session cleanly
    drop(mcp.stdin);
    let status = mcp.child.wait().unwrap();
    assert!(
        status.success(),
        "server should exit cleanly on stdin close"
    );
}
