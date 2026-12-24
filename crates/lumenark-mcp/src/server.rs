//! The MCP server: read-only library tools over a Lumenark catalog.
//!
//! This is a *frontend* (ADR-011): it calls into `lumenark-services` and
//! `lumenark-catalog` and holds no domain logic of its own. Phase 1 exposes
//! only read-only tools, so no destructive operation is reachable via MCP.

use std::sync::Mutex;

use lumenark_catalog::Catalog;
use lumenark_core::{ImageId, PhotoFilter, Place};
use lumenark_services::Library;
use rmcp::{
    ErrorData, ServerHandler,
    handler::server::wrapper::{Json, Parameters},
    model::{Implementation, ServerCapabilities, ServerConfig},
    tool, tool_handler, tool_router,
};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::error::McpError;

/// The MCP server over one catalog.
pub struct LumenarkMcp {
    /// In-memory library state, for fast search and folder listing.
    library: Library,
    /// The catalog, for edit-graph access. rusqlite is Send but not Sync.
    catalog: Mutex<Catalog>,
}

impl LumenarkMcp {
    /// Open `catalog` and load its library into memory.
    pub fn new(catalog: Catalog) -> Result<Self, McpError> {
        let library = Library::load(&catalog)?;
        Ok(Self {
            library,
            catalog: Mutex::new(catalog),
        })
    }

    fn parse_id(id: &str) -> Result<ImageId, ErrorData> {
        let uuid = uuid::Uuid::parse_str(id).map_err(|e| {
            ErrorData::invalid_params(format!("invalid image id '{id}': {e}"), None)
        })?;
        Ok(ImageId(uuid))
    }
}

// ---------------------------------------------------------------------------
// Tool input / output types. Plain serde + JsonSchema, decoupled from core.
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchRequest {
    /// Text to match in the filename, keywords, title, caption, creator, copyright.
    #[schemars(description = "Text to match in filename, keywords, title, caption")]
    pub query: Option<String>,
    /// Minimum star rating, 0–5.
    #[schemars(description = "Minimum star rating (0-5)")]
    pub min_rating: Option<u8>,
    /// Maximum number of results to return.
    #[schemars(description = "Maximum number of results (default 50, capped at 200)")]
    pub limit: Option<u32>,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImageSummary {
    pub id: String,
    pub filename: String,
    pub rating: u8,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct SearchResponse {
    /// The matching images, up to the requested limit.
    pub images: Vec<ImageSummary>,
    /// Total number of matches before the limit.
    pub total: usize,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetImageRequest {
    /// The image's UUID.
    #[schemars(description = "The image UUID, as returned by library_search")]
    pub id: String,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ImageDetail {
    pub id: String,
    pub filename: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub format: String,
    pub rating: u8,
    pub label: Option<String>,
    pub flag: String,
    pub captured_at: Option<String>,
    /// 0 for the first catalog entry of a file, 1+ for virtual copies.
    pub variant: u32,
    /// Number of adjustment layers in the edit graph.
    pub layer_count: usize,
    /// Number of spot repairs in the edit graph.
    pub repair_count: usize,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct FolderInfo {
    pub id: i64,
    pub name: String,
    pub parent_id: Option<i64>,
    /// True for a smart folder (rule-based) and for a plain virtual folder.
    pub is_smart: bool,
    /// True for a top-level project.
    pub is_project: bool,
}

#[derive(Debug, Serialize, JsonSchema)]
pub struct ListFoldersResponse {
    pub folders: Vec<FolderInfo>,
}

// ---------------------------------------------------------------------------
// Tools
// ---------------------------------------------------------------------------

#[tool_router]
impl LumenarkMcp {
    /// Search the library by text and minimum rating.
    #[tool(
        name = "library_search",
        description = "Search the photo library by text and minimum star rating. Returns matching image ids and summary metadata."
    )]
    fn library_search(
        &self,
        Parameters(SearchRequest {
            query,
            min_rating,
            limit,
        }): Parameters<SearchRequest>,
    ) -> Json<SearchResponse> {
        let filter = PhotoFilter {
            text: query.unwrap_or_default(),
            min_rating: min_rating.unwrap_or(0).min(5),
            ..PhotoFilter::default()
        };
        let ids = self.library.photos(Place::AllPhotos, &filter);
        let total = ids.len();
        let limit = limit.unwrap_or(50).clamp(1, 200) as usize;
        let images = ids
            .iter()
            .take(limit)
            .filter_map(|id| self.library.image(*id))
            .map(|image| ImageSummary {
                id: image.id.to_string(),
                filename: image.filename.clone(),
                rating: image.rating,
                width: image.width,
                height: image.height,
            })
            .collect();
        Json(SearchResponse { images, total })
    }

    /// Get metadata and the edit-graph summary for one image.
    #[tool(
        name = "library_get_image",
        description = "Get metadata and the edit-graph summary (layer and repair counts) for one image by UUID."
    )]
    fn library_get_image(
        &self,
        Parameters(GetImageRequest { id }): Parameters<GetImageRequest>,
    ) -> Result<Json<ImageDetail>, ErrorData> {
        let image_id = Self::parse_id(&id)?;
        let catalog = self
            .catalog
            .lock()
            .map_err(|_| ErrorData::internal_error("catalog lock poisoned", None))?;
        let (image, graph) = catalog
            .get_image(image_id)
            .map_err(|e| ErrorData::invalid_params(format!("image not found: {e}"), None))?;
        Ok(Json(ImageDetail {
            id: image.id.to_string(),
            filename: image.filename.clone(),
            path: image.path.display().to_string(),
            width: image.width,
            height: image.height,
            format: format!("{:?}", image.format).to_lowercase(),
            rating: image.rating,
            label: image.label.map(|l| l.as_str().to_string()),
            flag: flag_name(image.flag).to_string(),
            captured_at: image.captured_at.map(|t| t.to_string()),
            variant: image.variant,
            layer_count: graph.layers.len(),
            repair_count: graph.repairs.len(),
        }))
    }

    /// List all virtual folders, smart folders, and projects.
    #[tool(
        name = "library_list_folders",
        description = "List all virtual folders, smart folders, and projects in the library."
    )]
    fn library_list_folders(&self) -> Json<ListFoldersResponse> {
        let folders = self
            .library
            .folders()
            .iter()
            .map(|folder| FolderInfo {
                id: folder.id.0,
                name: folder.name.clone(),
                parent_id: folder.parent.map(|p| p.0),
                is_smart: folder.rule.is_some(),
                is_project: folder.is_project,
            })
            .collect();
        Json(ListFoldersResponse { folders })
    }
}

