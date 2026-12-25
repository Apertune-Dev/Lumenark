//! Reusable `rmcp` server for a Lumenark catalog.
//!
//! The binary in `main.rs` is the headless stdio frontend. Keeping the server
//! in a library target lets tests and a later embedded frontend share the same
//! protocol and safety boundary without depending on the desktop UI.

mod dto;
mod error;
mod file_lock;
mod json_spans;
mod normalize;
mod render;
mod server;
mod settings;
mod tools;
mod transport;

pub use error::McpError;
pub use normalize::normalize_render_input;
pub use server::LumenarkMcp;
pub use settings::{HeadlessSettings, McpOptions};
pub use transport::{RenderFrameTransport, RenderFrameTransportError};
