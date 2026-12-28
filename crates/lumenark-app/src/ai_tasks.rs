//! AI capability tasks: auto-tagging, denoise, and other AI operations.
//!
//! These methods bridge the UI and the AI provider system. They look up the
//! assigned provider from settings, prepare image data, run the provider on
//! a background thread, and apply results.

use std::path::Path;
use std::sync::Arc;

use eframe::egui;
use image::ImageEncoder;
use lumenark_ai::{AiCapability, AiError, AiProvider, AiRequest, AiResult, ImagePayload};
use lumenark_core::ImageId;
use lumenark_image::decode_reduced;
use tokio_util::sync::CancellationToken;

use crate::app::LumenarkApp;
use crate::library::view::photo_count;
use crate::tasks::TaskError;

/// Longest side of photos for AI providers. Models reduce larger ones anyway.
const MAX_SIZE: f32 = 1024.0;
const JPEG_QUALITY: u8 = 85;
/// After so many failures one after another, the others would fail as well.
const MAX_FAILURES: usize = 3;

/// Photos that a provider looks for keywords for.
pub(crate) struct KeywordSearch {
    cancellation: CancellationToken,
    provider: String,
    /// The server that sees the photos, if it is not this computer.
    server: Option<String>,
    total: usize,
    done: usize,
    /// Photos that got keywords.
    tagged: usize,
    failed: usize,
    /// Failures since the last success.
    failures: usize,
    problem: Option<String>,
}

impl KeywordSearch {
    fn new(provider: &dyn AiProvider, total: usize) -> Self {
        Self {
            cancellation: CancellationToken::new(),
            provider: provider.display_name().to_string(),
            server: provider.server().filter(|_| provider.is_remote()),
            total,
            done: 0,
            tagged: 0,
            failed: 0,
            failures: 0,
            problem: None,
        }
    }

    pub(crate) fn cancel(&self) {
        self.cancellation.cancel();
    }

    /// Count a photo. Stops if the others would fail as well.
    fn count(&mut self, result: &Result<Vec<String>, TaskError>) {
        self.done += 1;
        let Err(e) = result else {
            self.failures = 0;
            return;
        };
        let reason = e.downcast_ref::<AiError>();
        if matches!(reason, Some(AiError::Cancelled)) {
            return;
        }
        self.failed += 1;
        self.failures += 1;
        self.problem = Some(e.to_string());
        if reason.is_some_and(AiError::affects_all) || self.failures == MAX_FAILURES {
            self.cancel();
        }
    }

    /// What happened, and whether something went wrong.
    fn summary(&self) -> (String, bool) {
        let mut text = match self.tagged {
            0 => "No keywords were added".to_string(),
            tagged => format!("Added keywords to {}", photo_count(tagged)),
        };
        if self.cancellation.is_cancelled() {
            text = format!("{text}, and stopped before all {} were done", self.total);
        }
        if let Some(problem) = &self.problem {
            text = match self.failed {
                1 if self.total == 1 => problem.clone(),
                failed => format!("{text}. {} failed: {problem}", photo_count(failed)),
            };
        }
        (text, self.problem.is_some())
    }
}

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
        if self.keyword_search.is_some() {
            return self.show_status("Wait for the other photos, or stop looking for keywords");
        }

        let settings = &self.settings.ai;
        let Some(id) = settings.routing.get(AiCapability::AutoTagging.key()) else {
            return self.open_ai_settings("Choose how to suggest keywords in the settings first");
        };
        let provider = match settings.provider(id, &self.api_keys) {
            Ok(provider) => provider,
            Err(e) => return self.open_ai_settings(&format!("Keywords cannot be suggested: {e}")),
        };
        if !settings.allows(&*provider) {
            return self
                .open_ai_settings("Allow sending photos to the provider in the settings first");
        }

        // Get photo paths from the catalog.
        let Some(catalog) = &self.catalog else {
            self.show_status("No catalog open");
            return;
        };
        let photos = ids.iter().filter_map(|&id| catalog.get_image(id).ok());
        let photos: Vec<_> = photos.map(|(photo, _)| (photo.id, photo.path)).collect();
        if photos.is_empty() {
            return;
        }
        let search = KeywordSearch::new(&*provider, photos.len());

        for (id, path) in photos {
            let provider = Arc::clone(&provider);
            let queue = Arc::clone(&self.ai_queue);
            let cancellation = search.cancellation.clone();
            self.tasks.run_async(
                ctx,
                async move {
                    // One after another, so that waiting does not count for the time limit.
                    let _turn = queue.acquire().await?;
                    if cancellation.is_cancelled() {
                        return Err(AiError::Cancelled.into());
                    }
                    let image = tokio::task::spawn_blocking(move || read_photo(&path)).await??;
                    let request = AiRequest {
                        capability: AiCapability::AutoTagging,
                        image: Some(image),
                        parameters: serde_json::Value::Null,
                        cancellation,
                    };
                    match provider.run(request).await?.result {
                        AiResult::Tags(tags) => Ok(tags),
                        _ => Err(AiError::Provider("The answer has no keywords".into()).into()),
                    }
                },
                move |result| crate::tasks::TaskResult::AiTagged { id, result },
            );
        }
        self.show_status(format!(
            "Looking for keywords for {} with {}…",
            photo_count(search.total),
            search.provider
        ));
        self.keyword_search = Some(search);
    }

    /// Handle the result of an auto-tagging operation for one photo.
    pub(crate) fn finish_auto_tag(&mut self, id: ImageId, result: Result<Vec<String>, TaskError>) {
        let Some(mut search) = self.keyword_search.take() else {
            return;
        };
        search.count(&result);
        if let (Ok(tags), Some(catalog)) = (result, &self.catalog) {
            let tags: Vec<_> = tags.iter().map(String::as_str).collect();
            let library = &mut self.library.library;
            if library.add_keyword_paths(catalog, &tags, &[id]) > 0 {
                search.tagged += 1;
                self.library.thumbnails.invalidate(id);
                self.library.refresh();
            }
        }
        if search.done < search.total {
            self.keyword_search = Some(search);
            return;
        }
        let (text, is_error) = search.summary();
        // AI statuses are migrated with that UI area.
        self.show_legacy_status(text, is_error);
    }

    /// Show which provider looks for keywords, and how far it is.
    pub(crate) fn ui_keyword_progress(&mut self, ui: &mut egui::Ui) {
        let Some(search) = &self.keyword_search else {
            return;
        };
        if search.cancellation.is_cancelled() {
            ui.label("Stopping…");
        } else if ui.small_button("Stop").clicked() {
            search.cancel();
        }
        let hint = format!("Looking for keywords with {}", search.provider);
        let bar = egui::ProgressBar::new(search.done as f32 / search.total as f32);
        ui.add(bar.desired_width(80.0)).on_hover_text(hint);
        ui.label(format!("{} of {}", search.done, search.total));
        if let Some(server) = &search.server {
            let color = ui.visuals().warn_fg_color;
            ui.colored_label(color, format!("☁ {}", search.provider))
                .on_hover_text(format!("Photos are sent to {server}"));
        }
    }
}

