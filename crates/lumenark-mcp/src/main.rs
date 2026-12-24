//! `lumenark-mcp` — headless MCP server for a Lumenark catalog.
//!
//! Usage: `lumenark-mcp --catalog /path/to/catalog.lumcat`
//!
//! The server speaks MCP over stdio. Because stdout carries the protocol,
//! all logging goes to stderr.

mod error;
mod server;

use std::path::PathBuf;
use std::process::ExitCode;

use lumenark_catalog::Catalog;
use rmcp::ServiceExt;

use server::LumenarkMcp;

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

    let catalog_path = match parse_args() {
        Ok(Some(path)) => path,
        Ok(None) => return ExitCode::SUCCESS, // --help was printed
        Err(message) => {
            eprintln!("error: {message}\n\n{}", usage());
            return ExitCode::FAILURE;
        }
    };

    let catalog = match Catalog::open(&catalog_path) {
        Ok(catalog) => catalog,
        Err(e) => {
            eprintln!("error: cannot open catalog {}: {e}", catalog_path.display());
            return ExitCode::FAILURE;
        }
    };

    let server = match LumenarkMcp::new(catalog) {
        Ok(server) => server,
        Err(e) => {
            eprintln!("error: {e}");
            return ExitCode::FAILURE;
        }
    };

    tracing::info!("lumenark-mcp serving {}", catalog_path.display());
    let running = match server.serve(rmcp::transport::stdio()).await {
        Ok(running) => running,
        Err(e) => {
            eprintln!("error: MCP initialize failed: {e}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(e) = running.waiting().await {
        eprintln!("error: server task failed: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// Parse `--catalog <path>`. Returns `Ok(None)` when help was printed.
fn parse_args() -> Result<Option<PathBuf>, String> {
    let mut args = std::env::args().skip(1);
    let mut catalog = None;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--catalog" => {
                let path = args
                    .next()
                    .ok_or_else(|| "--catalog needs a path".to_string())?;
                catalog = Some(PathBuf::from(path));
            }
            "-h" | "--help" => {
                println!("{}", usage());
                return Ok(None);
            }
            other => return Err(format!("unknown argument '{other}'")),
        }
    }
    catalog
        .map(Some)
        .ok_or_else(|| "missing required --catalog <path>".to_string())
}

fn usage() -> &'static str {
    "Usage: lumenark-mcp --catalog /path/to/catalog.lumcat\n\
     \n\
     Serve a Lumenark catalog over MCP (stdio transport).\n\
     \n\
     Options:\n\
     \x20 --catalog <path>  Catalog file to serve (required)\n\
     \x20 -h, --help        Show this help"
}
