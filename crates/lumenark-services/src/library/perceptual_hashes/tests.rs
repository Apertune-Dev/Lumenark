use std::sync::Mutex;

use image::{Rgb, RgbImage};
use lumenark_core::ImageFormat;
use tempfile::TempDir;

use super::*;

struct Setup {
    dir: TempDir,
    catalog: Catalog,
}

/// A photo with enough content. Each number gives another one.
fn picture(number: u32) -> RgbImage {
    RgbImage::from_fn(160, 100, |x, y| {
        let value = |a: u32, b: u32| ((x * x / a + y * b + x * y / (30 + number * 7)) % 256) as u8;
        Rgb([value(50 + number, 2), value(80, 1 + number), value(30, 3)])
    })
}

impl Setup {
    fn new() -> Self {
        Self {
            dir: tempfile::tempdir().unwrap(),
            catalog: Catalog::in_memory().unwrap(),
        }
    }

    fn path(&self, name: &str) -> PathBuf {
        self.dir.path().join(name)
    }

    /// Add a file to the library.
    fn add(&self, name: &str) -> ImageRef {
        let path = self.path(name);
        let format = ImageFormat::from_extension(name.rsplit_once('.').unwrap().1).unwrap();
        let hash = compute_file_hash(&path).unwrap();
        let image = ImageRef::new(path, 160, 100, format, hash);
        self.catalog.insert_image(&image).unwrap();
        image
    }

    fn add_picture(&self, name: &str, number: u32) -> ImageRef {
        picture(number).save(self.path(name)).unwrap();
        self.add(name)
    }

    fn run_with(&self, progress: &ImportProgress) -> PerceptualHashReport {
        let photos = self.catalog.list_images().unwrap();
        calculate_perceptual_hashes(&self.catalog, &photos, progress).unwrap()
    }

    fn run(&self) -> PerceptualHashReport {
        self.run_with(&ImportProgress::default())
    }

    fn hash(&self, image: &ImageRef) -> Option<Option<PerceptualHash>> {
        let hashes = self.catalog.perceptual_hashes().unwrap();
        hashes.get(&image.file_hash).copied()
    }
}

#[test]
fn test_each_content_is_calculated_once() {
    let setup = Setup::new();
    let first = setup.add_picture("a.png", 1);
    let other = setup.add_picture("b.png", 2);
    setup.catalog.create_variant(first.id).unwrap();
    std::fs::copy(&first.path, setup.path("same.png")).unwrap();
    setup.add("same.png");

    let progress = ImportProgress::default();
    let report = setup.run_with(&progress);
    let expected = PerceptualHashReport {
        calculated: 2,
        ..PerceptualHashReport::default()
    };
    assert_eq!(report, expected);
    assert_eq!(progress.files(), (2, 2));
    let hash = setup.hash(&first).unwrap().unwrap();
    assert_ne!(Some(Some(hash)), setup.hash(&other));

    // Only new photos are calculated the next time. A smaller one is similar.
    assert_eq!(setup.run(), PerceptualHashReport::default());
    let small = image::imageops::thumbnail(&picture(1), 80, 50);
    small.save(setup.path("small.jpg")).unwrap();
    let small = setup.add("small.jpg");
    assert_eq!(setup.run().calculated, 1);
    let small = setup.hash(&small).unwrap().unwrap();
    assert!(small.similar_distance(&hash.orientations()).is_some());
}

/// The hash is the one of the photo without edits.
#[test]
fn test_edits_do_not_count() {
    let setup = Setup::new();
    let image = setup.add_picture("a.png", 1);
    let mut graph = EditGraph::new(image.id);
    graph.geometry.size = [0.5, 0.5];
    setup.catalog.update_edit_graph(image.id, &graph).unwrap();
    setup.run();
    let expected = perceptual_hash(&image::DynamicImage::from(picture(1)).into_rgba8().into());
    assert_eq!(setup.hash(&image), Some(expected));
}

#[test]
fn test_photo_without_content_is_not_tried_again() {
    let setup = Setup::new();
    RgbImage::new(100, 60)
        .save(setup.path("black.png"))
        .unwrap();
    let black = setup.add("black.png");
    assert_eq!(setup.run().calculated, 1);
    assert_eq!(setup.hash(&black), Some(None));
    assert_eq!(setup.run(), PerceptualHashReport::default());
}

#[test]
fn test_files_with_problems() {
    let setup = Setup::new();
    let missing = setup.add_picture("missing.png", 1);
    std::fs::remove_file(&missing.path).unwrap();
    std::fs::write(setup.path("damaged.jpg"), b"no photo").unwrap();
    let damaged = setup.add("damaged.jpg");
    let changed = setup.add_picture("changed.png", 2);
    picture(3).save(&changed.path).unwrap();
    std::fs::write(setup.path("video.mp4"), b"video").unwrap();
    let video = setup.add("video.mp4");
    let good = setup.add_picture("good.png", 4);

    let report = setup.run();
    assert_eq!((report.calculated, report.missing), (1, 1));
    let failed: Vec<_> = report.failed.iter().map(|file| &file.path).collect();
    assert_eq!(failed, [&changed.path, &damaged.path]);
    assert!(setup.hash(&good).is_some());
    for image in [&missing, &damaged, &changed, &video] {
        assert_eq!(setup.hash(image), None, "{}", image.filename);
    }

    // The missing file is back, and so is the content of the changed one.
    picture(1).save(&missing.path).unwrap();
    picture(2).save(&changed.path).unwrap();
    let report = setup.run();
    assert_eq!(
        (report.calculated, report.missing, report.failed.len()),
        (2, 0, 1)
    );
}

/// Another file with the same content is used if the first one is gone.
#[test]
fn test_identical_file_replaces_a_missing_one() {
    let setup = Setup::new();
    let first = setup.add_picture("a.png", 1);
    std::fs::copy(&first.path, setup.path("same.png")).unwrap();
    let same = setup.add("same.png");
    for path in [&first.path, &same.path] {
        let content = std::fs::read(path).unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!(setup.run().calculated, 1);
        std::fs::write(path, content).unwrap();
        // Calculate it again for the next round.
        setup.catalog.delete_images(&[first.id, same.id]).unwrap();
        setup.catalog.insert_image(&first).unwrap();
        setup.catalog.insert_image(&same).unwrap();
        assert_eq!(setup.hash(&first), None);
    }
}

#[test]
fn test_cancelled_work_continues() {
    let setup = Setup::new();
    for number in 0..12 {
        setup.add_picture(&format!("{number}.png"), number);
    }
    let progress = ImportProgress::default();
    progress.cancel();
    let report = setup.run_with(&progress);
    assert!(report.is_cancelled);
    assert_eq!(report.calculated, 0);

    // Cancel it in the middle.
    let progress = ImportProgress::default();
    let started = Mutex::new(0);
    let hash = |renderer: &Renderer, file: &File| {
        // Locked until it is cancelled. Otherwise, the other threads could finish everything.
        let mut started = started.lock().unwrap();
        *started += 1;
        if *started == 3 {
            progress.cancel();
        }
        drop(started);
        hash_first(renderer, file)
    };
    let photos = setup.catalog.list_images().unwrap();
    let report = calculate_with(&setup.catalog, &photos, &progress, &hash).unwrap();
    assert!(report.is_cancelled);
    // The other threads finish the photo that they have.
    assert!((3..3 + MAX_WORKERS).contains(&report.calculated));
    let stored = setup.catalog.perceptual_hashes().unwrap().len();
    assert_eq!(stored, report.calculated);
    assert_eq!(setup.run().calculated, 12 - stored);
}
