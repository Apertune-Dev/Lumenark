//! Async, side-effect-free preview rendering and MCP binary responses.

use std::sync::Arc;

use base64::{Engine as _, engine::general_purpose::STANDARD};
use lumenark_catalog::{CatalogError, bounded_audit_text};
use lumenark_core::ImageId;
use lumenark_image::{GpuRenderer, Renderer};
use lumenark_services::{
    DEFAULT_JPEG_QUALITY, DEFAULT_PREVIEW_EDGE, EncodedPreview, FoundMask, MAX_PREVIEW_BYTES,
    MAX_PREVIEW_EDGE, MAX_THUMBNAIL_BYTES, MaskSearch, PreviewFormat, PreviewJob, PreviewOptions,
    ServiceError, THUMBNAIL_SIZE,
};
use rmcp::{
    ErrorData,
    model::{
        CallToolResult, ContentBlock, ReadResourceResponse, ReadResourceResult, ResourceContents,
    },
};
use serde_json::json;

use crate::dto::{DevelopRenderRequest, RenderRequestError, SearchItemError, SearchThumbnail};
use crate::server::{LumenarkMcp, McpState};
use crate::transport::{THUMBNAIL_FRAME_BUDGET, TOOL_FRAME_BUDGET};

const MAX_ID_CHARS: usize = 128;
pub(crate) const MAX_URI_CHARS: usize = 512;
const MAX_ERROR_CHARS: usize = 1_024;
const METADATA_RESERVE: usize = 64 * 1024;
pub(crate) const SEARCH_THUMBNAIL_BYTES: usize = 64 * 1024;
const SEARCH_ERROR_KIND_CHARS: usize = 64;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum PreviewKind {
    Tool,
    Thumbnail,
}

impl PreviewKind {
    fn max_bytes(self) -> usize {
        match self {
            Self::Tool => MAX_PREVIEW_BYTES,
            Self::Thumbnail => MAX_THUMBNAIL_BYTES,
        }
    }

    fn frame_budget(self) -> usize {
        match self {
            Self::Tool => TOOL_FRAME_BUDGET,
            Self::Thumbnail => THUMBNAIL_FRAME_BUDGET,
        }
    }
}

fn bounded(message: impl AsRef<str>) -> String {
    bounded_audit_text(message.as_ref(), MAX_ERROR_CHARS)
}

fn invalid_kind(kind: &'static str, message: impl AsRef<str>) -> ErrorData {
    ErrorData::invalid_params(bounded(message), Some(json!({"kind": kind})))
}

fn internal_kind(kind: &'static str, message: impl AsRef<str>) -> ErrorData {
    ErrorData::internal_error(bounded(message), Some(json!({"kind": kind})))
}

pub(crate) fn search_item_error(error: ErrorData) -> SearchItemError {
    let kind = error
        .data
        .as_ref()
        .and_then(|data| data.get("kind"))
        .and_then(serde_json::Value::as_str)
        .unwrap_or("render_failed");
    SearchItemError {
        kind: bounded_audit_text(kind, SEARCH_ERROR_KIND_CHARS),
        message: bounded(error.message.as_ref()),
    }
}

fn invalid_image_id() -> ErrorData {
    invalid_kind("invalid_image_id", "invalid image ID")
}

pub(crate) fn invalid_resource_uri() -> ErrorData {
    invalid_kind(
        "invalid_resource_uri",
        "invalid or oversized image resource URI",
    )
}

fn invalid_options(message: impl AsRef<str>) -> ErrorData {
    invalid_kind("invalid_render_options", message)
}

fn image_not_found(kind: PreviewKind) -> ErrorData {
    let data = Some(json!({"kind": "image_not_found"}));
    match kind {
        PreviewKind::Tool => ErrorData::invalid_params("image not found", data),
        PreviewKind::Thumbnail => ErrorData::resource_not_found("image resource not found", data),
    }
}

fn response_too_large(actual: u64, limit: u64) -> ErrorData {
    ErrorData::internal_error(
        format!("preview response is too large: {actual} exceeds the {limit} limit"),
        Some(json!({
            "kind": "response_too_large",
            "actual": actual,
            "limit": limit,
        })),
    )
}

