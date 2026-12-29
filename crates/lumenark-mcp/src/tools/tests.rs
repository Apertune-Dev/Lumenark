//! Tests of the tools. What several of them need is here.

use std::path::PathBuf;

use image::{Rgba, RgbaImage};
use lumenark_core::{CameraInfo, EditGraph, ImageFormat, ImageId, ImageRef, compute_file_hash};
use rmcp::ErrorData;
use rmcp::handler::server::wrapper::{Json, Parameters};

use crate::dto::{MutationResponse, SetRatingRequest};
use crate::server::LumenarkMcp;
use crate::settings::McpOptions;

mod ai;
mod audit;
mod develop;
mod imports;
mod library;
mod settings;

fn test_server(names: &[&str]) -> (LumenarkMcp, Vec<ImageId>) {
    let (catalog, ids) = test_catalog(names);
    let server = LumenarkMcp::new(catalog).unwrap();
    server.use_cpu_renderer();
    (server, ids)
}

fn test_server_with_options(names: &[&str], options: McpOptions) -> (LumenarkMcp, Vec<ImageId>) {
    let (catalog, ids) = test_catalog(names);
    let server = LumenarkMcp::with_options(catalog, options).unwrap();
    server.use_cpu_renderer();
    (server, ids)
}

fn test_catalog(names: &[&str]) -> (lumenark_catalog::Catalog, Vec<ImageId>) {
    let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
    let mut ids = Vec::new();
    for name in names {
        let image = ImageRef::new(
            format!("/photos/{name}").into(),
            60,
            40,
            ImageFormat::Jpeg,
            String::new(),
        );
        catalog.insert_image(&image).unwrap();
        ids.push(image.id);
    }
    (catalog, ids)
}

fn real_server(
    read_only: bool,
    change_second: bool,
) -> (tempfile::TempDir, LumenarkMcp, Vec<ImageId>, Vec<PathBuf>) {
    let dir = tempfile::tempdir().unwrap();
    let catalog = lumenark_catalog::Catalog::in_memory().unwrap();
    let mut ids = Vec::new();
    let mut paths = Vec::new();
    for (index, name) in ["a.png", "b.png"].into_iter().enumerate() {
        let path = dir.path().join(name);
        let shade = 80 + index as u8 * 40;
        RgbaImage::from_pixel(1000, 500, Rgba([shade, 120, 140, 255]))
            .save(&path)
            .unwrap();
        let hash = compute_file_hash(&path).unwrap();
        let mut image = ImageRef::new(path.clone(), 1000, 500, ImageFormat::Png, hash);
        if index == 0 {
            image.camera = Some(CameraInfo {
                maker: Some("Canon".into()),
                model: Some("EOS R5".into()),
                lens: Some("RF 50mm f/1.2L".into()),
            });
        }
        let id = image.id;
        let mut graph = EditGraph::new(id);
        if index == 0 {
            graph.base.light.exposure = 0.5;
        }
        catalog.insert_image_with_graph(&image, &graph).unwrap();
        ids.push(id);
        paths.push(path);
    }
    if change_second {
        RgbaImage::from_pixel(1000, 500, Rgba([1, 2, 3, 255]))
            .save(&paths[1])
            .unwrap();
    }
    let server = LumenarkMcp::with_options(
        catalog,
        McpOptions {
            read_only,
            ..McpOptions::default()
        },
    )
    .unwrap();
    server.use_cpu_renderer();
    (dir, server, ids, paths)
}

fn string_ids(ids: &[ImageId]) -> Vec<String> {
    ids.iter().map(ToString::to_string).collect()
}

fn set_rating(
    server: &LumenarkMcp,
    id: ImageId,
    rating: u8,
) -> Result<Json<MutationResponse>, ErrorData> {
    server.library_set_rating(Parameters(SetRatingRequest {
        ids: vec![id.to_string()],
        rating,
    }))
}

fn expect_error<T>(result: Result<T, ErrorData>) -> ErrorData {
    match result {
        Err(error) => error,
        Ok(_) => panic!("operation must fail"),
    }
}

fn assert_in_order(detail: &str, fields: &[&str]) {
    let mut offset = 0;
    for field in fields {
        let Some(relative) = detail[offset..].find(field) else {
            panic!("{field:?} is missing or out of order in {detail}");
        };
        offset += relative + field.len();
    }
}
