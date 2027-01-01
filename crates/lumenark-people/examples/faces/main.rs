//! Measures how well closed eyes and blurred faces are found in real photos, and how often that is wrong.
//!
//! ```sh
//! python3 crates/lumenark-people/examples/faces/fetch.py FOLDER
//! cargo run --release -p lumenark-people --example faces -- FOLDER
//! ```
//!
//! `eyes.tsv` says for 420 faces whether their eyes are open. The limits were chosen with the first set,
//! and the second one only checks them. The results are in
//! `openspec/changes/archive/2027-01-01-faces-and-eyes/evaluation.md`.

use std::collections::BTreeMap;
use std::error::Error;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use image::Rgba32FImage;
use image::imageops::{self, FilterType};
use lumenark_image::{LinearImage, Sharpness, decode_reduced};
use lumenark_people::{FaceLook, are_eyes_closed, find_faces};

const THREADS: usize = 4;

type Failure = Box<dyn Error + Send + Sync>;

fn main() -> Result<(), Failure> {
    let folder = std::env::args_os().nth(1).ok_or("the folder is missing")?;
    eyes(Path::new(&folder))?;
    faces(Path::new(&folder))
}

/// Do something for all values, several at the same time.
fn for_all<T: Sync, R: Send>(
    values: &[T],
    work: impl Fn(&T) -> Result<R, Failure> + Sync,
) -> Vec<R> {
    let (next, results) = (AtomicUsize::new(0), Mutex::new(Vec::new()));
    std::thread::scope(|scope| {
        for _ in 0..THREADS {
            scope.spawn(|| {
                while let Some(value) = values.get(next.fetch_add(1, Ordering::Relaxed)) {
                    match work(value) {
                        Ok(result) => results.lock().expect("no panics").push(result),
                        Err(e) => eprintln!("{e}"),
                    }
                }
            });
        }
    });
    results.into_inner().expect("no panics")
}

/// What `eyes.tsv` says about a face.
struct Labelled {
    set: &'static str,
    between_eyes: [f32; 2],
    eyes: &'static str,
}

fn eyes(folder: &Path) -> Result<(), Failure> {
    let mut photos = BTreeMap::<_, Vec<_>>::new();
    for line in include_str!("eyes.tsv").lines().skip(1) {
        let values: Vec<_> = line.split('\t').collect();
        let [set, photo, x, y, eyes] = values[..] else {
            return Err("a line is not complete".into());
        };
        let between_eyes = [x.parse()?, y.parse()?];
        let labelled = Labelled {
            set,
            between_eyes,
            eyes,
        };
        photos.entry(photo).or_default().push(labelled);
    }
    let photos: Vec<_> = photos.into_iter().collect();
    let found = for_all(&photos, |(photo, labelled)| {
        let path = folder.join("photos").join(format!("{photo}.jpg"));
        let image = decode_reduced(&path)?.image;
        let found = find_faces(&image)?;
        let [width, height] = [image.width() as f32, image.height() as f32];
        let longest = width.max(height);
        let openness = labelled.iter().map(|label| {
            let distance = |face: &FaceLook| {
                let x = (face.center[0] - label.between_eyes[0]) * width;
                let y = (face.center[1] - label.between_eyes[1]) * height;
                x.hypot(y) / longest / face.size
            };
            let closest = found
                .iter()
                .min_by(|a, b| distance(a).total_cmp(&distance(b)));
            let openness = closest.filter(|face| distance(face) < 0.5)?.openness?;
            Some((label.set, label.eyes, openness))
        });
        Ok(openness.collect::<Vec<_>>())
    });
    let found: Vec<_> = found.into_iter().flatten().flatten().collect();
    println!("| Set | Eyes | Judged | Closed without another photo | Closed next to an open one |");
    println!("|---|---|---:|---:|---:|");
    for set in ["first", "second"] {
        let of = |eyes: &str| -> Vec<f32> {
            let found = found.iter().filter(|(s, e, _)| *s == set && *e == eyes);
            found.map(|(.., openness)| *openness).collect()
        };
        let open = of("open");
        for eyes in ["closed", "open", "unclear"] {
            let values = of(eyes);
            let alone = values
                .iter()
                .filter(|value| are_eyes_closed(**value, **value));
            // The same person is not in two photos, so the open eyes of everybody else take that place.
            let next_to = |value: f32| {
                let closed = open
                    .iter()
                    .filter(|most| are_eyes_closed(value, most.max(value)));
                closed.count() as f32 / open.len() as f32
            };
            let next_to: f32 = values.iter().map(|value| next_to(*value)).sum();
            let (count, alone) = (values.len(), alone.count());
            let part = 100.0 * next_to / count as f32;
            println!("| {set} | {eyes} | {count} | {alone} | {part:.0}% |");
        }
    }
    Ok(())
}

