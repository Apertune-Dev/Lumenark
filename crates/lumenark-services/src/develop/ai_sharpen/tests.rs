use std::path::Path;
use std::sync::Mutex;

use image::{Rgb, RgbImage};
use lumenark_core::{AiDenoise, ColorSpace, Sharpening};
use lumenark_image::{BitDepth, EncodeOptions, OutputColor, decode_image};

use super::*;
use crate::export::{ExportJob, OverwritePolicy, export_image_with_policy};
use crate::{RenderJob, open_image};

/// Width of the edge in the photo.
const SOFT: f32 = 3.0;

/// Two grey areas with a soft edge between them, in the middle.
fn soft_photo(width: u32, height: u32) -> RgbImage {
    RgbImage::from_fn(width, height, |x, _| {
        let far = (x as f32 + 0.5 - width as f32 / 2.0) / SOFT;
        Rgb([(130.0 + 50.0 * far.tanh()) as u8; 3])
    })
}

fn session(folder: &Path, size: [u32; 2]) -> ImageSession {
    let path = folder.join("photo.png");
    soft_photo(size[0], size[1]).save(&path).unwrap();
    open_image(None, &Renderer::cpu(), &path).unwrap()
}

/// The largest step from one pixel to the next in the middle row.
fn steepest(image: &RgbImage) -> u8 {
    let y = image.height() / 2;
    let values: Vec<u8> = (0..image.width())
        .map(|x| image.get_pixel(x, y)[1])
        .collect();
    let steps = values.windows(2).map(|pair| pair[1].abs_diff(pair[0]));
    steps.max().unwrap()
}

fn shown(job: &RenderJob, size: [u32; 2]) -> RgbImage {
    let preview = job.preview(&Renderer::cpu(), lumenark_image::View::full(size));
    let lumenark_image::Preview::Image(image) = preview.unwrap() else {
        panic!("rendered on the graphics card");
    };
    image::DynamicImage::from(image).to_rgb8()
}

fn amount(amount: f32) -> Option<AiSharpening> {
    Some(AiSharpening {
        amount,
        ..AiSharpening::default()
    })
}

fn run(session: &mut ImageSession) {
    let job = session.sharpen_job().unwrap();
    let result = job.run(&Renderer::cpu(), &NetworkProgress::default());
    assert!(session.show_sharpened(result.unwrap()));
}

