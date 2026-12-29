//! Reusable `rmcp` server for a Lumenark catalog.
//!
//! [`run`] is the program, with stdio as transport. `lumenark mcp` is this server inside of the
//! app, and `lumenark-mcp` the same for development and tests. Releases only contain the first one.
//! Both can use a catalog that is open in the app (ADR-055).

mod command;
mod dto;
mod error;
mod file_lock;
mod imports;
mod json_spans;
mod normalize;
mod refresh;
mod render;
mod server;
mod settings;
mod tools;
mod transport;

pub use command::run;
pub use error::McpError;
pub use normalize::normalize_render_input;
pub use server::LumenarkMcp;
pub use settings::{HeadlessSettings, McpOptions};
pub use transport::{RenderFrameTransport, RenderFrameTransportError};
