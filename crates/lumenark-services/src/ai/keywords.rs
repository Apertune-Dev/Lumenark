//! Keywords that a provider suggests for a photo.

use std::path::Path;

use image::ImageEncoder;
use lumenark_ai::{AiCapability, AiError, AiProvider, AiRequest, AiResult, ImagePayload};
use lumenark_image::{ImageError, decode_reduced};
use tokio_util::sync::CancellationToken;

use crate::error::ServiceError;

/// Longest side of photos for AI providers. Models reduce larger ones anyway.
const MAX_SIZE: f32 = 1024.0;
const JPEG_QUALITY: u8 = 85;
/// After so many failures one after another, the others would fail as well.
pub const MAX_AI_FAILURES: usize = 3;

/// Ask a provider for keywords. The caller checks before whether the user
/// [allows](crate::AiSettings::allows) sending photos to it.
pub async fn suggest_keywords(
    provider: &dyn AiProvider,
    image: ImagePayload,
    cancellation: CancellationToken,
) -> Result<Vec<String>, AiError> {
    let request = AiRequest {
        capability: AiCapability::AutoTagging,
        image: Some(image),
        parameters: serde_json::Value::Null,
        cancellation,
    };
    match provider.run(request).await?.result {
        AiResult::Tags(tags) => Ok(tags),
        _ => Err(AiError::Provider("The answer has no keywords".into())),
    }
}

/// A reduced version of a photo for AI providers, without its metadata. This is slow.
pub fn photo_for_ai(path: &Path) -> Result<ImagePayload, ServiceError> {
    let photo = decode_reduced(path)?.image.to_rgba8();
    let mut rgb = image::DynamicImage::ImageRgba8(photo).into_rgb8();
    let scale = MAX_SIZE / rgb.width().max(rgb.height()) as f32;
    if scale < 1.0 {
        let size = |size: u32| ((size as f32 * scale).round() as u32).max(1);
        let (width, height) = (size(rgb.width()), size(rgb.height()));
        rgb = image::imageops::thumbnail(&rgb, width, height);
    }
    let (width, height) = rgb.dimensions();
    let mut bytes = Vec::new();
    // Much smaller than PNG, which matters for a slow connection.
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY);
    encoder
        .write_image(rgb.as_raw(), width, height, image::ExtendedColorType::Rgb8)
        .map_err(|source| ImageError::EncodeMemory { source })?;
    Ok(ImagePayload {
        bytes,
        media_type: "image/jpeg",
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_photos_are_reduced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        for (size, expected) in [((3000, 2), (1024, 1)), ((60, 40), (60, 40))] {
            image::RgbImage::new(size.0, size.1).save(&path).unwrap();
            let photo = photo_for_ai(&path).unwrap();
            assert_eq!((photo.width, photo.height), expected);
            let sent = image::load_from_memory(&photo.bytes).unwrap();
            assert_eq!((sent.width(), sent.height()), expected);
        }
        assert!(photo_for_ai(&dir.path().join("missing.png")).is_err());
    }
}