fn denoise(session: &mut ImageSession) {
    let job = session.denoise_job().unwrap();
    let result = job.run(&Renderer::cpu(), &NetworkProgress::default());
    assert!(session.show_denoised(result.unwrap()));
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

#[test]
fn test_edges_become_sharp_and_soft_again() {
    let dir = tempfile::tempdir().unwrap();
    let size = [96, 64];
    let mut session = session(dir.path(), size);
    let before = shown(&session.render_job(), size);
    assert!(session.sharpen_job().is_none() && session.is_sharpness_shown());

    session.set_ai_sharpening(amount(100.0));
    assert!(!session.is_sharpness_shown());
    assert!(session.sharpen_job().unwrap().is_slow());
    // Nothing is wrong until it is done.
    assert_eq!(shown(&session.render_job(), size), before);
    run(&mut session);
    assert!(session.is_sharpness_shown() && session.sharpen_job().is_none());
    let sharp = shown(&session.render_job(), size);
    let (most, least) = (steepest(&sharp), steepest(&before));
    assert!(most >= least + 3, "{least} {most}");
    // Smooth areas stay.
    for x in [4, size[0] - 5] {
        let [before, after] = [&before, &sharp].map(|image| image.get_pixel(x, 30)[1]);
        assert!(before.abs_diff(after) <= 2, "{before} {after}");
    }

    // Another amount is only another way to show the same.
    session.set_ai_sharpening(amount(50.0));
    assert!(session.is_sharpness_shown());
    let half = steepest(&shown(&session.render_job(), size));
    assert!(least < half && half < most, "{least} {half} {most}");

    session.set_ai_sharpening(None);
    assert!(session.forget_sharpness() && !session.forget_sharpness());
    assert_eq!(shown(&session.render_job(), size), before);
    // What the network found is still known.
    session.set_ai_sharpening(amount(100.0));
    assert!(!session.sharpen_job().unwrap().is_slow());
    run(&mut session);
    assert_eq!(shown(&session.render_job(), size), sharp);
}

#[test]
fn test_noise_is_removed_first() {
    let dir = tempfile::tempdir().unwrap();
    let size = [80, 64];
    let mut session = session(dir.path(), size);
    session.set_ai_sharpening(amount(100.0));
    run(&mut session);
    session.set_ai_denoise(Some(AiDenoise::default()));
    assert!(session.sharpen_job().is_none(), "its noise is still there");
    denoise(&mut session);
    assert!(!session.is_sharpness_shown());
    // It looks again, because noise can hide details.
    assert!(session.sharpen_job().unwrap().is_slow());
    run(&mut session);
    assert!(session.is_sharpness_shown());

    session.set_ai_denoise(Some(AiDenoise {
        amount: 30.0,
        ..AiDenoise::default()
    }));
    denoise(&mut session);
    assert!(!session.sharpen_job().unwrap().is_slow());
    run(&mut session);

    session.set_ai_denoise(None);
    session.show_noise_again();
    assert!(!session.is_sharpness_shown());
    assert!(session.sharpen_job().unwrap().is_slow());
}

#[test]
fn test_result_from_before_the_noise_changed() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = session(dir.path(), [64, 64]);
    session.set_ai_sharpening(amount(100.0));
    let job = session.sharpen_job().unwrap();
    let result = job
        .clone()
        .run(&Renderer::cpu(), &NetworkProgress::default());
    assert!(job.is_wanted(&session));
    session.set_ai_denoise(Some(AiDenoise::default()));
    assert!(!job.is_wanted(&session), "it found details in the noise");
    denoise(&mut session);
    assert!(session.show_sharpened(result.unwrap()));
    assert!(session.is_denoise_shown() && !session.is_sharpness_shown());
}

#[test]
fn test_exports_wait_for_it() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = session(dir.path(), [90, 64]);
    let export = |session: &ImageSession, name: &str| {
        let (path, policy) = (dir.path().join(name), OverwritePolicy::Overwrite);
        export_image_with_policy(None, &Renderer::cpu(), session, &path, options(), policy)
            .unwrap();
        let image = decode_image(&path).unwrap().image;
        image::DynamicImage::from(image.to_rgba8()).to_rgb8()
    };
    let before = export(&session, "before.png");
    session.set_ai_sharpening(amount(100.0));
    // Nobody ran the job.
    let waited = export(&session, "waited.png");
    assert!(steepest(&waited) >= steepest(&before) + 3);
    run(&mut session);
    assert_eq!(export(&session, "shown.png"), waited);
    // Noise is removed first, also here.
    session.set_ai_denoise(Some(AiDenoise::default()));
    let waited = export(&session, "both.png");
    denoise(&mut session);
    run(&mut session);
    assert_eq!(export(&session, "both shown.png"), waited);
}

#[test]
fn test_stop_an_export_during_the_network() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = session(dir.path(), [40, 30]);
    session.set_ai_sharpening(amount(100.0));
    let export = |name: &str, on_progress: OnProgress<'_>| {
        let path = dir.path().join(name);
        let policy = OverwritePolicy::Overwrite;
        let job = ExportJob::new(None, &session, &path, options(), policy).unwrap();
        job.run_while(&Renderer::cpu(), on_progress)
            .map(|_| path.exists())
    };
    let stopped = export("stopped.png", &|_| false);
    assert!(matches!(stopped, Err(ServiceError::Cancelled)));
    assert!(!dir.path().join("stopped.png").exists());
    let told = Mutex::new(Vec::new());
    let done = export("done.png", &|done| {
        told.lock().unwrap().push(done);
        true
    });
    assert!(done.unwrap() && !told.lock().unwrap().is_empty());
}