fn render_service_error(error: ServiceError) -> ErrorData {
    match error {
        ServiceError::DifferentFile(_) => internal_kind(
            "source_changed",
            "the source hash or dimensions changed; reimport the photo before rendering",
        ),
        ServiceError::PreviewTooLarge { actual, limit } => {
            response_too_large(actual as u64, limit as u64)
        }
        ServiceError::InvalidParameter(message) => invalid_options(message),
        ServiceError::NoSky | ServiceError::NoPeople | ServiceError::NoSubject => {
            invalid_kind("nothing_found", error.to_string())
        }
        other => internal_kind("render_failed", other.to_string()),
    }
}

fn render_catalog_error(error: CatalogError) -> ErrorData {
    internal_kind("render_failed", error.to_string())
}

fn parse_render_id(id: &str) -> Result<ImageId, ErrorData> {
    if id.is_empty() || id.chars().count() > MAX_ID_CHARS {
        return Err(invalid_image_id());
    }
    LumenarkMcp::parse_id(id).map_err(|_| invalid_image_id())
}

fn parse_options(request: &DevelopRenderRequest) -> Result<PreviewOptions, ErrorData> {
    let max_edge = request.max_edge.unwrap_or(DEFAULT_PREVIEW_EDGE);
    if !(1..=MAX_PREVIEW_EDGE).contains(&max_edge) {
        return Err(invalid_options(format!(
            "max_edge must be between 1 and {MAX_PREVIEW_EDGE}"
        )));
    }
    let format = match request.format.as_deref().unwrap_or("jpeg") {
        "jpeg" | "jpg" => PreviewFormat::Jpeg,
        "png" => PreviewFormat::Png,
        _ => {
            return Err(invalid_options("format must be 'jpeg', 'jpg', or 'png'"));
        }
    };
    if format == PreviewFormat::Png && request.quality.is_some() {
        return Err(invalid_options("quality is only valid for JPEG"));
    }
    let quality = request.quality.unwrap_or(DEFAULT_JPEG_QUALITY);
    if !(1..=100).contains(&quality) {
        return Err(invalid_options("quality must be between 1 and 100"));
    }
    Ok(PreviewOptions::new(max_edge, format, quality))
}

fn preview_job(
    state: &McpState,
    id: ImageId,
    options: PreviewOptions,
    kind: PreviewKind,
) -> Result<PreviewJob, ErrorData> {
    let (image, graph) = match state.catalog.get_image(id) {
        Ok(snapshot) => snapshot,
        Err(CatalogError::ImageNotFound(_)) => return Err(image_not_found(kind)),
        Err(error) => return Err(render_catalog_error(error)),
    };
    PreviewJob::new(image, graph, options).map_err(render_service_error)
}

pub(crate) fn search_preview_job(state: &McpState, id: ImageId) -> Result<PreviewJob, ErrorData> {
    let (image, graph) = state.catalog.get_image(id).map_err(render_catalog_error)?;
    PreviewJob::new(
        image,
        graph,
        PreviewOptions::thumbnail().with_max_bytes(SEARCH_THUMBNAIL_BYTES),
    )
    .map_err(render_service_error)
}

fn headless_renderer() -> Arc<Renderer> {
    match GpuRenderer::headless() {
        Ok(gpu) => Arc::new(Renderer::gpu(gpu)),
        Err(error) => {
            tracing::warn!(%error, "No headless GPU renderer; using the CPU");
            Arc::new(Renderer::cpu())
        }
    }
}

fn mime_type(format: PreviewFormat) -> &'static str {
    match format {
        PreviewFormat::Jpeg => "image/jpeg",
        PreviewFormat::Png => "image/png",
    }
}

