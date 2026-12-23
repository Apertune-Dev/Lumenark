//! SQLite catalog storage for Lumenark.
//!
//! Manages the catalog database file (`.lumcat`) containing image references,
//! edit graphs, and metadata. Uses SQLite via `rusqlite` with bundled feature.

mod error;
mod history;
mod library;
mod schema;
mod store;
mod tree;

pub use error::CatalogError;
pub use history::{HistoryEntry, HistorySave};
pub use library::NewPhoto;
pub use store::Catalog;