#[test]
fn test_other_sharpening_makes_room() {
    let dir = tempfile::tempdir().unwrap();
    let mut session = session(dir.path(), [20, 20]);
    let start = Sharpening {
        amount: 40.0,
        ..Sharpening::default()
    };
    session.graph.start.sharpening = start;
    session.graph.base.sharpening = start;
    session.set_ai_sharpening(amount(80.0));
    assert_eq!(session.graph.base.sharpening.amount, 0.0);
    session.set_ai_sharpening(amount(90.0));
    session.set_ai_sharpening(None);
    assert_eq!(session.graph.base.sharpening, start);

    // Also if the user had turned it off.
    session.graph.base.sharpening.amount = 0.0;
    session.set_ai_sharpening(amount(80.0));
    session.set_ai_sharpening(None);
    assert_eq!(session.graph.base.sharpening.amount, 0.0);

    // What the user chose stays.
    session.graph.base.sharpening.amount = 60.0;
    session.set_ai_sharpening(amount(80.0));
    assert_eq!(session.graph.base.sharpening.amount, 60.0);
    session.set_ai_sharpening(None);
    assert_eq!(session.graph.base.sharpening.amount, 60.0);
}

#[test]
fn test_stopping_and_results_of_other_photos() {
    let dir = tempfile::tempdir().unwrap();
    let mut first = session(dir.path(), [40, 30]);
    first.set_ai_sharpening(amount(100.0));
    let progress = NetworkProgress::default();
    progress.cancel();
    let job = first.sharpen_job().unwrap();
    let result = job.clone().run(&Renderer::cpu(), &progress);
    assert!(matches!(result, Err(ServiceError::Cancelled)));

    let result = job.run(&Renderer::cpu(), &NetworkProgress::default());
    let mut second = session(dir.path(), [40, 30]);
    second.set_ai_sharpening(amount(100.0));
    assert!(!second.show_sharpened(result.unwrap()));
    assert!(!second.is_sharpness_shown());

    second.set_ai_sharpening(Some(AiSharpening {
        network: AiSharpening::NETWORK + 1,
        ..AiSharpening::default()
    }));
    let job = second.sharpen_job().unwrap();
    let result = job.run(&Renderer::cpu(), &NetworkProgress::default());
    assert!(matches!(
        result,
        Err(ServiceError::UnknownSharpeningNetwork)
    ));
}

/// Wrong margins would show the borders of the squares.
#[test]
fn test_squares_fit_together() {
    let dir = tempfile::tempdir().unwrap();
    let step = SIDE_ON_PROCESSOR - 2 * MARGIN;
    let session = session(dir.path(), [step * 2, 64]);
    let photo = &session.photo;
    let network = &NETWORK.on_processor;
    let change = network.run_all(&FindSharpness(photo), 2, &|_| true);
    let together = photo.sharpened(&change.unwrap());

    // The place where two squares meet, and the soft edge, are in the middle of this one.
    let start = [step as i32 - SIDE_ON_PROCESSOR as i32 / 2, -(MARGIN as i32)];
    let values = network
        .run(&photo.noise_square(start, SIDE_ON_PROCESSOR))
        .unwrap();
    let mut change = SharpnessChange::new(photo.size());
    change.set_square(start, SIDE_ON_PROCESSOR, MARGIN, &values);
    let middle = photo.sharpened(&change);
    let side = 32;
    let part = |photo: &Photo| photo.noise_square([step as i32 - side as i32 / 2, 16], side);
    for (one, other) in part(&together).iter().zip(part(&middle)) {
        assert!((one - other).abs() < 0.01, "{one} {other}");
    }
}