fn encode_preview(
    preview: EncodedPreview,
    kind: PreviewKind,
) -> Result<(String, &'static str), ErrorData> {
    let (width, height, max_edge) = (preview.width, preview.height, preview.max_edge);
    if max_edge == 0 || max_edge > MAX_PREVIEW_EDGE {
        return Err(response_too_large(
            u64::from(max_edge),
            u64::from(MAX_PREVIEW_EDGE),
        ));
    }
    let pixels = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or_else(|| response_too_large(u64::MAX, u64::from(max_edge) * u64::from(max_edge)))?;
    let max_pixels = u64::from(max_edge) * u64::from(max_edge);
    if width.max(height) > max_edge || pixels > max_pixels {
        return Err(response_too_large(pixels, max_pixels));
    }
    if preview.bytes.len() > kind.max_bytes() {
        return Err(response_too_large(
            preview.bytes.len() as u64,
            kind.max_bytes() as u64,
        ));
    }
    let base64_len = base64::encoded_len(preview.bytes.len(), true)
        .ok_or_else(|| response_too_large(u64::MAX, kind.max_bytes() as u64))?;
    let max_base64_len = base64::encoded_len(kind.max_bytes(), true)
        .ok_or_else(|| internal_kind("render_failed", "base64 limit overflow"))?;
    let frame_estimate = base64_len
        .checked_add(METADATA_RESERVE)
        .ok_or_else(|| response_too_large(u64::MAX, kind.frame_budget() as u64))?;
    if base64_len > max_base64_len || frame_estimate > kind.frame_budget() {
        return Err(response_too_large(
            frame_estimate as u64,
            kind.frame_budget() as u64,
        ));
    }
    let data = STANDARD.encode(&preview.bytes);
    if data.len() != base64_len {
        return Err(internal_kind(
            "render_failed",
            "base64 length changed during encoding",
        ));
    }
    Ok((data, mime_type(preview.format)))
}

fn encode_search_thumbnail(preview: EncodedPreview) -> Result<SearchThumbnail, ErrorData> {
    if preview.format != PreviewFormat::Jpeg {
        return Err(internal_kind(
            "render_failed",
            "a search thumbnail was not encoded as JPEG",
        ));
    }
    let (width, height, max_edge) = (preview.width, preview.height, preview.max_edge);
    if width == 0 || height == 0 || max_edge == 0 || max_edge > THUMBNAIL_SIZE {
        return Err(response_too_large(
            u64::from(max_edge),
            u64::from(THUMBNAIL_SIZE),
        ));
    }
    let pixels = u64::from(width)
        .checked_mul(u64::from(height))
        .ok_or_else(|| {
            response_too_large(
                u64::MAX,
                u64::from(THUMBNAIL_SIZE) * u64::from(THUMBNAIL_SIZE),
            )
        })?;
    let max_pixels = u64::from(max_edge) * u64::from(max_edge);
    if width.max(height) > max_edge || pixels > max_pixels {
        return Err(response_too_large(pixels, max_pixels));
    }
    if preview.bytes.len() > SEARCH_THUMBNAIL_BYTES {
        return Err(response_too_large(
            preview.bytes.len() as u64,
            SEARCH_THUMBNAIL_BYTES as u64,
        ));
    }
    let base64_len = base64::encoded_len(preview.bytes.len(), true)
        .ok_or_else(|| response_too_large(u64::MAX, SEARCH_THUMBNAIL_BYTES as u64))?;
    let max_base64_len = base64::encoded_len(SEARCH_THUMBNAIL_BYTES, true)
        .ok_or_else(|| internal_kind("render_failed", "base64 limit overflow"))?;
    if base64_len > max_base64_len {
        return Err(response_too_large(base64_len as u64, max_base64_len as u64));
    }
    let data = STANDARD.encode(&preview.bytes);
    if data.len() != base64_len {
        return Err(internal_kind(
            "render_failed",
            "base64 length changed during encoding",
        ));
    }
    Ok(SearchThumbnail {
        data,
        mime_type: mime_type(preview.format).to_string(),
        width,
        height,
    })
}

fn image_tool_result(
    preview: EncodedPreview,
    kind: PreviewKind,
) -> Result<CallToolResult, ErrorData> {
    let (data, mime_type) = encode_preview(preview, kind)?;
    Ok(CallToolResult::success(vec![ContentBlock::image(
        data, mime_type,
    )]))
}

fn blob_resource(
    uri: String,
    preview: EncodedPreview,
    kind: PreviewKind,
) -> Result<ReadResourceResult, ErrorData> {
    let (data, mime_type) = encode_preview(preview, kind)?;
    Ok(ReadResourceResult::new(vec![
        ResourceContents::blob(data, uri).with_mime_type(mime_type),
    ]))
}