#[tool_handler]
impl ServerHandler for LumenarkMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_server_info(Implementation::new(
                "lumenark-mcp",
                env!("CARGO_PKG_VERSION"),
            ))
            .with_instructions("Read-only access to a Lumenark photo catalog. Search the library, inspect images, and list folders.")
    }
}

/// Display name of a pick/reject flag.
fn flag_name(flag: lumenark_core::Flag) -> &'static str {
    match flag {
        lumenark_core::Flag::Pick => "pick",
        lumenark_core::Flag::Reject => "reject",
        lumenark_core::Flag::None => "none",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::{ImageFormat, ImageRef};
    use std::collections::HashSet;

    /// Build a server over an in-memory catalog with the named photos.
    /// `ratings` sets the rating of each photo, in order.
    fn test_server(names: &[&str], ratings: &[u8]) -> (LumenarkMcp, Vec<ImageId>) {
        let catalog = Catalog::in_memory().unwrap();
        let mut ids = Vec::new();
        for name in names {
            let path = format!("/photos/{name}").into();
            let image = ImageRef::new(path, 60, 40, ImageFormat::Jpeg, String::new());
            catalog.insert_image(&image).unwrap();
            ids.push(image.id);
        }
        for (id, rating) in ids.iter().zip(ratings) {
            catalog.set_rating(&[*id], *rating).unwrap();
        }
        let server = LumenarkMcp::new(catalog).unwrap();
        (server, ids)
    }

    fn search(
        server: &LumenarkMcp,
        query: Option<&str>,
        min_rating: Option<u8>,
        limit: Option<u32>,
    ) -> SearchResponse {
        let Json(response) = server.library_search(Parameters(SearchRequest {
            query: query.map(str::to_string),
            min_rating,
            limit,
        }));
        response
    }

    fn result_ids(response: &SearchResponse) -> HashSet<String> {
        response.images.iter().map(|i| i.id.clone()).collect()
    }

    #[test]
    fn test_search_returns_all() {
        let (server, ids) = test_server(&["a.jpg", "b.jpg", "c.jpg"], &[0, 0, 0]);
        let response = search(&server, None, None, None);
        assert_eq!(response.total, 3);
        let expected: HashSet<String> = ids.iter().map(|id| id.to_string()).collect();
        assert_eq!(result_ids(&response), expected);
    }

    #[test]
    fn test_search_filters_by_min_rating() {
        let (server, ids) = test_server(&["a.jpg", "b.jpg", "c.jpg"], &[5, 2, 4]);
        let response = search(&server, None, Some(4), None);
        assert_eq!(response.total, 2);
        let expected: HashSet<String> = [ids[0].to_string(), ids[2].to_string()].into();
        assert_eq!(result_ids(&response), expected);
    }

    #[test]
    fn test_search_filters_by_text() {
        let (server, ids) = test_server(&["sunset.jpg", "portrait.jpg", "sunrise.jpg"], &[0, 0, 0]);
        let response = search(&server, Some("sun"), None, None);
        assert_eq!(response.total, 2);
        let expected: HashSet<String> = [ids[0].to_string(), ids[2].to_string()].into();
        assert_eq!(result_ids(&response), expected);
    }

    #[test]
    fn test_search_respects_limit() {
        let (server, _ids) = test_server(&["a.jpg", "b.jpg", "c.jpg"], &[0, 0, 0]);
        let response = search(&server, None, None, Some(2));
        assert_eq!(response.total, 3, "total is before the limit");
        assert_eq!(response.images.len(), 2, "only limit images returned");
    }

    #[test]
    fn test_get_image_returns_metadata_and_graph_summary() {
        let (server, ids) = test_server(&["a.jpg"], &[4]);
        let Json(detail) = server
            .library_get_image(Parameters(GetImageRequest {
                id: ids[0].to_string(),
            }))
            .unwrap();
        assert_eq!(detail.id, ids[0].to_string());
        assert_eq!(detail.filename, "a.jpg");
        assert_eq!(detail.rating, 4);
        assert_eq!(detail.width, 60);
        assert_eq!(detail.height, 40);
        assert_eq!(detail.variant, 0);
        assert_eq!(detail.layer_count, 0, "no layers on a fresh image");
        assert_eq!(detail.repair_count, 0);
        assert_eq!(detail.flag, "none");
        assert_eq!(detail.label, None);
    }

    #[test]
    fn test_get_image_rejects_invalid_uuid() {
        let (server, _ids) = test_server(&["a.jpg"], &[0]);
        let result = server.library_get_image(Parameters(GetImageRequest {
            id: "not-a-uuid".into(),
        }));
        assert!(result.is_err(), "invalid UUID must be an error");
    }

    #[test]
    fn test_get_image_rejects_unknown_id() {
        let (server, _ids) = test_server(&["a.jpg"], &[0]);
        let result = server.library_get_image(Parameters(GetImageRequest {
            id: ImageId::new().to_string(), // valid UUID, not in catalog
        }));
        assert!(result.is_err(), "unknown image must be an error");
    }

    #[test]
    fn test_list_folders_includes_projects_and_smart() {
        let catalog = Catalog::in_memory().unwrap();
        catalog.create_folder(None, "Trips").unwrap();
        catalog.create_project("Wedding").unwrap();
        let server = LumenarkMcp::new(catalog).unwrap();
        let Json(response) = server.library_list_folders();
        assert_eq!(response.folders.len(), 2);
        let trips = response.folders.iter().find(|f| f.name == "Trips").unwrap();
        assert!(!trips.is_project);
        assert!(!trips.is_smart);
        assert_eq!(trips.parent_id, None);
        let wedding = response
            .folders
            .iter()
            .find(|f| f.name == "Wedding")
            .unwrap();
        assert!(wedding.is_project);
    }

    #[test]
    fn test_list_folders_empty() {
        let (server, _ids) = test_server(&[], &[]);
        let Json(response) = server.library_list_folders();
        assert!(response.folders.is_empty());
    }
}
