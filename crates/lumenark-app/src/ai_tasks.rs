//! AI capability tasks: auto-tagging, denoise, and other AI operations.
//!
//! These methods bridge the UI and the AI provider system. They look up the
//! assigned provider from settings, prepare image data, run the provider on
//! a background thread, and apply results.

use std::path::Path;
use std::sync::Arc;

use eframe::egui;
use image::ImageEncoder;
use lumenark_ai::{AiCapability, AiRequest, AiResult, ImagePayload};
use lumenark_core::ImageId;
use lumenark_image::decode_reduced;
use tokio_util::sync::CancellationToken;

use crate::app::LumenarkApp;
use crate::library::view::photo_count;
use crate::tasks::TaskError;

/// Longest side of photos for AI providers. Models reduce larger ones anyway.
const MAX_SIZE: f32 = 1024.0;

impl LumenarkApp {
    /// Start auto-tagging the given photos using the assigned AI provider.
    ///
    /// Looks up the provider for the AutoTagging capability in settings,
    /// checks whether photos may be sent to another computer, and starts one
    /// background task per photo.
    pub(crate) fn start_auto_tag(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        if ids.is_empty() {
            return;
        }

        // Look up the provider assigned to AutoTagging.
        let routing = &self.settings.ai.routing;
        let provider = self
            .ai_registry
            .for_capability(AiCapability::AutoTagging, routing);
        let Ok(provider) = provider else {
            return self.open_ai_settings("Choose how to suggest keywords in the settings first");
        };
        if provider.is_remote() && !self.settings.ai.cloud_warning_acknowledged {
            return self.open_ai_settings(
                "Allow sending photos to the other computer in the settings first",
            );
        }

        self.show_status(format!(
            "Looking for keywords for {}…",
            photo_count(ids.len())
        ));

        // Get photo paths from the catalog.
        let Some(catalog) = &self.catalog else {
            self.show_status("No catalog open");
            return;
        };

        for &id in ids {
            let Ok((image_ref, _)) = catalog.get_image(id) else {
                continue;
            };
            let path = image_ref.path.clone();
            let provider = Arc::clone(&provider);
            let queue = Arc::clone(&self.ai_queue);
            let ctx = ctx.clone();

            self.tasks.run_async(
                &ctx,
                async move {
                    // One after another, so that waiting does not count for the time limit.
                    let _turn = queue.acquire().await?;
                    let image = tokio::task::spawn_blocking(move || read_photo(&path)).await??;

                    // Run the AI provider.
                    let request = AiRequest {
                        capability: AiCapability::AutoTagging,
                        image: Some(image),
                        parameters: serde_json::Value::Null,
                        cancellation: CancellationToken::new(),
                    };

                    let response = provider
                        .run(request)
                        .await
                        .map_err(|e| Box::new(e) as TaskError)?;

                    // Extract tags from the response.
                    match response.result {
                        AiResult::Tags(tags) => Ok(tags),
                        _ => Err(Box::new(std::io::Error::new(
                            std::io::ErrorKind::InvalidData,
                            "Provider returned non-tag result for auto-tagging",
                        )) as TaskError),
                    }
                },
                move |result| crate::tasks::TaskResult::AiTagged { id, result },
            );
        }
    }

    /// Handle the result of an auto-tagging operation for one photo.
    pub(crate) fn finish_auto_tag(&mut self, id: ImageId, result: Result<Vec<String>, TaskError>) {
        let tags = match result {
            Ok(tags) => tags,
            Err(e) => {
                self.show_status(format!("No keywords could be suggested: {e}"));
                return;
            }
        };

        if tags.is_empty() {
            self.show_status("No keywords suggested");
            return;
        }

        let Some(catalog) = &self.catalog else {
            return;
        };

        // Names can contain "Parent/Child".
        let tags = tags.iter().map(|tag| tag.trim());
        let tags: Vec<_> = tags.filter(|tag| !tag.is_empty()).collect();
        let library = &mut self.library.library;
        let applied = library.add_keyword_paths(catalog, &tags, &[id]);

        if applied > 0 {
            self.show_status(format!(
                "Added {applied} keyword{} to photo",
                if applied == 1 { "" } else { "s" }
            ));
            self.library.thumbnails.invalidate(id);
            self.library.refresh();
        }
    }
}

/// A reduced version of a photo for AI providers.
fn read_photo(path: &Path) -> Result<ImagePayload, TaskError> {
    let mut rgba = decode_reduced(path)?.image.to_rgba8();
    let scale = MAX_SIZE / rgba.width().max(rgba.height()) as f32;
    if scale < 1.0 {
        let size = |size: u32| ((size as f32 * scale).round() as u32).max(1);
        let (width, height) = (size(rgba.width()), size(rgba.height()));
        rgba = image::imageops::thumbnail(&rgba, width, height);
    }
    let (width, height) = rgba.dimensions();
    let mut png_bytes = Vec::new();
    let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
    let color_type = image::ExtendedColorType::Rgba8;
    encoder.write_image(rgba.as_raw(), width, height, color_type)?;
    Ok(ImagePayload {
        png_bytes,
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
            let photo = read_photo(&path).unwrap();
            assert_eq!((photo.width, photo.height), expected);
            let sent = image::load_from_memory(&photo.png_bytes).unwrap();
            assert_eq!((sent.width(), sent.height()), expected);
        }
        assert!(read_photo(&dir.path().join("missing.png")).is_err());
    }
}
