//! Error type for the MCP server frontend.

/// Errors opening the catalog or loading the library.
#[derive(Debug, thiserror::Error)]
pub enum McpError {
    #[error("cannot open catalog: {0}")]
    Catalog(#[from] lumenark_catalog::CatalogError),
    #[error("cannot load library: {0}")]
    Library(#[from] lumenark_services::ServiceError),
    #[error("cannot back up the catalog, which this version has to update first: {0}")]
    Backup(#[source] lumenark_services::ServiceError),
    #[error("cannot access headless settings: {0}")]
    Io(#[from] std::io::Error),
    #[error("cannot parse headless settings: {0}")]
    Json(#[from] serde_json::Error),
    #[error("invalid headless settings: {0}")]
    Settings(String),
    #[error("cannot acquire headless server file ownership: {0}")]
    Lock(String),
    #[error("cannot load headless presets: {0}")]
    Presets(#[from] lumenark_services::PresetStoreError),
}