impl LumenarkMcp {
    async fn render_preview(&self, job: PreviewJob) -> Result<EncodedPreview, ErrorData> {
        let permit = Arc::clone(&self.render_permit);
        let renderer = Arc::clone(&self.renderer);
        #[cfg(test)]
        if let Some(events) = &self.render_waiting {
            let _ = events.send(());
        }
        let _permit = permit.acquire_owned().await.map_err(|error| {
            internal_kind(
                "render_join",
                format!("cannot acquire render permit: {error}"),
            )
        })?;
        let result = tokio::task::spawn_blocking(move || {
            let renderer = renderer.get_or_init(headless_renderer).clone();
            job.run(&renderer)
        })
        .await;
        match result {
            Ok(Ok(preview)) => Ok(preview),
            Ok(Err(error)) => Err(render_service_error(error)),
            Err(error) => Err(internal_kind(
                "render_join",
                format!("render task failed: {error}"),
            )),
        }
    }

    /// Find a mask on another thread. Never while something is rendered, because both need much memory.
    pub(crate) async fn find_mask(&self, search: MaskSearch) -> Result<FoundMask, ErrorData> {
        let permit = Arc::clone(&self.render_permit).acquire_owned().await;
        let _permit = permit.map_err(|error| internal_kind("render_join", error.to_string()))?;
        let renderer = Arc::clone(&self.renderer);
        let result = tokio::task::spawn_blocking(move || {
            let renderer = renderer.get_or_init(headless_renderer).clone();
            search.run(&renderer)
        });
        match result.await {
            Ok(found) => found.map_err(render_service_error),
            Err(error) => Err(internal_kind("render_join", error.to_string())),
        }
    }

    pub(crate) async fn render_tool(
        &self,
        request: DevelopRenderRequest,
    ) -> Result<CallToolResult, ErrorData> {
        if let Some(error) = &request.validation_error {
            return Err(match error {
                RenderRequestError::ImageId(message) => invalid_kind("invalid_image_id", message),
                RenderRequestError::Options(message) => invalid_options(message),
            });
        }
        let id = parse_render_id(&request.id)?;
        let options = parse_options(&request)?;
        let job = {
            let state = self.lock_state()?;
            preview_job(&state, id, options, PreviewKind::Tool)?
        };
        let preview = self.render_preview(job).await?;
        image_tool_result(preview, PreviewKind::Tool)
    }

    pub(crate) async fn render_search_thumbnail(
        &self,
        job: PreviewJob,
    ) -> Result<SearchThumbnail, ErrorData> {
        let preview = self.render_preview(job).await?;
        encode_search_thumbnail(preview)
    }

    async fn thumbnail_result(
        &self,
        uri: String,
        id: &str,
    ) -> Result<ReadResourceResult, ErrorData> {
        if uri.is_empty() || uri.chars().count() > MAX_URI_CHARS {
            return Err(invalid_resource_uri());
        }
        let id = parse_render_id(id)?;
        let job = {
            let state = self.lock_state()?;
            preview_job(
                &state,
                id,
                PreviewOptions::thumbnail(),
                PreviewKind::Thumbnail,
            )?
        };
        let preview = self.render_preview(job).await?;
        blob_resource(uri, preview, PreviewKind::Thumbnail)
    }

    pub(crate) async fn thumbnail_resource(
        &self,
        uri: String,
        id: &str,
    ) -> Result<ReadResourceResponse, ErrorData> {
        Ok(self.thumbnail_result(uri, id).await?.into())
    }

