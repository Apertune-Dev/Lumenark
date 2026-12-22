//! End-to-end tests of the open → edit → export workflow.

#![allow(clippy::unwrap_used)] // clippy.toml only exempts #[test] functions

use std::path::{Path, PathBuf};

use image::{Rgba, RgbaImage};
use lumenark_catalog::Catalog;
use lumenark_core::EditGraph;
use lumenark_services::{Renderer, ServiceError, export_image, open_image};

fn write_png(dir: &Path, name: &str) -> PathBuf {
    let path = dir.join(name);
    RgbaImage::from_pixel(4, 4, Rgba([255, 255, 255, 255]))
        .save(&path)
        .unwrap();
    path
}

#[test]
fn edits_are_restored_and_exported_without_touching_the_original() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_png(dir.path(), "a.png");
    let before = std::fs::read(&source).unwrap();
    let catalog = Catalog::in_memory().unwrap();

    let mut session = open_image(Some(&catalog), &Renderer::cpu(), &source).unwrap();
    session.set_exposure(-1.0);
    session.save(&catalog).unwrap();

    let reopened = open_image(Some(&catalog), &Renderer::cpu(), &source).unwrap();
    assert_eq!(reopened.graph().base.exposure, -1.0);
    assert_eq!(catalog.count().unwrap(), 1);

    let output = dir.path().join("out.png");
    export_image(Some(&catalog), &Renderer::cpu(), &reopened, &output, 90).unwrap();
    let exported = image::open(&output).unwrap().to_rgba8();
    assert_eq!(exported.get_pixel(0, 0), &Rgba([188, 188, 188, 255]));
    assert_eq!(std::fs::read(&source).unwrap(), before);

    // Exporting again over a previous export is allowed.
    export_image(Some(&catalog), &Renderer::cpu(), &reopened, &output, 90).unwrap();
}

#[test]
fn export_refuses_to_overwrite_originals() {
    let dir = tempfile::tempdir().unwrap();
    let a = write_png(dir.path(), "a.png");
    let b = write_png(dir.path(), "b.png");
    let before = std::fs::read(&a).unwrap();
    let catalog = Catalog::in_memory().unwrap();

    open_image(Some(&catalog), &Renderer::cpu(), &b).unwrap();
    let mut session = open_image(Some(&catalog), &Renderer::cpu(), &a).unwrap();
    session.set_exposure(-1.0);
    session.save(&catalog).unwrap();

    std::fs::create_dir(dir.path().join("sub")).unwrap();
    let alias = dir.path().join("sub").join("..").join("a.png");

    for (catalog, destination) in [
        (Some(&catalog), &a),
        (Some(&catalog), &alias),
        (Some(&catalog), &b),
        (None, &a),
        (None, &alias),
    ] {
        let result = export_image(catalog, &Renderer::cpu(), &session, destination, 90);
        assert!(
            matches!(result, Err(ServiceError::WouldOverwriteOriginal(_))),
            "{} was not protected",
            destination.display()
        );
    }
    assert_eq!(std::fs::read(&a).unwrap(), before);
    assert_eq!(std::fs::read(&b).unwrap(), before);
}

#[cfg(unix)]
#[test]
fn export_refuses_symlink_to_original() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_png(dir.path(), "a.png");
    let link = dir.path().join("link.png");
    std::os::unix::fs::symlink(&source, &link).unwrap();

    let session = open_image(None, &Renderer::cpu(), &source).unwrap();
    let result = export_image(None, &Renderer::cpu(), &session, &link, 90);
    assert!(matches!(
        result,
        Err(ServiceError::WouldOverwriteOriginal(_))
    ));
}

#[test]
fn unreadable_edits_fail_instead_of_opening_a_partial_session() {
    let dir = tempfile::tempdir().unwrap();
    let source = write_png(dir.path(), "a.png");
    let db = dir.path().join("test.lumcat");
    let catalog = Catalog::create(&db).unwrap();
    let id = open_image(Some(&catalog), &Renderer::cpu(), &source)
        .unwrap()
        .image_ref()
        .id;

    // A NaN exposure serializes to null, which cannot be loaded back.
    let mut graph = EditGraph::new(id);
    graph.base.exposure = f32::NAN;
    catalog.update_edit_graph(id, &graph).unwrap();

    let result = open_image(Some(&catalog), &Renderer::cpu(), &source);
    assert!(matches!(result, Err(ServiceError::Catalog(_))));
}

#[test]
fn unsupported_format_is_not_added_to_the_catalog() {
    let catalog = Catalog::in_memory().unwrap();
    let result = open_image(Some(&catalog), &Renderer::cpu(), Path::new("/photos/a.cr3"));
    assert!(matches!(result, Err(ServiceError::Image(_))));
    assert_eq!(catalog.count().unwrap(), 0);
}
