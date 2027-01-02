use image::{Rgb, RgbImage};
use lumenark_core::{ColorSpace, StartingDetail};
use lumenark_image::{BitDepth, EncodeOptions, OutputColor, decode_image};

use std::path::Path;

use super::*;
use crate::export::{OverwritePolicy, export_image_with_policy};
use crate::{RenderJob, Shown, open_image};

/// Numbers from -1 to 1 that always are the same.
fn random(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 8) as f32 / (1 << 23) as f32 - 1.0
}

/// Two grey areas with an edge between them, at `x` = 2/3 of the width.
fn clean(x: u32, width: u32) -> f32 {
    if x * 3 < width * 2 { 90.0 } else { 170.0 }
}

fn noisy_photo(width: u32, height: u32) -> RgbImage {
    let mut seed = 77;
    RgbImage::from_fn(width, height, |x, _| {
        let value = clean(x, width);
        Rgb([0; 3].map(|_: i32| (value + 24.0 * (random(&mut seed) + random(&mut seed))) as u8))
    })
}

fn session(folder: &Path, width: u32, height: u32) -> ImageSession {
    let path = folder.join("photo.png");
    noisy_photo(width, height).save(&path).unwrap();
    open_image(None, &Renderer::cpu(), &path).unwrap()
}

fn options() -> EncodeOptions {
    EncodeOptions {
        color: OutputColor::Standard(ColorSpace::Srgb),
        jpeg_quality: 95,
        bit_depth: BitDepth::Eight,
        is_lossless: false,
        is_hdr: false,
    }
}

/// The average difference to the photo without noise, in 8-bit values, away from the edge.
fn noise(image: &RgbImage) -> f32 {
    let width = image.width();
    let far = image
        .enumerate_pixels()
        .filter(|(x, ..)| (x * 3).abs_diff(width * 2) > 12);
    let differences: Vec<f32> = far
        .flat_map(|(x, _, pixel)| pixel.0.map(|v| (f32::from(v) - clean(x, width)).abs()))
        .collect();
    differences.iter().sum::<f32>() / differences.len() as f32
}

fn shown(job: &RenderJob, size: [u32; 2]) -> RgbImage {
    let renderer = Renderer::cpu();
    let preview = job.preview(&renderer, lumenark_image::View::full(size));
    let lumenark_image::Preview::Image(image) = preview.unwrap() else {
        panic!("rendered on the graphics card");
    };
    image::DynamicImage::from(image).to_rgb8()
}

fn run(session: &mut ImageSession) {
    let job = session.denoise_job().unwrap();
    let progress = NetworkProgress::default();
    let result = job.run(&Renderer::cpu(), &progress).unwrap();
    assert_eq!(
        progress.get(),
        if result.job.found.is_some() {
            progress.get()
        } else {
            1.0
        }
    );
    assert!(session.show_denoised(result));
}

#[test]
fn test_noise_disappears_and_comes_back() {
    let dir = tempfile::tempdir().unwrap();
    let size = [150, 100];
    let mut session = session(dir.path(), size[0], size[1]);
    let before = shown(&session.render_job(), size);
    assert!(noise(&before) > 14.0);
    assert!(session.denoise_job().is_none());
    let key = session.photo_key();

    session.set_ai_denoise(Some(AiDenoise {
        amount: 100.0,
        ..AiDenoise::default()
    }));
    let job = session.denoise_job().unwrap();
    assert!(job.is_slow());
    run(&mut session);
    assert!(session.is_denoise_shown() && session.denoise_job().is_none());
    assert!(session.photo_key() == key);
    let clean = shown(&session.render_job(), size);
    assert!(noise(&clean) < noise(&before) / 4.0, "{}", noise(&clean));
    // The edge is still there.
    let rows = |x: u32| (0..size[1]).map(move |y| (x, y));
    let average = |x: u32| {
        rows(x)
            .map(|(x, y)| f32::from(clean.get_pixel(x, y)[1]))
            .sum::<f32>()
            / size[1] as f32
    };
    assert!(average(103) - average(96) > 65.0);

    // The network does not run again for another amount.
    session.set_ai_denoise(Some(AiDenoise {
        amount: 50.0,
        ..AiDenoise::default()
    }));
    assert!(!session.denoise_job().unwrap().is_slow());
    run(&mut session);
    let half = shown(&session.render_job(), size);
    assert!(noise(&half) > noise(&clean) * 1.5 && noise(&half) < noise(&before) * 0.7);

    // Comparing with the photo before the edits shows its noise.
    let unedited = Shown {
        geometry: session.graph().geometry,
        mask: None,
        is_unedited: true,
    };
    assert_eq!(shown(&session.preview_job(&unedited), size), before);

    session.set_ai_denoise(None);
    assert!(!session.is_denoise_shown());
    assert!(session.show_noise_again() && !session.show_noise_again());
    assert_eq!(shown(&session.render_job(), size), before);
}

