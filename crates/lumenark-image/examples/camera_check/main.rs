//! Checks RAW photos of many cameras against the finished picture that each camera stored in its file.
//!
//! ```sh
//! python3 crates/lumenark-image/examples/camera_check/fetch.py FOLDER
//! cargo run --release -p lumenark-image --example camera_check -- FOLDER [PICTURES]
//! ```
//!
//! It fails if a photo cannot be decoded, is turned wrong, or has another size, other colors, or less metadata than the
//! file says. With a second folder, it also saves the photo, its small version for thumbnails, and the picture of the
//! camera side by side, for what numbers do not see. The results are in `docs/cameras.md`.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use flashraw::{FlashRaw, Orientation};
use image::{DynamicImage, GenericImage, RgbImage, RgbaImage, imageops};
use lumenark_core::{EditGraph, ImageFormat, ImageId};
use lumenark_image::{
    DecodedImage, PhotoInfo, Renderer, decode_image_strict, decode_reduced, decode_srgb,
    photo_info, without_bars,
};

/// The longer side of the pictures that are compared and saved.
const PICTURE: u32 = 480;
/// Both pictures are compared with this many areas per side. Cameras also correct the lens, so single pixels differ.
const AREAS: u32 = 32;
/// Cameras of large sensors need several gigabytes for a photo.
const AT_ONCE: usize = 2;
/// How far the color of an area can be away from that of the camera on average, in OKLab. Each camera has a style of its
/// own, which is not a mistake: for Sony cameras, it is up to 0.011. Without any color, it was 0.027 and more, and with red
/// and blue swapped, 0.045 and more.
const COLOR_LIMIT: f32 = 0.02;
/// How similar the brightness of all areas must be to know which side is up.
const SIMILAR: f32 = 0.6;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1).map(PathBuf::from);
    let folder = arguments
        .next()
        .ok_or("Usage: camera_check FOLDER [PICTURES]")?;
    let pictures = arguments.next();
    if let Some(pictures) = &pictures {
        std::fs::create_dir_all(pictures)?;
    }
    let files = raw_files(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    if files.is_empty() {
        return Err("The folder has no RAW photos".into());
    }
    println!(
        "| Camera | Format | File | Size | Lens | Lens data | Color | Brightness | Problems |\n\
         |---|---|---|---|---|---|---:|---:|---|"
    );
    let failed = AtomicUsize::new(0);
    for_all(&files, |path| {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let report = match check(path) {
            Ok((report, picture)) => {
                if let (Some(folder), Some(picture)) = (&pictures, picture)
                    && let Err(error) = picture.save(folder.join(format!("{name}.png")))
                {
                    eprintln!("{name}: {error}");
                }
                report
            }
            Err(error) => Report {
                problems: vec![error.to_string()],
                ..Report::default()
            },
        };
        failed.fetch_add(usize::from(!report.problems.is_empty()), Ordering::Relaxed);
        println!("{}", report.row(path, &name));
    });
    let failed = failed.into_inner();
    println!("\n{} photos, {failed} with problems", files.len());
    Ok(ExitCode::from(u8::from(failed > 0)))
}

#[derive(Default)]
struct Report {
    camera: String,
    size: (u32, u32),
    lens: String,
    has_lens_data: bool,
    /// Distance of the colors, and by how much the photo is brighter, both compared with the camera.
    difference: Option<(f32, f32)>,
    problems: Vec<String>,
}

impl Report {
    fn row(&self, path: &Path, name: &str) -> String {
        let format = path.extension().unwrap_or_default().to_string_lossy();
        let (color, brightness) = match self.difference {
            Some((color, brightness)) => (format!("{color:.3}"), format!("{brightness:+.2}")),
            None => ("–".to_string(), "–".to_string()),
        };
        format!(
            "| {} | {} | {name} | {} × {} | {} | {} | {color} | {brightness} | {} |",
            self.camera,
            format.to_uppercase(),
            self.size.0,
            self.size.1,
            self.lens,
            if self.has_lens_data { "yes" } else { "no" },
            self.problems.join("; "),
        )
    }
}

