//! SQLite catalog storage for Lumenark.
//!
//! Manages the catalog database file (`.lumcat`) containing image references,
//! edit graphs, and metadata. Uses SQLite via `rusqlite` with bundled feature.

mod error;
mod schema;
mod store;

pub use error::CatalogError;
pub use store::Catalog;
