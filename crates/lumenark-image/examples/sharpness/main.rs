//! Measures how well [`Sharpness`] recognizes blur in real photos, and how often it is wrong.
//!
//! ```sh
//! python3 crates/lumenark-image/examples/similar_photos/fetch.py FOLDER --photos 0
//! cargo run --release -p lumenark-image --example sharpness -- FOLDER
//! ```
//!
//! The results are in `openspec/changes/archive/2026-12-28-import-sharpest/evaluation.md`.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use image::imageops;
use image::{Rgba, Rgba32FImage};
use lumenark_image::{LinearImage, Sharpness, decode_reduced};

const THREADS: usize = 4;
/// Numbers of [`changes`] that make a photo less sharp. The others must not matter.
const BLURRED: std::ops::Range<usize> = 0..8;

/// What was measured for a burst.
struct Burst {
    /// The first frame compared with the last one.
    real: Option<f32>,
    /// Each changed photo compared with the original.
    changed: Vec<(&'static str, Option<f32>)>,
    time: Duration,
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = std::env::args_os().nth(1).ok_or("the folder is missing")?;
    let mut folders = Vec::new();
    for entry in std::fs::read_dir(Path::new(&folder).join("bursts"))? {
        folders.push(entry?.path());
    }
    folders.sort();
    let (next, bursts) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                while let Some(folder) = folders.get(next.fetch_add(1, Ordering::Relaxed)) {
                    match measure(folder) {
                        Ok(burst) => bursts.lock().expect("no panics").push(burst),
                        Err(e) => eprintln!("{}: {e}", folder.display()),
                    }
                }
            });
        }
    });
    report(&bursts.into_inner()?);
    Ok(())
}

fn measure(folder: &Path) -> Result<Burst, Box<dyn Error>> {
    let mut frames: Vec<PathBuf> = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.extension().is_some_and(|extension| extension == "dng") {
            frames.push(path);
        }
    }
    frames.sort();
    let [first, last] = [frames.first(), frames.last()].map(|path| path.ok_or("no frames"));
    let photo = decode_reduced(first?)?.image;
    let start = Instant::now();
    let original = Sharpness::new(&photo).ok_or("too small")?;
    let time = start.elapsed();
    let last = Sharpness::new(&decode_reduced(last?)?.image).ok_or("too small")?;
    let photo = photo.to_rgba32f();
    let changed = changes().into_iter().map(|(name, change)| {
        let changed = Sharpness::new(&LinearImage::from_rgba32f(change(&photo)));
        (
            name,
            changed.and_then(|changed| changed.compared_to(&original)),
        )
    });
    Ok(Burst {
        real: original.compared_to(&last),
        changed: changed.collect(),
        time,
    })
}

type Change = fn(&Rgba32FImage) -> Rgba32FImage;

