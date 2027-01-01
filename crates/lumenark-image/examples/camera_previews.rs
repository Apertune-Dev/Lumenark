//! Measures whether the small previews of cameras are enough to find similar photos.
//!
//! ```sh
//! python3 crates/lumenark-image/examples/similar_photos/fetch.py FOLDER
//! cargo run --release -p lumenark-image --example camera_previews -- FOLDER
//! ```
//!
//! The results are in `openspec/changes/archive/2027-01-01-choose-photos-before-import/evaluation.md`.

use std::error::Error;
use std::io::Cursor;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use image::codecs::jpeg::JpegEncoder;
use image::{DynamicImage, RgbImage, RgbaImage, imageops};
use lumenark_core::{EditGraph, ImageId, PerceptualHash};
use lumenark_image::{
    DecodedImage, LinearImage, Renderer, decode_reduced, perceptual_hash, without_bars,
};

/// The size of the preview in the Exif data of nearly all cameras.
const PREVIEW: [u32; 2] = [160, 120];
/// Like thumbnails of the app.
const REDUCED_SIZE: u32 = 384;
const LIMITS: [u32; 8] = [32, 40, 48, 56, 64, 72, 80, 88];

/// Hashes of one photo: of its thumbnail in the app, of the preview, and of the preview without bars.
type Hashes = [Option<PerceptualHash>; 3];

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args()
        .nth(1)
        .ok_or("Usage: camera_previews FOLDER")?;
    let folder = PathBuf::from(folder);
    let photos = for_all(&files(&folder.join("photos"))?, |path| hashes(path));
    let bursts = for_all(&files(&folder.join("bursts"))?, |folder| {
        let mut files = files(folder).ok()?;
        files.retain(|file| file.extension().is_some_and(|extension| extension == "dng"));
        let [first, last] = files.as_slice() else {
            return None;
        };
        Some([hashes(first)?, hashes(last)?])
    });
    let photos: Vec<_> = photos.into_iter().flatten().collect();
    let bursts: Vec<_> = bursts.into_iter().flatten().collect();
    println!(
        "{} different photos, {} bursts\n",
        photos.len(),
        bursts.len()
    );

    let limits = LIMITS.map(|limit| limit.to_string()).join(" | ");
    println!(
        "| Threshold | {limits} |\n|---|{}",
        "---:|".repeat(LIMITS.len())
    );
    let names = ["thumbnails", "previews", "previews without bars"];
    for (kind, name) in names.iter().enumerate() {
        let mut wrong = [0_u64; LIMITS.len()];
        for (index, photo) in photos.iter().enumerate() {
            for other in &photos[index + 1..] {
                count(&mut wrong, photo[kind], other[kind]);
            }
        }
        row(&format!("Wrong pairs, {name}"), wrong);
    }
    for (kind, name) in names.iter().enumerate() {
        let mut found = [0; LIMITS.len()];
        for [first, last] in &bursts {
            count(&mut found, first[kind], last[kind]);
        }
        row(&format!("Found bursts, {name}"), found);
    }
    // The library only has thumbnails.
    let mut wrong = [0; LIMITS.len()];
    for (index, photo) in photos.iter().enumerate() {
        for other in photos.iter().enumerate().filter(|(i, _)| *i != index) {
            count(&mut wrong, photo[0], other.1[2]);
        }
    }
    row("Wrong pairs, preview without bars and thumbnail", wrong);
    let mut found = [0; LIMITS.len()];
    for photo in &photos {
        count(&mut found, photo[0], photo[2]);
    }
    row(
        "Preview without bars and thumbnail of the same photo",
        found,
    );
    for (kind, name) in names.iter().enumerate() {
        let plain = photos.iter().filter(|photo| photo[kind].is_none()).count();
        println!("\nNo hash, {name}: {plain}");
    }
    Ok(())
}

fn row(name: &str, counts: [u64; LIMITS.len()]) {
    println!(
        "| {name} | {} |",
        counts.map(|count| count.to_string()).join(" | ")
    );
}

fn count(counts: &mut [u64; LIMITS.len()], a: Option<PerceptualHash>, b: Option<PerceptualHash>) {
    if let (Some(a), Some(b)) = (a, b) {
        let distance = a.distance(&b);
        for (count, limit) in counts.iter_mut().zip(LIMITS) {
            *count += u64::from(distance <= limit);
        }
    }
}

fn hashes(path: &Path) -> Option<Hashes> {
    let photo = open(path)?;
    let preview = preview(&photo.to_rgba8())?;
    Some([
        perceptual_hash(&photo),
        perceptual_hash(&preview.clone().into()),
        perceptual_hash(&without_bars(&preview).into()),
    ])
}

/// What a camera stores as preview: small, with black bars, and strongly compressed.
fn preview(photo: &RgbaImage) -> Option<RgbaImage> {
    let [width, height] = PREVIEW;
    let photo = DynamicImage::from(photo.clone()).to_rgb8();
    let scale = (width as f32 / photo.width() as f32).min(height as f32 / photo.height() as f32);
    let scaled = |length: u32| ((length as f32 * scale).round() as u32).max(1);
    let size = [scaled(photo.width()), scaled(photo.height())];
    let small = imageops::resize(&photo, size[0], size[1], imageops::FilterType::Triangle);
    let mut preview = RgbImage::new(width, height);
    let [x, y] = [(width - size[0]) / 2, (height - size[1]) / 2];
    imageops::overlay(&mut preview, &small, x.into(), y.into());
    let mut bytes = Vec::new();
    let encoder = JpegEncoder::new_with_quality(Cursor::new(&mut bytes), 70);
    preview.write_with_encoder(encoder).ok()?;
    Some(image::load_from_memory(&bytes).ok()?.to_rgba8())
}

/// A small version of the photo without edits. RAW photos get the look that they have in the app.
fn open(path: &Path) -> Option<LinearImage> {
    let DecodedImage { image, look, .. } = decode_reduced(path).ok()?;
    let (width, height) = image.dimensions();
    let scale = (f64::from(REDUCED_SIZE) / f64::from(width.max(height))).min(1.0);
    let scaled = |length: u32| (f64::from(length) * scale).round() as u32;
    let image = image.reduced_to(scaled(width), scaled(height));
    if look.is_none() {
        return Some(image);
    }
    let renderer = Renderer::cpu();
    let photo = renderer.prepare(image, look);
    renderer
        .render_available(&photo, &EditGraph::new(ImageId::new()))
        .ok()
}

fn files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let entries = std::fs::read_dir(folder)?;
    let mut files: Vec<_> = entries
        .map(|entry| Ok(entry?.path()))
        .collect::<std::io::Result<_>>()?;
    files.retain(|file| file.extension().is_none_or(|extension| extension != "part"));
    files.sort();
    Ok(files)
}

/// Run `f` for all items on all processor cores, and keep their order.
fn for_all<T: Sync, R: Send>(items: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(Vec::new());
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, usize::from) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(index) else { break };
                    let result = f(item);
                    results.lock().expect("no panics").push((index, result));
                }
            });
        }
    });
    let mut results = results.into_inner().expect("no panics");
    results.sort_by_key(|(index, _)| *index);
    results.into_iter().map(|(_, result)| result).collect()
}