#[test]
fn test_exports_wait_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = session(dir.path(), 90, 60);
    let export = |session: &ImageSession, name: &str| {
        let (path, options) = (dir.path().join(name), options());
        let policy = OverwritePolicy::Overwrite;
        export_image_with_policy(None, &Renderer::cpu(), session, &path, options, policy).unwrap();
        let image = decode_image(&path).unwrap().image;
        image::DynamicImage::from(image.to_rgba8()).to_rgb8()
    };
    let before = export(&session, "before.png");
    session.set_ai_denoise(Some(AiDenoise::default()));
    // Nobody ran the job.
    let after = export(&session, "after.png");
    assert!(noise(&after) < noise(&before) / 2.0);
}

#[test]
fn test_other_noise_reduction_makes_room() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = session(dir.path(), 20, 20);
    let start = NoiseReduction {
        luminance: 20.0,
        color: 25.0,
        ..NoiseReduction::default()
    };
    session.graph.start = StartingDetail {
        noise_reduction: start,
        ..StartingDetail::default()
    };
    session.graph.base.noise_reduction = start;
    session.set_ai_denoise(Some(AiDenoise::default()));
    assert!(session.graph.base.noise_reduction.is_neutral());
    session.set_ai_denoise(None);
    assert_eq!(session.graph.base.noise_reduction, start);

    // What the user chose stays.
    session.graph.base.noise_reduction.luminance = 60.0;
    session.set_ai_denoise(Some(AiDenoise::default()));
    session.set_ai_denoise(None);
    assert_eq!(session.graph.base.noise_reduction.luminance, 60.0);
}

#[test]
fn test_stopping_and_results_of_other_photos() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = session(dir.path(), 40, 30);
    first.set_ai_denoise(Some(AiDenoise::default()));
    let progress = NetworkProgress::default();
    progress.cancel();
    let job = first.denoise_job().unwrap();
    let result = job.clone().run(&Renderer::cpu(), &progress);
    assert!(matches!(result, Err(ServiceError::Cancelled)));

    let result = job.run(&Renderer::cpu(), &NetworkProgress::default());
    let mut second = session(dir.path(), 40, 30);
    second.set_ai_denoise(Some(AiDenoise::default()));
    assert!(!second.show_denoised(result.unwrap()));
    assert!(!second.is_denoise_shown());

    second.graph.ai_denoise = Some(AiDenoise {
        network: AiDenoise::NETWORK + 1,
        ..AiDenoise::default()
    });
    let job = second.denoise_job().unwrap();
    let result = job.run(&Renderer::cpu(), &NetworkProgress::default());
    assert!(matches!(result, Err(ServiceError::UnknownDenoiseNetwork)));
}

/// Wrong margins would show the borders of the squares.
#[test]
fn test_squares_fit_together() {
    let dir = tempfile::tempdir().unwrap();
    let step = SIDE_ON_PROCESSOR - 2 * MARGIN;
    let session = session(dir.path(), step + 100, 64);
    let photo = &session.photo;
    let progress = NetworkProgress::default();
    let on_progress = |done| {
        progress.set(done);
        true
    };
    let network = &NETWORK.on_processor;
    let change = network.run_all(&FindNoise(photo), 2, &on_progress).unwrap();
    assert!((progress.get() - 1.0).abs() < 1e-3);
    let together = photo.without_noise(&change, 1.0);

    // The place where two squares meet is in the middle of this one.
    let start = [step as i32 - SIDE_ON_PROCESSOR as i32 / 2, -(MARGIN as i32)];
    let values = network
        .run(&photo.noise_square(start, SIDE_ON_PROCESSOR))
        .unwrap();
    let mut change = NoiseChange::new(photo.size());
    change.set_square(start, SIDE_ON_PROCESSOR, MARGIN, &values);
    let middle = photo.without_noise(&change, 1.0);
    let side = 32;
    let part = |photo: &Photo| photo.noise_square([step as i32 - side as i32 / 2, 16], side);
    for (one, other) in part(&together).iter().zip(part(&middle)) {
        assert!((one - other).abs() < 0.01, "{one} {other}");
    }
}
