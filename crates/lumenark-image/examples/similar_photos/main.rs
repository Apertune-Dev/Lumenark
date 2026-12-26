//! Compares perceptual hashes on public photos, to choose one and its threshold.
//!
//! ```sh
//! python3 crates/lumenark-image/examples/similar_photos/fetch.py FOLDER
//! cargo run --release -p lumenark-image --example similar_photos -- FOLDER
//! ```
//!
//! The results are in `openspec/changes/archive/2026-12-26-similar-photos/evaluation.md`.

mod candidates;
mod changes;

use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use image::{Rgba, RgbaImage};
use lumenark_core::{EditGraph, ImageId, PerceptualHash};
use lumenark_image::{DecodedImage, LinearImage, Renderer, decode_reduced, perceptual_hash};

use candidates::{CANDIDATES, Candidate, Hash, Square};

/// Every one of these photos is also compared with changed versions of itself.
const CHANGED_PHOTO: usize = 10;
/// How many pairs of different photos may count as similar, for each million of pairs.
const ALLOWED: [f64; 3] = [10.0, 1.0, 0.0];
/// Like thumbnails of the app.
const REDUCED_SIZE: u32 = 384;

/// What is needed for all hashes.
struct Photo {
    square: Square,
    hash: Option<PerceptualHash>,
}

impl Photo {
    fn new(image: LinearImage) -> Self {
        let image = reduced(image);
        Self {
            square: Square::new(&image),
            hash: perceptual_hash(&image),
        }
    }
}

/// Another version of a photo.
struct Pair {
    kind: String,
    /// Position of the photo it belongs to.
    photo: usize,
    changed: Photo,
}

#[derive(Default)]
struct Fixtures {
    names: Vec<String>,
    /// All of them show something else, unless [`Self::is_same_scene`].
    photos: Vec<Photo>,
    pairs: Vec<Pair>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let folder = PathBuf::from(
        std::env::args()
            .nth(1)
            .ok_or("Usage: similar_photos FOLDER")?,
    );
    let start = Instant::now();
    let fixtures = load(&folder)?;
    println!(
        "{} different photos, {} changed photos, read in {:.0?}\n",
        fixtures.photos.len(),
        fixtures.pairs.len(),
        start.elapsed()
    );
    for candidate in CANDIDATES {
        report(candidate, &fixtures);
    }
    report_chosen(&fixtures);
    report_speed(&fixtures);
    Ok(())
}