/// What was measured for a face.
struct Measured {
    /// Each changed face compared with the original, and the same for the whole photo.
    changed: Vec<(&'static str, [Option<f32>; 2])>,
}

fn faces(folder: &Path) -> Result<(), Failure> {
    let mut bursts = Vec::new();
    for burst in std::fs::read_dir(folder.join("bursts"))? {
        let frames = std::fs::read_dir(burst?.path())?;
        let mut frames = frames
            .map(|frame| Ok(frame?.path()))
            .collect::<Result<Vec<_>, Failure>>()?;
        frames.sort();
        bursts.push(frames);
    }
    let found = for_all(&bursts, |frames| measure(frames));
    let mut times: Vec<_> = found.iter().map(|(_, time)| *time).collect();
    times.sort();
    let mut openness: Vec<_> = found
        .iter()
        .flat_map(|((_, openness), _)| openness)
        .collect();
    openness.sort_by(|a, b| a.total_cmp(b));
    let faces: Vec<_> = found
        .iter()
        .flat_map(|((measured, _), _)| measured)
        .collect();
    println!("\n{} faces in {} bursts\n", faces.len(), found.len());
    println!(
        "| Change | Face less sharp | Face sharper | Not comparable | Whole photo less sharp |"
    );
    println!("|---|---:|---:|---:|---:|");
    for (index, (name, _)) in faces.first().ok_or("no faces")?.changed.iter().enumerate() {
        let values: Vec<_> = faces.iter().map(|face| face.changed[index].1).collect();
        let part = |is: &dyn Fn(&[Option<f32>; 2]) -> bool| {
            100.0 * values.iter().filter(|values| is(values)).count() as f32 / values.len() as f32
        };
        let limit = Sharpness::CLEAR_DIFFERENCE;
        println!(
            "| {name} | {:.0}% | {:.0}% | {:.0}% | {:.0}% |",
            part(&|[face, _]| face.is_some_and(|value| value <= -limit)),
            part(&|[face, _]| face.is_some_and(|value| value >= limit)),
            part(&|[face, _]| face.is_none()),
            part(&|[_, whole]| whole.is_some_and(|value| value <= -limit)),
        );
    }
    println!("\nLeast open eyes of a burst compared with the most open ones: {openness:.2?}");
    println!(
        "Time for a photo after decoding: {:?}",
        times.get(times.len() / 2)
    );
    Ok(())
}

type Faces = (Vec<Measured>, Vec<f32>);

fn measure(frames: &[PathBuf]) -> Result<(Faces, Duration), Failure> {
    let photos = frames.iter().map(|path| Ok(decode_reduced(path)?.image));
    let photos = photos.collect::<Result<Vec<_>, Failure>>()?;
    let start = Instant::now();
    let found = find_faces(&photos[0])?;
    let time = start.elapsed();
    let others = [find_faces(&photos[1])?, find_faces(&photos[2])?];
    let [width, height] = [photos[0].width() as f32, photos[0].height() as f32];
    let area = |face: &FaceLook| {
        let center = [face.center[0] * width, face.center[1] * height];
        (center, face.size * width.max(height))
    };
    let same = |face: &FaceLook, faces: &[FaceLook]| {
        let is_same = |other: &&FaceLook| {
            let [(a, size), (b, _)] = [area(face), area(other)];
            (a[0] - b[0]).hypot(a[1] - b[1]) < 0.5 * size
        };
        faces.iter().find(is_same).copied()
    };
    let whole = Sharpness::new(&photos[0]).ok_or("too small")?;
    let (mut measured, mut openness) = (Vec::new(), Vec::new());
    for face in &found {
        let [Some(second), Some(last)] = [0, 1].map(|index| same(face, &others[index])) else {
            continue;
        };
        if let [Some(a), Some(b), Some(c)] = [face.openness, second.openness, last.openness] {
            openness.push(a.min(b).min(c) / a.max(b).max(c));
        }
        let Some(original) = Sharpness::of_areas(&photos[0], &[area(face)]).remove(0) else {
            continue;
        };
        let compared = |photo: &LinearImage, area| {
            let changed = Sharpness::of_areas(photo, &[area]).remove(0);
            let whole = Sharpness::new(photo).and_then(|other| other.compared_to(&whole));
            [
                changed.and_then(|changed| changed.compared_to(&original)),
                whole,
            ]
        };
        let mut changed = vec![(
            "A later photo of the burst",
            compared(&photos[2], area(&last)),
        )];
        let photo = photos[0].to_rgba32f();
        for (name, change, scale) in changes() {
            let (center, side) = area(face);
            let space = (1.4 * side) as u32;
            let first = center.map(|at| (at - space as f32 / 2.0).max(0.0) as u32);
            let part = imageops::crop_imm(&photo, first[0], first[1], space, space).to_image();
            let part = change(&part);
            let mut photo = photo.clone();
            imageops::replace(&mut photo, &part, first[0].into(), first[1].into());
            // Its place is not found exactly.
            let moved = center.map(|at| at - (1.0 - scale) * side / 2.0);
            let photo = LinearImage::from_rgba32f(photo);
            changed.push((name, compared(&photo, (moved, side * scale))));
        }
        measured.push(Measured { changed });
    }
    Ok(((measured, openness), time))
}

type Change = fn(&Rgba32FImage) -> Rgba32FImage;

/// Changes of a face, and how large it is afterwards.
fn changes() -> [(&'static str, Change, f32); 11] {
    let blurred: [(_, Change, _); 5] = [
        (
            "Out of focus, 0.7 pixels",
            |face| imageops::blur(face, 0.7),
            1.0,
        ),
        (
            "Out of focus, 1 pixel",
            |face| imageops::blur(face, 1.0),
            1.0,
        ),
        (
            "Out of focus, 1.5 pixels",
            |face| imageops::blur(face, 1.5),
            1.0,
        ),
        (
            "Out of focus, 2.5 pixels",
            |face| imageops::blur(face, 2.5),
            1.0,
        ),
        (
            "Out of focus, 5 pixels",
            |face| imageops::blur(face, 5.0),
            1.0,
        ),
    ];
    let same: [(_, Change, _); 6] = [
        (
            "*Must not matter:* 20% darker",
            |face| light(face, 0.8),
            1.0,
        ),
        ("20% brighter", |face| light(face, 1.2), 1.0),
        ("Found 4% too small", Clone::clone, 0.96),
        ("Found 4% too large", Clone::clone, 1.04),
        ("6% smaller", |face| resized(face, 0.94), 0.94),
        ("10% smaller", |face| resized(face, 0.9), 0.9),
    ];
    let mut all = blurred.into_iter().chain(same);
    std::array::from_fn(|_| all.next().expect("as many as this"))
}

fn light(face: &Rgba32FImage, factor: f32) -> Rgba32FImage {
    let mut face = face.clone();
    for pixel in face.pixels_mut() {
        for value in &mut pixel.0[..3] {
            *value *= factor;
        }
    }
    face
}

/// The person is farther away. The space around stays as it was.
fn resized(face: &Rgba32FImage, factor: f32) -> Rgba32FImage {
    let scaled = |side: u32| (side as f32 * factor) as u32;
    let (width, height) = face.dimensions();
    let small = imageops::resize(face, scaled(width), scaled(height), FilterType::CatmullRom);
    let mut result = face.clone();
    imageops::replace(&mut result, &small, 0, 0);
    result
}