    #[cfg(test)]
    pub(crate) fn use_cpu_renderer(&self) {
        assert!(
            self.renderer.set(Arc::new(Renderer::cpu())).is_ok(),
            "test renderer must be injected before the first render"
        );
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use image::{Rgba, RgbaImage};
    use lumenark_core::{EditGraph, ImageFormat, ImageRef, Repair, RepairKind, compute_file_hash};
    use rmcp::model::ErrorCode;

    use super::*;
    use crate::normalize::decode_normalized_arguments;
    use crate::settings::McpOptions;

    fn expect_error<T>(result: Result<T, ErrorData>) -> ErrorData {
        match result {
            Err(error) => error,
            Ok(_) => panic!("operation must fail"),
        }
    }

    fn server_with_photo(read_only: bool) -> (tempfile::TempDir, LumenarkMcp, ImageId, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("photo.png");
        RgbaImage::from_pixel(1000, 500, Rgba([100, 120, 140, 255]))
            .save(&path)
            .unwrap();
        let hash = compute_file_hash(&path).unwrap();
        let image = ImageRef::new(path.clone(), 1000, 500, ImageFormat::Png, hash);
        let id = image.id;
        let mut graph = EditGraph::new(id);
        graph.base.light.exposure = 0.5;
        let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
        catalog.insert_image_with_graph(&image, &graph).unwrap();
        let server = LumenarkMcp::with_options(
            catalog,
            McpOptions {
                read_only,
                ..McpOptions::default()
            },
        )
        .unwrap();
        server.use_cpu_renderer();
        (dir, server, id, path)
    }

    fn request(id: ImageId, format: &str) -> DevelopRenderRequest {
        DevelopRenderRequest {
            id: id.to_string(),
            max_edge: Some(32),
            format: Some(format.to_string()),
            quality: None,
            validation_error: None,
        }
    }

    fn assert_kind(error: &ErrorData, kind: &str) {
        assert_eq!(
            error.data.as_ref().unwrap()["kind"],
            serde_json::json!(kind),
            "{error:?}"
        );
    }

    #[tokio::test]
    async fn tool_returns_native_jpeg_and_png_images() {
        let (_dir, server, id, _) = server_with_photo(false);
        for (format, mime, expected) in [
            ("jpeg", "image/jpeg", image::ImageFormat::Jpeg),
            ("png", "image/png", image::ImageFormat::Png),
        ] {
            let result = server.render_tool(request(id, format)).await.unwrap();
            let value = serde_json::to_value(&result).unwrap();
            assert_eq!(
                value.pointer("/content/0/type"),
                Some(&serde_json::json!("image"))
            );
            assert_eq!(
                value.pointer("/content/0/mimeType"),
                Some(&serde_json::json!(mime))
            );
            let data = value
                .pointer("/content/0/data")
                .and_then(serde_json::Value::as_str)
                .unwrap();
            let bytes = STANDARD.decode(data).unwrap();
            assert_eq!(STANDARD.encode(&bytes), data);
            assert_eq!(image::guess_format(&bytes).unwrap(), expected);
            let decoded = image::load_from_memory(&bytes).unwrap();
            assert_eq!((decoded.width(), decoded.height()), (32, 16));
        }
    }

    #[tokio::test]
    async fn tool_accepts_integral_json_number_forms() {
        let (_dir, server, id, _) = server_with_photo(false);
        let baseline = server
            .render_tool(DevelopRenderRequest {
                quality: Some(80),
                ..request(id, "jpeg")
            })
            .await
            .unwrap();
        let baseline = serde_json::to_value(&baseline).unwrap();

        for (max_edge, quality) in [
            ("32.0", "80.0"),
            ("3.2e1", "8e1"),
            ("32.0000000000000000", "80.0000000000000000"),
            ("32000e-3", "80e0"),
        ] {
            let literal = format!(r#"{{"id":"{id}","max_edge":{max_edge},"quality":{quality}}}"#);
            let request = serde_json::from_value(decode_normalized_arguments(&literal)).unwrap();
            let result = server.render_tool(request).await.unwrap();
            let result = serde_json::to_value(&result).unwrap();
            assert_eq!(
                result.pointer("/content/0/data"),
                baseline.pointer("/content/0/data")
            );
        }
    }

    #[tokio::test]
    async fn thumbnail_returns_a_jpeg_blob() {
        let (_dir, server, id, _) = server_with_photo(false);
        let uri = format!("lumenark://image/{id}/thumbnail");
        let response = server
            .thumbnail_result(uri.clone(), &id.to_string())
            .await
            .unwrap();
        let value = serde_json::to_value(&response).unwrap();
        let content = value
            .pointer("/contents/0")
            .unwrap_or_else(|| panic!("unexpected resource response: {value}"));
        assert_eq!(content["uri"], serde_json::json!(uri));
        assert_eq!(content["mimeType"], serde_json::json!("image/jpeg"));
        assert!(content.get("text").is_none());
        let blob = content["blob"].as_str().unwrap();
        let bytes = STANDARD.decode(blob).unwrap();
        assert_eq!(STANDARD.encode(&bytes), blob);
        assert_eq!(
            image::guess_format(&bytes).unwrap(),
            image::ImageFormat::Jpeg
        );
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (384, 192));
    }

    #[tokio::test]
    async fn render_validation_and_source_errors_have_stable_kinds() {
        let (_dir, server, id, path) = server_with_photo(false);
        let invalid_requests = [
            DevelopRenderRequest {
                format: Some("gif".to_string()),
                ..request(id, "jpeg")
            },
            DevelopRenderRequest {
                max_edge: Some(0),
                ..request(id, "jpeg")
            },
            DevelopRenderRequest {
                max_edge: Some(MAX_PREVIEW_EDGE + 1),
                ..request(id, "jpeg")
            },
            DevelopRenderRequest {
                quality: Some(0),
                ..request(id, "jpeg")
            },
            DevelopRenderRequest {
                quality: Some(101),
                ..request(id, "jpeg")
            },
            DevelopRenderRequest {
                format: Some("png".to_string()),
                quality: Some(80),
                ..request(id, "png")
            },
        ];
        for request in invalid_requests {
            let error = expect_error(server.render_tool(request).await);
            assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
            assert_kind(&error, "invalid_render_options");
        }
        for value in [
            serde_json::json!({"id": id, "quality": 256}),
            serde_json::json!({"id": id, "max_edge": -1}),
            serde_json::json!({"id": id, "format": "png", "quality": null}),
        ] {
            let request = serde_json::from_value(value).unwrap();
            let error = expect_error(server.render_tool(request).await);
            assert_eq!(error.code, ErrorCode::INVALID_PARAMS);
            assert_kind(&error, "invalid_render_options");
        }
        let mut object = serde_json::Map::new();
        object.insert("id".to_string(), serde_json::json!(id));
        object.insert("x".repeat(2048), serde_json::Value::Null);
        let huge_request = serde_json::from_value(serde_json::Value::Object(object)).unwrap();
        let error = expect_error(server.render_tool(huge_request).await);
        assert_kind(&error, "invalid_render_options");
        assert!(error.message.chars().count() <= 1024);

        let mut malformed = request(id, "jpeg");
        malformed.id = "not-a-uuid".to_string();
        let error = expect_error(server.render_tool(malformed).await);
        assert_kind(&error, "invalid_image_id");
        let unknown_id = ImageId::new();
        let error = expect_error(server.render_tool(request(unknown_id, "jpeg")).await);
        assert_kind(&error, "image_not_found");
        let uri = format!("lumenark://image/{unknown_id}/thumbnail");
        let error = expect_error(
            server
                .thumbnail_resource(uri, &unknown_id.to_string())
                .await,
        );
        assert_kind(&error, "image_not_found");
        let error = expect_error(
            server
                .thumbnail_resource("x".repeat(MAX_URI_CHARS + 1), &id.to_string())
                .await,
        );
        assert_kind(&error, "invalid_resource_uri");

        RgbaImage::from_pixel(1000, 500, Rgba([1, 2, 3, 255]))
            .save(&path)
            .unwrap();
        let error = expect_error(server.render_tool(request(id, "jpeg")).await);
        assert_eq!(error.code, ErrorCode::INTERNAL_ERROR);
        assert_kind(&error, "source_changed");

        std::fs::remove_file(&path).unwrap();
        let error = expect_error(server.render_tool(request(id, "jpeg")).await);
        assert_eq!(error.code, ErrorCode::INTERNAL_ERROR);
        assert_kind(&error, "render_failed");
    }

    #[tokio::test]
    async fn unrenderable_repairs_return_an_error_and_no_image() {
        let (_dir, server, id, _) = server_with_photo(false);
        {
            let state = server.lock_state().unwrap();
            let (_, mut graph) = state.catalog.get_image(id).unwrap();
            graph.repairs.push(Repair {
                kind: RepairKind::Heal,
                points: vec![[-0.5, 3.0]],
                radius: 0.02,
                softness: 0.2,
                offset: [0.0, 0.0],
            });
            state.catalog.update_edit_graph(id, &graph).unwrap();
        }

        let error = expect_error(server.render_tool(request(id, "png")).await);
        assert_eq!(error.code, ErrorCode::INTERNAL_ERROR);
        assert_kind(&error, "render_failed");
    }

    #[tokio::test]
    async fn read_only_rendering_leaves_audit_graph_and_original_unchanged() {
        let (_dir, server, id, path) = server_with_photo(true);
        let original = std::fs::read(&path).unwrap();
        server.render_tool(request(id, "png")).await.unwrap();
        let uri = format!("lumenark://image/{id}/thumbnail");
        server
            .thumbnail_resource(uri, &id.to_string())
            .await
            .unwrap();

        let state = server.lock_state().unwrap();
        assert!(state.catalog.list_audit(10).unwrap().is_empty());
        let (_, graph) = state.catalog.get_image(id).unwrap();
        assert_eq!(graph.base.light.exposure, 0.5);
        drop(state);
        assert_eq!(std::fs::read(&path).unwrap(), original);
    }

    #[tokio::test]
    async fn waiting_renders_release_state_and_share_one_permit() {
        let (_dir, mut server, id, _) = server_with_photo(false);
        let (events, mut received) = tokio::sync::mpsc::unbounded_channel();
        server.render_waiting = Some(Arc::new(events));
        let server = Arc::new(server);
        let permit = server.render_permit.clone().acquire_owned().await.unwrap();

        let first_server = Arc::clone(&server);
        let first =
            tokio::spawn(async move { first_server.render_tool(request(id, "jpeg")).await });
        tokio::time::timeout(std::time::Duration::from_secs(5), received.recv())
            .await
            .unwrap()
            .unwrap();
        assert!(server.lock_state().is_ok());

        let second_server = Arc::clone(&server);
        let second =
            tokio::spawn(async move { second_server.render_tool(request(id, "png")).await });
        tokio::time::timeout(std::time::Duration::from_secs(5), received.recv())
            .await
            .unwrap()
            .unwrap();
        assert!(!first.is_finished());
        assert!(!second.is_finished());
        assert!(server.lock_state().is_ok());

        drop(permit);
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            first.await.unwrap().unwrap();
            second.await.unwrap().unwrap();
        })
        .await
        .unwrap();
    }

    #[test]
    fn response_limit_is_rejected_before_base64_allocation() {
        let preview = EncodedPreview {
            bytes: vec![0; MAX_PREVIEW_BYTES + 1],
            format: PreviewFormat::Png,
            width: 1,
            height: 1,
            max_edge: 1,
        };
        let error = expect_error(encode_preview(preview, PreviewKind::Tool));
        assert_eq!(error.code, ErrorCode::INTERNAL_ERROR);
        assert_kind(&error, "response_too_large");
        assert_eq!(
            error.data.as_ref().unwrap()["actual"],
            serde_json::json!(MAX_PREVIEW_BYTES + 1)
        );
    }

    #[test]
    fn search_thumbnail_limit_and_format_are_rechecked() {
        let preview = EncodedPreview {
            bytes: vec![0; SEARCH_THUMBNAIL_BYTES + 1],
            format: PreviewFormat::Jpeg,
            width: 1,
            height: 1,
            max_edge: 1,
        };
        let error = expect_error(encode_search_thumbnail(preview));
        assert_kind(&error, "response_too_large");
        assert_eq!(
            error.data.as_ref().unwrap()["actual"],
            serde_json::json!(SEARCH_THUMBNAIL_BYTES + 1)
        );

        let preview = EncodedPreview {
            bytes: vec![0; 8],
            format: PreviewFormat::Jpeg,
            width: 2,
            height: 1,
            max_edge: 1,
        };
        let error = expect_error(encode_search_thumbnail(preview));
        assert_kind(&error, "response_too_large");

        let preview = EncodedPreview {
            bytes: vec![0; 8],
            format: PreviewFormat::Png,
            width: 1,
            height: 1,
            max_edge: 1,
        };
        let error = expect_error(encode_search_thumbnail(preview));
        assert_kind(&error, "render_failed");
    }

    #[test]
    fn encoded_preview_validation_verifies_actual_bytes_and_dimensions() {
        let dir = tempfile::tempdir().unwrap();
        let png_path = dir.path().join("actual.png");
        RgbaImage::from_pixel(2, 2, Rgba([1, 2, 3, 255]))
            .save(&png_path)
            .unwrap();
        let preview = EncodedPreview {
            bytes: std::fs::read(&png_path).unwrap(),
            format: PreviewFormat::Jpeg,
            width: 2,
            height: 2,
            max_edge: 2,
        };
        assert!(lumenark_services::validate_encoded_preview(&preview).is_err());

        let jpeg_path = dir.path().join("actual.jpg");
        image::RgbImage::from_pixel(2, 2, image::Rgb([10, 20, 30]))
            .save(&jpeg_path)
            .unwrap();
        let preview = EncodedPreview {
            bytes: std::fs::read(&jpeg_path).unwrap(),
            format: PreviewFormat::Jpeg,
            width: 1,
            height: 1,
            max_edge: 1,
        };
        assert!(lumenark_services::validate_encoded_preview(&preview).is_err());
    }
}