/// Run `f` for all items on all processor cores, and keep their order.
fn for_all<T: Sync, R: Send>(items: &[T], f: impl Fn(usize, &T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let results = Mutex::new(BTreeMap::new());
    std::thread::scope(|scope| {
        for _ in 0..std::thread::available_parallelism().map_or(4, usize::from) {
            scope.spawn(|| {
                loop {
                    let index = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(index) else { break };
                    let result = f(index, item);
                    results.lock().expect("no panics").insert(index, result);
                }
            });
        }
    });
    let results = results.into_inner().expect("no panics");
    results.into_values().collect()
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

fn load(folder: &Path) -> Result<Fixtures, Box<dyn Error>> {
    let mut fixtures = Fixtures::default();
    let photos = files(&folder.join("photos"))?;
    let squares = for_all(&photos, |index, path| {
        let photo = open(path)?;
        let mut pairs = Vec::new();
        if index % CHANGED_PHOTO == 0 {
            for (kind, changed) in changes::all(&photo.to_rgba8()) {
                pairs.push((kind.to_string(), Photo::new(changed.into())));
            }
        }
        Some((Photo::new(photo), pairs))
    });
    for (path, result) in photos.iter().zip(squares) {
        fixtures.add(path, result);
    }

    let bursts = files(&folder.join("bursts"))?;
    let squares = for_all(&bursts, |_, folder| {
        let mut files = files(folder).ok()?;
        files.sort_by_key(|file| file.extension().is_some_and(|extension| extension == "jpg"));
        let [first, last, jpeg] = files.as_slice() else {
            return None;
        };
        let photo = |file: &Path| Some(Photo::new(open(file)?));
        let pairs = vec![
            ("Burst".to_string(), photo(last)?),
            ("RAW and JPEG".to_string(), photo(jpeg)?),
        ];
        Some((photo(first)?, pairs))
    });
    for (path, result) in bursts.iter().zip(squares) {
        fixtures.add(path, result);
    }
    Ok(fixtures)
}

impl Fixtures {
    fn add(&mut self, path: &Path, result: Option<(Photo, Vec<(String, Photo)>)>) {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let Some((first, pairs)) = result else {
            println!("Skipped {name}");
            return;
        };
        let photo = self.photos.len();
        self.names.push(name.into_owned());
        self.photos.push(first);
        let pairs = pairs.into_iter().map(|(kind, changed)| Pair {
            kind,
            photo,
            changed,
        });
        self.pairs.extend(pairs);
    }

    /// Whether two photos show the same, without being versions of the same photo.
    fn is_same_scene(&self, a: usize, b: usize) -> bool {
        let groups = include_str!("same_scene.txt").lines();
        let mut groups = groups.filter(|line| !line.starts_with('#'));
        self.is_burst(a)
            && self.is_burst(b)
            && groups.any(|group| [a, b].iter().all(|i| group.contains(&self.names[*i])))
    }

    /// Only these photos were taken by few people at few places.
    fn is_burst(&self, index: usize) -> bool {
        !self.names[index].contains('.')
    }
}

/// The photo without edits. RAW photos get the look that they have in the app.
fn open(path: &Path) -> Option<LinearImage> {
    let DecodedImage { image, look, .. } = decode_reduced(path).ok()?;
    if look.is_none() {
        return Some(image);
    }
    let renderer = Renderer::cpu();
    let graph = EditGraph::new(ImageId::new());
    let photo = renderer.prepare(reduced(image), look);
    renderer.render_available(&photo, &graph).ok()
}

fn reduced(image: LinearImage) -> LinearImage {
    let (width, height) = image.dimensions();
    let scale = (f64::from(REDUCED_SIZE) / f64::from(width.max(height))).min(1.0);
    let scaled = |length: u32| (f64::from(length) * scale).round() as u32;
    image.reduced_to(scaled(width), scaled(height))
}

/// How often each distance occurs.
#[derive(Clone)]
struct Distances(Vec<u64>);

impl Distances {
    fn new() -> Self {
        Self(vec![0; 257])
    }

    fn add(&mut self, distance: u32) {
        self.0[distance as usize] += 1;
    }

    fn add_all(&mut self, other: &Self) {
        for (sum, count) in self.0.iter_mut().zip(&other.0) {
            *sum += count;
        }
    }

    fn found(&self, threshold: usize) -> u64 {
        self.0[..=threshold].iter().sum()
    }

    /// The part of all pairs that is not farther than `threshold`.
    fn part(&self, threshold: usize) -> f64 {
        self.found(threshold) as f64 / self.0.iter().sum::<u64>().max(1) as f64
    }

    /// The largest threshold that finds at most `part` of all pairs.
    fn threshold(&self, part: f64) -> Option<usize> {
        (0..self.0.len())
            .rev()
            .find(|threshold| self.part(*threshold) <= part)
    }
}

/// Distances of photos in the same orientation, and in the most similar other one.
#[derive(Clone)]
struct Both([Distances; 2]);

impl Both {
    fn new() -> Self {
        Self([Distances::new(), Distances::new()])
    }

    fn add(&mut self, [upright, turned]: [u32; 2]) {
        self.0[0].add(upright);
        self.0[1].add(turned);
    }
}

struct Results {
    /// Pairs of different photos. The photos were divided into two halves, and pairs are only counted
    /// within a half.
    halves: [Both; 2],
    /// Pairs of all different photos.
    different: Both,
    /// Pairs that should be found.
    kinds: Vec<(String, Both)>,
    /// The most similar pairs of different photos.
    nearest: Vec<([u32; 2], usize, usize)>,
}

fn distances(photo: &Hash, orientations: &[Hash; 8]) -> [u32; 2] {
    let [upright, turned @ ..] = orientations.map(|other| photo.distance(&other));
    [upright, turned.into_iter().min().unwrap_or(u32::MAX)]
}

/// Compare everything. Photos without a hash are left out.
fn compare(fixtures: &Fixtures, hashes: impl Fn(&Photo) -> Option<[Hash; 8]> + Sync) -> Results {
    let photos = for_all(&fixtures.photos, |_, photo| hashes(photo));
    let rows = for_all(&photos, |index, photo| {
        let mut row = [Both::new(), Both::new()];
        let mut scenes = Vec::new();
        let mut nearest = Vec::new();
        for (other, orientations) in photos.iter().enumerate().skip(index + 1) {
            let (Some(photo), Some(orientations)) = (photo, orientations) else {
                continue;
            };
            let distances = distances(&photo[0], orientations);
            if fixtures.is_same_scene(index, other) {
                scenes.push(distances);
                continue;
            }
            row[usize::from(index % 2 != other % 2)].add(distances);
            nearest.push((distances, index, other));
        }
        nearest.sort_unstable_by_key(|(distances, ..)| *distances.iter().min().unwrap_or(&0));
        nearest.truncate(5);
        (row, scenes, nearest)
    });

    let mut results = Results {
        halves: [Both::new(), Both::new()],
        different: Both::new(),
        kinds: Vec::new(),
        nearest: Vec::new(),
    };
    let mut same_scene = Both::new();
    for (index, ([same_half, other_half], scenes, nearest)) in rows.into_iter().enumerate() {
        for i in 0..2 {
            results.halves[index % 2].0[i].add_all(&same_half.0[i]);
            results.different.0[i].add_all(&same_half.0[i]);
            results.different.0[i].add_all(&other_half.0[i]);
        }
        scenes
            .into_iter()
            .for_each(|distances| same_scene.add(distances));
        results.nearest.extend(nearest);
    }
    results
        .nearest
        .sort_unstable_by_key(|(distances, ..)| *distances.iter().min().unwrap_or(&0));

    let pairs = for_all(&fixtures.pairs, |_, pair| {
        Some(distances(&photos[pair.photo]?[0], &hashes(&pair.changed)?))
    });
    for (pair, distances) in fixtures.pairs.iter().zip(pairs) {
        let position = results
            .kinds
            .iter()
            .position(|(kind, _)| *kind == pair.kind);
        let position = position.unwrap_or_else(|| {
            results.kinds.push((pair.kind.clone(), Both::new()));
            results.kinds.len() - 1
        });
        // 256 is never similar.
        results.kinds[position].1.add(distances.unwrap_or([256; 2]));
    }
    results
        .kinds
        .push(("Same scene, other photo".to_string(), same_scene));
    results
}

/// Compare how much is found with a similar number of wrong suggestions.
fn report(candidate: &Candidate, fixtures: &Fixtures) {
    let results = compare(fixtures, |photo| Some(candidate.hashes(&photo.square)));
    println!("## {} ({} bits)\n", candidate.name, candidate.bits);
    // Whether other orientations are compared, and the threshold.
    let columns: Vec<(usize, Option<usize>)> = [0, 1]
        .into_iter()
        .flat_map(|i| ALLOWED.map(|allowed| (i, results.different.0[i].threshold(allowed / 1e6))))
        .collect();
    let names = ["Upright", "Turned"];
    let titles = names.map(|name| ALLOWED.map(|allowed| format!("{name}, {allowed}")));
    println!(
        "| Wrong pairs per million | {} |",
        titles.as_flattened().join(" | ")
    );
    println!("|---|{}", "---:|".repeat(columns.len()));
    let text = |(_, limit): &(usize, Option<usize>)| limit.map_or("–".into(), |x| x.to_string());
    let thresholds: Vec<String> = columns.iter().map(text).collect();
    println!("| Threshold | {} |", thresholds.join(" | "));
    for (kind, distances) in &results.kinds {
        let part = |(i, limit): &(usize, Option<usize>)| {
            let part = limit.map_or(0.0, |limit| distances.0[*i].part(limit));
            format!("{:.1}%", part * 100.0)
        };
        let parts: Vec<String> = columns.iter().map(part).collect();
        println!("| {kind} | {} |", parts.join(" | "));
    }
    println!();
}

/// Show the effect of different thresholds for the hash of the app.
fn report_chosen(fixtures: &Fixtures) {
    let results = compare(fixtures, |photo| {
        Some(photo.hash?.orientations().map(Hash::from))
    });
    for (i, name, limits) in [
        (0, "same orientation", 40..=96),
        (1, "turned photos", 8..=64),
    ] {
        let limits: Vec<usize> = limits.step_by(8).collect();
        let row = |name: &str, value: &dyn Fn(usize) -> String| {
            let values: Vec<String> = limits.iter().map(|limit| value(*limit)).collect();
            println!("| {name} | {} |", values.join(" | "));
        };
        println!("## The hash of the app, {name}\n");
        row("Threshold", &|limit| limit.to_string());
        println!("|---|{}", "---:|".repeat(limits.len()));
        for (name, pairs) in [
            ("Wrong pairs, first half of the photos", &results.halves[0]),
            ("Wrong pairs, second half of the photos", &results.halves[1]),
            ("Wrong pairs, all photos", &results.different),
        ] {
            row(name, &|limit| pairs.0[i].found(limit).to_string());
        }
        for (kind, pairs) in &results.kinds {
            row(kind, &|limit| {
                format!("{:.1}%", pairs.0[i].part(limit) * 100.0)
            });
        }
        println!();
    }
    let count: u64 = results.different.0[0].0.iter().sum();
    println!("Pairs of different photos: {count}");
    let plain = fixtures.photos.iter().zip(&fixtures.names);
    let plain: Vec<&str> = plain
        .filter_map(|(photo, name)| photo.hash.is_none().then_some(name.as_str()))
        .collect();
    println!("Photos without a hash: {} {}", plain.len(), plain.join(" "));
    println!("\nMost similar different photos:");
    for ([upright, turned], a, b) in results.nearest.into_iter().take(40) {
        println!(
            "- {upright}, turned {turned}: {} {}",
            fixtures.names[a], fixtures.names[b]
        );
    }
}

/// How long the hash takes for a small version of a photo, and comparing one with a large library.
fn report_speed(fixtures: &Fixtures) {
    let photo = LinearImage::from(RgbaImage::from_fn(REDUCED_SIZE, 256, |x, y| {
        Rgba([(x * y % 251) as u8, (x % 256) as u8, y as u8, 255])
    }));
    let start = Instant::now();
    for _ in 0..200 {
        std::hint::black_box(perceptual_hash(std::hint::black_box(&photo)));
    }
    println!("\nOne hash: {:.2?}", start.elapsed() / 200);

    let hashes = fixtures.photos.iter().filter_map(|photo| photo.hash);
    let library: Vec<PerceptualHash> = hashes.cycle().take(100_000).collect();
    let Some(orientations) = library.first().map(PerceptualHash::orientations) else {
        return;
    };
    let start = Instant::now();
    for _ in 0..100 {
        let library = std::hint::black_box(&library).iter();
        let similar = library.filter(|hash| hash.similar_distance(&orientations).is_some());
        std::hint::black_box(similar.count());
    }
    println!(
        "One photo and a library of 100,000: {:.2?}",
        start.elapsed() / 100
    );
}
