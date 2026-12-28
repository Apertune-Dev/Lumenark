//! `lumenark-mcp` — the MCP server without the app, for development and tests. Releases only contain
//! `lumenark mcp`.
//!
//! Usage: `lumenark-mcp --catalog /path/to/catalog.lumcat`

use std::process::ExitCode;

fn main() -> ExitCode {
    lumenark_mcp::run("lumenark-mcp", std::env::args().skip(1), None)
}
