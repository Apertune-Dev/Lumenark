//! The command line of the MCP server.
//!
//! The server speaks MCP over stdio. Because stdout carries the protocol,
//! all logging goes to stderr.

use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::sync::atomic::Ordering;

use rmcp::ServiceExt;

use crate::normalize::normalize_render_input;
use crate::server::LumenarkMcp;
use crate::settings::McpOptions;
use crate::transport::RenderFrameTransport;

#[derive(Debug, Default)]
struct Arguments {
    catalog: PathBuf,
    settings: Option<PathBuf>,
    develop_presets: Option<PathBuf>,
    export_presets: Option<PathBuf>,
    read_only: bool,
}

/// Serve a catalog until the client disconnects. Returns the exit code of the program.
///
/// `program` is how users start it, and `arguments` is what follows. Without `--catalog`, it
/// serves `default_catalog`.
pub fn run(
    program: &str,
    arguments: impl Iterator<Item = String>,
    default_catalog: Option<PathBuf>,
) -> ExitCode {
    // Logs must go to stderr: stdout is the MCP protocol channel.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info")),
        )
        .init();

    let usage = usage(program, default_catalog.is_some());
    let arguments = match parse_args(arguments, default_catalog) {
        Ok(Some(arguments)) => arguments,
        Ok(None) => {
            println!("{usage}");
            return ExitCode::SUCCESS;
        }
        Err(message) => {
            eprintln!("error: {message}\n\n{usage}");
            return ExitCode::FAILURE;
        }
    };
    match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime.block_on(serve(arguments)),
        Err(error) => {
            eprintln!("error: cannot start: {error}");
            ExitCode::FAILURE
        }
    }
}

async fn serve(arguments: Arguments) -> ExitCode {
    let catalog_path = arguments.catalog;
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

    tracing::info!("serving {}", catalog_path.display());
    let (read, write) = rmcp::transport::stdio();
    let read = normalize_render_input(read);
    let transport = rmcp::transport::async_rw::AsyncRwTransport::new_server(read, write);
    let transport = RenderFrameTransport::new(transport);
    let close_signal = transport.close_signal();
    let imports = Arc::clone(&server.imports);
    let running = match server.serve(transport).await {
        Ok(running) => running,
        Err(error) => {
            eprintln!("error: MCP initialize failed: {error}");
            return ExitCode::FAILURE;
        }
    };
    let result = running.waiting().await;
    // The app can continue it.
    let ended = tokio::task::spawn_blocking(move || imports.end()).await;
    if let Err(error) = ended {
        tracing::warn!(%error, "failed to interrupt the import");
    }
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

/// Parse command-line options. Returns `Ok(None)` if the user asks for help.
fn parse_args(
    mut args: impl Iterator<Item = String>,
    default_catalog: Option<PathBuf>,
) -> Result<Option<Arguments>, String> {
    let mut parsed = Arguments::default();
    let mut catalog = default_catalog;
    while let Some(arg) = args.next() {
        let mut path = |name: &str| {
            args.next()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{name} needs a path"))
        };
        match arg.as_str() {
            "--catalog" => catalog = Some(path("--catalog")?),
            "--settings" => parsed.settings = Some(path("--settings")?),
            "--develop-presets" => parsed.develop_presets = Some(path("--develop-presets")?),
            "--export-presets" => parsed.export_presets = Some(path("--export-presets")?),
            "--read-only" => parsed.read_only = true,
            "-h" | "--help" => return Ok(None),
            other => return Err(format!("unknown argument '{other}'")),
        }
    }
    parsed.catalog = catalog.ok_or("missing required --catalog <path>")?;
    Ok(Some(parsed))
}

fn usage(program: &str, has_default: bool) -> String {
    let default = if has_default {
        "default: the one of the application"
    } else {
        "required"
    };
    format!(
        "Usage: {program} [options]\n\
         \n\
         Serve a Lumenark catalog over MCP (stdio transport). The application can be open.\n\
         \n\
         Options:\n\
         \x20 --catalog <path>          Catalog file to serve ({default})\n\
         \x20 --settings <path>         MCP settings JSON (default: user config)\n\
         \x20 --develop-presets <path>  Develop preset JSON (default: user config)\n\
         \x20 --export-presets <path>   Export preset JSON (default: user config)\n\
         \x20 --read-only               Reject all catalog and develop writes\n\
         \x20 -h, --help                Show this help"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str], default: Option<&str>) -> Result<Option<Arguments>, String> {
        let args = args.iter().map(ToString::to_string);
        parse_args(args, default.map(PathBuf::from))
    }

    #[test]
    fn usage_lists_safety_and_preset_options() {
        let usage = usage("lumenark mcp", true);
        assert!(usage.contains("--read-only"));
        assert!(usage.contains("--develop-presets"));
        assert!(usage.contains("--settings"));
        assert!(usage.starts_with("Usage: lumenark mcp "));
    }

    #[test]
    fn only_the_application_has_a_default_catalog() {
        assert!(parse(&[], None).is_err());
        let default = parse(&["--read-only"], Some("a.lumcat")).unwrap().unwrap();
        assert_eq!(default.catalog, PathBuf::from("a.lumcat"));
        assert!(default.read_only);
        let other = parse(&["--catalog", "b.lumcat"], Some("a.lumcat"));
        assert_eq!(other.unwrap().unwrap().catalog, PathBuf::from("b.lumcat"));
        assert!(parse(&["--catalog"], Some("a.lumcat")).is_err());
        assert!(parse(&["--help"], None).unwrap().is_none());
    }
}
