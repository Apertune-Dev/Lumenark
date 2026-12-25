//! Reusable `rmcp` server for a Lumenark catalog.
//!
//! The binary in `main.rs` is the headless stdio frontend. Keeping the server
//! in a library target lets tests and a later embedded frontend share the same
//! protocol and safety boundary without depending on the desktop UI.

mod dto;
mod error;
mod file_lock;
mod server;
mod settings;
mod tools;

pub use error::McpError;
pub use server::LumenarkMcp;
pub use settings::{HeadlessSettings, McpOptions};
