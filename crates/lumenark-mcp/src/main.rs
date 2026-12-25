//! `lumenark-mcp` — headless MCP server for a Lumenark catalog.
//!
//! Usage: `lumenark-mcp --catalog /path/to/catalog.lumcat`
//!
//! The server speaks MCP over stdio. Because stdout carries the protocol,
//! all logging goes to stderr.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::atomic::Ordering;

use lumenark_mcp::{LumenarkMcp, McpOptions, RenderFrameTransport, normalize_render_input};
use rmcp::ServiceExt;

#[derive(Debug, Default)]
struct Arguments {
    catalog: Option<PathBuf>,
    settings: Option<PathBuf>,
    develop_presets: Option<PathBuf>,
    export_presets: Option<PathBuf>,
    read_only: bool,
}

#[tokio::main]
async fn main() -> ExitCode {
    // Logs must go to stderr: stdout is the MCP protocol channel.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let arguments = match parse_args() {
        Ok(Some(arguments)) => arguments,
        Ok(None) => return ExitCode::SUCCESS, // --help was printed
        Err(message) => {
            eprintln!("error: {message}\n\n{}", usage());
            return ExitCode::FAILURE;
        }
    };
    let Some(catalog_path) = arguments.catalog else {
        eprintln!("error: missing required --catalog <path>");
        return ExitCode::FAILURE;
    };
    let mut options = McpOptions::for_catalog(&catalog_path);
    if arguments.settings.is_some() {
        options.settings_path = arguments.settings;
    }
    if arguments.develop_presets.is_some() {
        options.develop_presets_path = arguments.develop_presets;
    }
    if arguments.export_presets.is_some() {
        options.export_presets_path = arguments.export_presets;
    }
    options.read_only = arguments.read_only;
    let server = match LumenarkMcp::open(&catalog_path, options) {
        Ok(server) => server,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };

    tracing::info!("lumenark-mcp serving {}", catalog_path.display());
    let (read, write) = rmcp::transport::stdio();
    let read = normalize_render_input(read);
    let transport = rmcp::transport::async_rw::AsyncRwTransport::new_server(read, write);
    let transport = RenderFrameTransport::new(transport);
    let close_signal = transport.close_signal();
    let running = match server.serve(transport).await {
        Ok(running) => running,
        Err(error) => {
            eprintln!("error: MCP initialize failed: {error}");
            return ExitCode::FAILURE;
        }
    };
    let result = running.waiting().await;
    if let Err(error) = &result {
        eprintln!("error: server task failed: {error}");
    }
    if close_signal.load(Ordering::Acquire) {
        // A protocol-fatal server close can leave Tokio waiting for a blocking
        // stdin read. Exit rather than keeping stdout open while the client waits.
        std::process::exit(1);
    }
    match result {
        Ok(_) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// Parse command-line options. Returns `Ok(None)` when help was printed.
fn parse_args() -> Result<Option<Arguments>, String> {
    let mut parsed = Arguments::default();
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut path = |name: &str| {
            args.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{name} needs a path"))
        };
        match arg.as_str() {
            "--catalog" => parsed.catalog = Some(path("--catalog")?),
            "--settings" => parsed.settings = Some(path("--settings")?),
            "--develop-presets" => parsed.develop_presets = Some(path("--develop-presets")?),
            "--export-presets" => parsed.export_presets = Some(path("--export-presets")?),
            "--read-only" => parsed.read_only = true,
            "-h" | "--help" => {
                println!("{}", usage());
                return Ok(None);
            }
            other => return Err(format!("unknown argument '{other}'")),
        }
    }
    if parsed.catalog.is_none() {
        return Err("missing required --catalog <path>".to_string());
    }
    Ok(Some(parsed))
}

fn usage() -> &'static str {
    "Usage: lumenark-mcp --catalog /path/to/catalog.lumcat [options]\n\
     \n\
     Serve a Lumenark catalog over MCP (stdio transport).\n\
     \n\
     Options:\n\
     \x20 --catalog <path>          Catalog file to serve (required)\n\
     \x20 --settings <path>         Headless MCP settings JSON (default: user config)\n\
     \x20 --develop-presets <path>  Develop preset JSON (default: user config)\n\
     \x20 --export-presets <path>   Export preset JSON (default: user config)\n\
     \x20 --read-only               Reject all catalog and develop writes\n\
     \x20 -h, --help                Show this help"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn usage_lists_safety_and_preset_options() {
        let usage = usage();
        assert!(usage.contains("--read-only"));
        assert!(usage.contains("--develop-presets"));
        assert!(usage.contains("--settings"));
    }
}
