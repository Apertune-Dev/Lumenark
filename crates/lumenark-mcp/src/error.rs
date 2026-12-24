//! Error type for the MCP server frontend.

/// Errors opening the catalog or loading the library.
#[derive(Debug, thiserror::Error)]
pub enum McpError {
    #[error("cannot open catalog: {0}")]
    Catalog(#[from] lumenark_catalog::CatalogError),
    #[error("cannot load library: {0}")]
    Library(#[from] lumenark_services::ServiceError),
}
