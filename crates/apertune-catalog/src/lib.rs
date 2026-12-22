//! SQLite catalog storage for Apertune.
//!
//! Manages the catalog database file (`.apcat`) containing image references,
//! edit graphs, and metadata. Uses SQLite via `rusqlite` with bundled feature.

mod error;
mod schema;
mod store;

pub use error::CatalogError;
pub use store::Catalog;
