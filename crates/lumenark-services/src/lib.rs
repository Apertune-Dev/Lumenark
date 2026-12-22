//! Application layer for Lumenark: import, edit, and export workflows.
//!
//! Every frontend (desktop, and later CLI and MCP) goes through this crate, so
//! behavior and safety checks are the same everywhere. It has no UI
//! dependencies. See ADR-011.

mod error;
mod export;
mod import;
mod session;

pub use error::ServiceError;
pub use export::{OverwritePolicy, export_image, export_image_with_policy};
pub use import::open_image;
pub use lumenark_image::Renderer;
pub use session::ImageSession;