/// A reduced version of a photo for AI providers, without its metadata.
fn read_photo(path: &Path) -> Result<ImagePayload, TaskError> {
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
    encoder.write_image(rgb.as_raw(), width, height, image::ExtendedColorType::Rgb8)?;
    Ok(ImagePayload {
        bytes,
        media_type: "image/jpeg",
        width,
        height,
    })
}

#[cfg(test)]
mod tests {
    use lumenark_ai::StubProvider;

    use super::*;

    #[test]
    fn test_photos_are_reduced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.png");
        for (size, expected) in [((3000, 2), (1024, 1)), ((60, 40), (60, 40))] {
            image::RgbImage::new(size.0, size.1).save(&path).unwrap();
            let photo = read_photo(&path).unwrap();
            assert_eq!((photo.width, photo.height), expected);
            let sent = image::load_from_memory(&photo.bytes).unwrap();
            assert_eq!((sent.width(), sent.height()), expected);
        }
        assert!(read_photo(&dir.path().join("missing.png")).is_err());
    }

    fn search(total: usize) -> KeywordSearch {
        KeywordSearch::new(&StubProvider::new("Stub", &[]), total)
    }

    #[test]
    fn test_search_stops_when_all_would_fail() {
        let mut one = search(1);
        one.count(&Err(AiError::Provider("Too dark".into()).into()));
        assert_eq!(one.summary(), ("Too dark".into(), true));

        let mut wrong_key = search(10);
        wrong_key.count(&Ok(vec!["sea".into()]));
        wrong_key.tagged = 1;
        assert!(!wrong_key.cancellation.is_cancelled());
        wrong_key.count(&Err(AiError::Unusable("Wrong key".into()).into()));
        assert!(wrong_key.cancellation.is_cancelled());
        for _ in 0..8 {
            wrong_key.count(&Err(AiError::Cancelled.into()));
        }
        assert_eq!((wrong_key.done, wrong_key.failed), (10, 1));
        let expected = "Added keywords to 1 photo, and stopped before all 10 were done. \
                        1 photo failed: Wrong key";
        assert_eq!(wrong_key.summary(), (expected.into(), true));

        let mut unlucky = search(10);
        let failure = || Err(AiError::Provider("Too dark".into()).into());
        unlucky.count(&failure());
        unlucky.count(&failure());
        unlucky.count(&Ok(Vec::new()));
        unlucky.count(&failure());
        unlucky.count(&failure());
        assert!(!unlucky.cancellation.is_cancelled());
        unlucky.count(&failure());
        assert!(unlucky.cancellation.is_cancelled());
    }

    #[test]
    fn test_canceling_is_not_an_error() {
        let mut canceled = search(2);
        canceled.cancel();
        canceled.count(&Err(AiError::Cancelled.into()));
        canceled.count(&Err(AiError::Cancelled.into()));
        assert!(!canceled.summary().1);
    }
}
