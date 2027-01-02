//! Retouches portraits, and writes the photos before and after next to each other, to judge the result.
//!
//! ```sh
//! cargo run --release -p lumenark-services --example portraits -- FOLDER RESULTS
//! ```
//!
//! Each photo gives three pictures: without dark circles, contoured, and without stray hairs. The photos of
//! `crates/lumenark-people/examples/faces/fetch.py` can be used.

use std::error::Error;
use std::path::{Path, PathBuf};
use std::time::Instant;

use image::GenericImage;
use lumenark_core::ColorSpace;
use lumenark_services::{
    BitDepth, EncodeOptions, ImageSession, OutputColor, Renderer, Retouch, ServiceError,
    add_found_repairs, add_layer, export_image, open_image,
};

const OPTIONS: EncodeOptions = EncodeOptions {
    jpeg_quality: 95,
    color: OutputColor::Standard(ColorSpace::Srgb),
    bit_depth: BitDepth::Eight,
    is_lossless: false,
    is_hdr: false,
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut arguments = std::env::args_os().skip(1).map(PathBuf::from);
    let (Some(folder), Some(results)) = (arguments.next(), arguments.next()) else {
        return Err("usage: portraits FOLDER RESULTS".into());
    };
    std::fs::create_dir_all(&results)?;
    let entries = std::fs::read_dir(folder)?.map(|entry| entry.map(|entry| entry.path()));
    let mut paths: Vec<_> = entries.collect::<Result<_, _>>()?;
    paths.sort();
    let renderer = Renderer::cpu();
    for path in paths {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let result = |kind: &str| results.join(format!("{name}-{kind}.jpg"));
        for (kind, retouch) in [
            ("circles", Retouch::RemoveDarkCircles),
            ("contour", Retouch::Contour),
        ] {
            let mut session = open_image(None, &renderer, &path)?;
            let found = session.people_search().run()?;
            match found.retouch(retouch, session.photo_size()[0]) {
                Ok(layers) => {
                    for layer in layers {
                        add_layer(&mut session, layer);
                    }
                    write(&renderer, &session, &path, &result(kind))?;
                }
                Err(e) => println!("{name} {kind}: {e}"),
            }
        }
        let mut session = open_image(None, &renderer, &path)?;
        let start = Instant::now();
        match session.stray_hair_search(0.5).run() {
            Ok(found) => {
                let left_out = found.without_source;
                let count = add_found_repairs(&mut session, found);
                println!(
                    "{name}: {count} hairs, {left_out} left out, {:?}",
                    start.elapsed()
                );
                write(&renderer, &session, &path, &result("hairs"))?;
            }
            Err(ServiceError::NoFaces) => println!("{name}: no faces"),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(())
}

/// Write the photo without and with the edits into one file.
fn write(
    renderer: &Renderer,
    session: &ImageSession,
    original: &Path,
    path: &Path,
) -> Result<(), Box<dyn Error>> {
    let mut both = Vec::new();
    for session in [&open_image(None, renderer, original)?, session] {
        let temporary = path.with_extension("part.jpg");
        export_image(None, renderer, session, &temporary, OPTIONS)?;
        both.push(image::open(&temporary)?.to_rgb8());
        std::fs::remove_file(temporary)?;
    }
    let (width, height) = both[0].dimensions();
    let mut joined = image::RgbImage::new(2 * width, height);
    for (picture, left) in both.iter().zip([0, width]) {
        joined.copy_from(picture, left, 0)?;
    }
    joined.save(path)?;
    Ok(())
}