fn check(path: &Path) -> Result<(Report, Option<RgbImage>), Box<dyn Error>> {
    let info = photo_info(path)?;
    let mut problems = missing_metadata(&info);
    let photo = decode_image_strict(path, &lumenark_core::CameraProfile::Standard)?;
    if photo.image.dimensions() != info.size {
        problems.push(format!("decoded size is {:?}", photo.image.dimensions()));
    }
    let photo = finished(photo)?;
    let small = finished(decode_reduced(path)?)?;

    let (colors, small_colors) = (Areas::new(&photo), Areas::new(&small));
    let (similarity, color) = (
        colors.similarity(&small_colors, Orientation::Normal),
        colors.color_distance(&small_colors),
    );
    if similarity < 0.95 || color > COLOR_LIMIT / 2.0 {
        problems.push(format!(
            "small version looks different (similarity {similarity:.2}, color {color:.3})"
        ));
    }

    let raw = FlashRaw::open(std::fs::read(path)?)?;
    if let Some(size) = raw.metadata().image_size() {
        let size = if raw.metadata().orientation.swaps_dimensions() {
            (size.1, size.0)
        } else {
            size
        };
        // Some cameras state the size of their smaller JPEG file here.
        let shape = |(width, height): (u32, u32)| f64::from(width) / f64::from(height);
        let is_larger = f64::from(size.0) > f64::from(info.size.0) * 1.02;
        if is_larger || (shape(info.size) / shape(size) - 1.0).abs() > 0.02 {
            problems.push(format!("camera says {} × {}", size.0, size.1));
        }
    }
    let mut difference = None;
    let picture;
    match camera_picture(&raw) {
        Some(camera) => {
            let camera_colors = Areas::new(&camera);
            problems.extend(colors.turned(&camera_colors));
            let color = colors.color_distance(&camera_colors);
            // A camera that is set to black and white still stores all colors in the RAW data.
            if color > COLOR_LIMIT && !camera_colors.is_grey() {
                problems.push("other colors than the camera".to_string());
            }
            difference = Some((color, colors.brightness() - camera_colors.brightness()));
            picture = Some(side_by_side(&[&photo, &small, &camera])?);
        }
        None => picture = Some(side_by_side(&[&photo, &small])?),
    }
    let camera = [info.exif.camera_maker, info.exif.camera];
    let report = Report {
        camera: camera.into_iter().flatten().collect::<Vec<_>>().join(" "),
        size: info.size,
        // Sigma writes "Art | 024", which would be two columns.
        lens: info.shot.lens.unwrap_or_default().replace('|', "/"),
        has_lens_data: info.lens_profile.is_some(),
        difference,
        problems,
    };
    Ok((report, picture))
}

fn missing_metadata(info: &PhotoInfo) -> Vec<String> {
    let found = [
        ("camera", info.exif.camera.is_some()),
        ("time", info.exif.captured_at.is_some()),
        ("ISO value", info.shot.iso.is_some()),
        ("shutter speed", info.shot.shutter_speed.is_some()),
    ];
    let missing = found.into_iter().filter(|(_, is_found)| !is_found);
    missing.map(|(name, _)| format!("no {name}")).collect()
}

/// The photo without edits, as the app shows it.
fn finished(DecodedImage { image, look, .. }: DecodedImage) -> Result<RgbImage, Box<dyn Error>> {
    let (width, height) = fitted(image.dimensions());
    let image = image.reduced_to(width, height);
    let renderer = Renderer::cpu();
    let photo = renderer.prepare(image, look);
    let image = renderer.render_available(&photo, &EditGraph::new(ImageId::new()))?;
    Ok(DynamicImage::from(image.to_rgba8()).to_rgb8())
}

fn fitted((width, height): (u32, u32)) -> (u32, u32) {
    let scale = f64::from(PICTURE) / f64::from(width.max(height).max(1));
    let scaled = |length: u32| ((f64::from(length) * scale).round() as u32).max(1);
    (scaled(width), scaled(height))
}

/// The largest picture that the camera stored, upright.
fn camera_picture(raw: &FlashRaw) -> Option<RgbImage> {
    let mut previews: Vec<_> = raw.previews().iter().collect();
    previews.sort_by_key(|preview| std::cmp::Reverse(preview.length));
    let (preview, picture) = previews
        .into_iter()
        .find_map(|preview| Some((preview, raw.decode_preview_rgb(preview).ok()?)))?;
    let image = RgbImage::from_raw(picture.width, picture.height, picture.rgb)?;
    let image: RgbaImage = DynamicImage::from(image).to_rgba8();
    let mut image = DynamicImage::from(without_bars(&image));
    let (width, height) = fitted((image.width(), image.height()));
    image = image.resize_exact(width, height, imageops::FilterType::Triangle);
    image.apply_orientation(
        image::metadata::Orientation::from_exif(exif_number(preview.orientation))
            .unwrap_or(image::metadata::Orientation::NoTransforms),
    );
    Some(image.to_rgb8())
}

fn exif_number(orientation: Orientation) -> u8 {
    TURNS
        .iter()
        .position(|(turn, _)| *turn == orientation)
        .map_or(1, |index| index as u8 + 1)
}

/// In the order of their numbers in Exif.
const TURNS: [(Orientation, &str); 8] = [
    (Orientation::Normal, "upright"),
    (Orientation::FlipH, "mirrored"),
    (Orientation::Rotate180, "upside down"),
    (Orientation::FlipV, "mirrored and upside down"),
    (Orientation::Transpose, "mirrored and on its side"),
    (Orientation::Rotate90, "on its left side"),
    (Orientation::Transverse, "mirrored and on its side"),
    (Orientation::Rotate270, "on its right side"),
];