fn changes() -> [(&'static str, Change); 15] {
    [
        ("Out of focus, 0.7 pixels", |photo| {
            imageops::blur(photo, 0.7)
        }),
        ("Out of focus, 1 pixel", |photo| imageops::blur(photo, 1.0)),
        ("Out of focus, 1.5 pixels", |photo| {
            imageops::blur(photo, 1.5)
        }),
        ("Out of focus, 2.5 pixels", |photo| {
            imageops::blur(photo, 2.5)
        }),
        ("Moved by 5 pixels", |photo| moved(photo, 5)),
        ("Moved by 9 pixels", |photo| moved(photo, 9)),
        ("Out of focus, 1.5 pixels, and more noise", |photo| {
            noisy(&imageops::blur(photo, 1.5), 1e-3)
        }),
        ("Only the subject is out of focus, 2.5 pixels", subject),
        ("Darker", |photo| light(photo, 0.6)),
        ("Brighter", |photo| light(photo, 1.6)),
        ("More noise", |photo| noisy(photo, 3e-4)),
        ("Much more noise", |photo| noisy(photo, 1e-3)),
        ("Camera moved by 8 pixels", |photo| crop(photo, 8, 0)),
        ("Camera moved by 5%", |photo| {
            crop(photo, photo.width() / 20, photo.height() / 25)
        }),
        ("Camera moved by 3%, darker, and more noise", |photo| {
            let photo = crop(photo, photo.width() / 30, photo.height() / 30);
            noisy(&light(&photo, 0.7), 3e-4)
        }),
    ]
}

fn moved(photo: &Rgba32FImage, length: u32) -> Rgba32FImage {
    Rgba32FImage::from_fn(photo.width(), photo.height(), |x, y| {
        let mut sum = [0.0; 4];
        for step in 0..length {
            let pixel = photo.get_pixel((x + step).min(photo.width() - 1), y);
            sum = std::array::from_fn(|channel| sum[channel] + pixel[channel]);
        }
        Rgba(sum.map(|sum| sum / length as f32))
    })
}

/// Blur an ellipse in the middle.
fn subject(photo: &Rgba32FImage) -> Rgba32FImage {
    let (width, height) = photo.dimensions();
    let mut result = photo.clone();
    let blurred = imageops::blur(photo, 2.5);
    for (x, y, pixel) in result.enumerate_pixels_mut() {
        let across = (x as f32 / width as f32 - 0.5) / 0.18;
        let down = (y as f32 / height as f32 - 0.55) / 0.3;
        if across.hypot(down) < 1.0 {
            *pixel = *blurred.get_pixel(x, y);
        }
    }
    result
}

fn light(photo: &Rgba32FImage, factor: f32) -> Rgba32FImage {
    let mut photo = photo.clone();
    for pixel in photo.pixels_mut() {
        for value in &mut pixel.0[..3] {
            *value *= factor;
        }
    }
    photo
}

/// Add noise that is stronger in bright parts, like that of light.
fn noisy(photo: &Rgba32FImage, amount: f32) -> Rgba32FImage {
    let mut photo = photo.clone();
    let mut state = 7_u64;
    let mut random = || {
        // Twelve numbers from 0 to 1 have nearly a normal distribution.
        let mut sum = -6.0;
        for _ in 0..12 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            sum += (state >> 40) as f32 / (1_u32 << 24) as f32;
        }
        sum
    };
    for pixel in photo.pixels_mut() {
        for value in &mut pixel.0[..3] {
            let strength = (amount * value.max(0.0) + 0.1 * amount * amount).sqrt();
            *value = (*value + strength * random()).clamp(0.0, 1.0);
        }
    }
    photo
}

fn crop(photo: &Rgba32FImage, x: u32, y: u32) -> Rgba32FImage {
    imageops::crop_imm(photo, x, y, photo.width() - x, photo.height() - y).to_image()
}

fn report(bursts: &[Burst]) {
    let limit = Sharpness::CLEAR_DIFFERENCE;
    let share = |count: usize| 100.0 * count as f64 / bursts.len() as f64;
    println!("| Change | Clearly less sharp | Clearly sharper | Not comparable |");
    println!("|---|---:|---:|---:|");
    for (index, (name, _)) in changes().iter().enumerate() {
        if index == BLURRED.end {
            println!("| *Must not matter:* | | | |");
        }
        let results = bursts.iter().map(|burst| burst.changed[index].1);
        let less = results.clone().flatten().filter(|value| *value <= -limit);
        let more = results.clone().flatten().filter(|value| *value >= limit);
        let [less, more] = [less.count(), more.count()].map(share);
        let none = share(results.filter(Option::is_none).count());
        println!("| {name} | {less:.0}% | {more:.0}% | {none:.0}% |");
    }
    let mut real: Vec<_> = (bursts.iter()).filter_map(|burst| burst.real).collect();
    real.sort_by(|a, b| a.abs().total_cmp(&b.abs()));
    let at = |part: usize| real.get(real.len() * part / 100).map_or(0.0, |v| v.abs());
    let largest = real.last().map_or(0.0, |value| value.abs());
    println!(
        "\nFirst and last frame of {} bursts: median {:.2}, 90% below {:.2}, largest {largest:.2}",
        real.len(),
        at(50),
        at(90),
    );
    let time: Duration = bursts.iter().map(|burst| burst.time).sum();
    println!("{:?} for each photo", time / bursts.len().max(1) as u32);
}