fn side_by_side(images: &[&RgbImage]) -> Result<RgbImage, Box<dyn Error>> {
    const GAP: u32 = 8;

    let width = images.iter().map(|image| image.width() + GAP).sum();
    let height = images.iter().map(|image| image.height()).max();
    let mut picture = RgbImage::new(width, height.unwrap_or_default());
    let mut x = 0;
    for image in images {
        picture.copy_from(*image, x, 0)?;
        x += image.width() + GAP;
    }
    Ok(picture)
}

/// Average colors of a picture in OKLab, row by row, whatever shape the picture has.
struct Areas(Vec<[f32; 3]>);

impl Areas {
    fn new(picture: &RgbImage) -> Self {
        let small = imageops::resize(picture, AREAS, AREAS, imageops::FilterType::Triangle);
        Self(small.pixels().map(|pixel| oklab(pixel.0)).collect())
    }

    fn brightness(&self) -> f32 {
        average(self.0.iter().map(|color| color[0]))
    }

    /// How far the color of an area is away on average, without the brightness. The average color of the whole photo can be
    /// right although red and green things are not.
    fn color_distance(&self, other: &Self) -> f32 {
        let areas = self.0.iter().zip(&other.0);
        average(areas.map(|(a, b)| (a[1] - b[1]).hypot(a[2] - b[2])))
    }

    fn is_grey(&self) -> bool {
        average(self.0.iter().map(|color| color[1].hypot(color[2]))) < 0.003
    }

    /// Correlation of the brightness, from -1 to 1, if `self` is turned first.
    fn similarity(&self, other: &Self, turn: Orientation) -> f32 {
        let last = AREAS as usize - 1;
        let turned = |index: usize| {
            let (x, y) = (index % AREAS as usize, index / AREAS as usize);
            let (x, y) = match turn {
                Orientation::Normal => (x, y),
                Orientation::FlipH => (last - x, y),
                Orientation::Rotate180 => (last - x, last - y),
                Orientation::FlipV => (x, last - y),
                Orientation::Transpose => (y, x),
                Orientation::Rotate90 => (y, last - x),
                Orientation::Transverse => (last - y, last - x),
                Orientation::Rotate270 => (last - y, x),
            };
            self.0[y * AREAS as usize + x][0]
        };
        let (mean, other_mean) = (self.brightness(), other.brightness());
        let [mut both, mut own, mut others] = [0.0; 3];
        for (index, color) in other.0.iter().enumerate() {
            let (a, b) = (turned(index) - mean, color[0] - other_mean);
            both += a * b;
            own += a * a;
            others += b * b;
        }
        both / (own * others).sqrt().max(f32::MIN_POSITIVE)
    }

    /// What is wrong if the picture of the camera fits better after turning this one.
    fn turned(&self, camera: &Self) -> Option<String> {
        let upright = self.similarity(camera, Orientation::Normal);
        let (similarity, problem) = TURNS
            .iter()
            .map(|(turn, name)| (self.similarity(camera, *turn), *name))
            .max_by(|a, b| a.0.total_cmp(&b.0))?;
        if similarity > upright + 0.05 {
            return Some(format!("is {problem}"));
        }
        (upright < SIMILAR).then(|| format!("unlike the camera ({upright:.2})"))
    }
}

fn average(values: impl ExactSizeIterator<Item = f32>) -> f32 {
    let count = values.len() as f32;
    values.sum::<f32>() / count
}

fn oklab(color: [u8; 3]) -> [f32; 3] {
    let [r, g, b] = color.map(|value| decode_srgb(f32::from(value) / 255.0));
    let l = (0.412_221_46 * r + 0.536_332_55 * g + 0.051_445_995 * b).cbrt();
    let m = (0.211_903_5 * r + 0.680_699_5 * g + 0.107_396_96 * b).cbrt();
    let s = (0.088_302_46 * r + 0.281_718_85 * g + 0.629_978_7 * b).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}

/// All RAW photos in a folder and the folders in it.
fn raw_files(folder: &Path) -> std::io::Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(folder)? {
        let path = entry?.path();
        if path.is_dir() {
            files.extend(raw_files(&path)?);
            continue;
        }
        let extension = path.extension().and_then(|extension| extension.to_str());
        let format = ImageFormat::from_extension(extension.unwrap_or_default());
        if format.is_some_and(|format| format.is_raw()) {
            files.push(path);
        }
    }
    files.sort();
    Ok(files)
}

/// Run `f` for all items, a few at the same time.
fn for_all<T: Sync>(items: &[T], f: impl Fn(&T) + Sync) {
    let next = Mutex::new(items.iter());
    std::thread::scope(|scope| {
        for _ in 0..AT_ONCE {
            scope.spawn(|| {
                loop {
                    let item = next.lock().expect("no panics").next();
                    let Some(item) = item else { break };
                    f(item);
                }
            });
        }
    });
}
