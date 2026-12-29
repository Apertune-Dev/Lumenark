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

use crate::app::{AiProblem, LumenarkApp, ai_problem_status};
use crate::localization::{Localizer, MessageArgs, MessageId, StatusMessage};
use crate::tasks::TaskError;

/// Longest side of photos for AI providers. Models reduce larger ones anyway.
const MAX_SIZE: f32 = 1024.0;
const JPEG_QUALITY: u8 = 85;
/// After so many failures one after another, the others would fail as well.
const MAX_FAILURES: usize = 3;

/// Photos that a provider looks for keywords for.
pub(crate) struct KeywordSearch {
    cancellation: CancellationToken,
    /// Raw provider/product display name, not an app-owned translated label.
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
    /// The latest failure as neutral data, never a cached display string.
    problem: Option<AiProblem>,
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
        self.problem = Some(AiProblem::from_task(e));
        if reason.is_some_and(AiError::affects_all) || self.failures == MAX_FAILURES {
            self.cancel();
        }
    }

    /// Build the final status from neutral counts and the retained problem.
    /// The outer message and its inner problem both retain stable sources, so
    /// a later language change rebuilds both without a cached translated fragment.
    fn summary(&self, localization: &Localizer) -> StatusMessage {
        // The legacy single-photo failure displayed only the problem, without
        // the otherwise usual summary and cancellation clauses.
        if self.failed == 1
            && self.total == 1
            && let Some(problem) = &self.problem
        {
            return ai_problem_status(localization, problem);
        }
        let problem = self
            .problem
            .as_ref()
            .map(|problem| ai_problem_status(localization, problem));
        let tagged_kind = if self.tagged == 0 { "zero" } else { "nonzero" };
        let stopped_kind = if self.cancellation.is_cancelled() {
            "stopped"
        } else {
            "running"
        };
        let total = self.total.to_string();
        let args = MessageArgs::new()
            .with("tagged-kind", tagged_kind)
            .with("tagged", self.tagged)
            .with("stopped-kind", stopped_kind)
            .with("total", total.as_str())
            .with("failed", self.failed);
        StatusMessage::localized_with_problem(
            localization,
            MessageId::AiTagSummary,
            &args,
            problem,
            self.problem.is_some(),
        )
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
            return self.show_message(MessageId::AiKeywordWait, &MessageArgs::new());
        }

        let settings = &self.settings.ai;
        let Some(id) = settings.routing.get(AiCapability::AutoTagging.key()) else {
            let reason = StatusMessage::localized(
                &self.localization,
                MessageId::AiChooseProviderFirst,
                &MessageArgs::new(),
                false,
            );
            return self.open_ai_settings(reason);
        };
        let provider = match settings.provider(id, &self.api_keys) {
            Ok(provider) => provider,
            Err(error) => {
                let problem = AiProblem::Ai(error);
                let problem = ai_problem_status(&self.localization, &problem);
                let reason = StatusMessage::localized_with_problem(
                    &self.localization,
                    MessageId::AiKeywordsProviderError,
                    &MessageArgs::new(),
                    Some(problem),
                    false,
                );
                return self.open_ai_settings(reason);
            }
        };
        if !settings.allows(&*provider) {
            let reason = StatusMessage::localized(
                &self.localization,
                MessageId::AiAllowPhotosFirst,
                &MessageArgs::new(),
                false,
            );
            return self.open_ai_settings(reason);
        }

        // Get photo paths from the catalog.
        let Some(catalog) = &self.catalog else {
            self.show_message(MessageId::AiNoCatalogOpen, &MessageArgs::new());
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
                        _ => Err(AiError::NoKeywords.into()),
                    }
                },
                move |result| crate::tasks::TaskResult::AiTagged { id, result },
            );
        }
        let args = MessageArgs::new()
            .with("count", search.total)
            .with("provider", search.provider.as_str());
        self.show_message(MessageId::AiKeywordStart, &args);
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
        let status = search.summary(&self.localization);
        self.show_status_message(status);
    }

    /// Show which provider looks for keywords, and how far it is.
    pub(crate) fn ui_keyword_progress(&mut self, ui: &mut egui::Ui) {
        let localization = Arc::clone(&self.localization);
        let Some(search) = &self.keyword_search else {
            return;
        };
        if search.cancellation.is_cancelled() {
            ui.label(localization.text(MessageId::LibraryStopping));
        } else if ui
            .small_button(localization.text(MessageId::ActionStop))
            .clicked()
        {
            search.cancel();
        }
        let args = MessageArgs::new().with("provider", search.provider.as_str());
        let hint = localization.format(MessageId::AiKeywordProgressHint, &args);
        let bar = egui::ProgressBar::new(search.done as f32 / search.total as f32);
        ui.add(bar.desired_width(80.0)).on_hover_text(hint);
        let done = search.done.to_string();
        let total = search.total.to_string();
        let args = MessageArgs::new()
            .with("done", done.as_str())
            .with("total", total.as_str());
        ui.label(localization.format(MessageId::AiKeywordProgressCount, &args));
        if let Some(server) = &search.server {
            let color = ui.visuals().warn_fg_color;
            let args = MessageArgs::new().with("provider", search.provider.as_str());
            let provider = localization.format(MessageId::AiKeywordCloudProvider, &args);
            let args = MessageArgs::new().with("server", server.as_str());
            let hint = localization.format(MessageId::AiKeywordCloudHint, &args);
            ui.colored_label(color, provider).on_hover_text(hint);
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
        let localization = Localizer::bootstrap();
        let mut one = search(1);
        one.count(&Err(AiError::Provider("Too dark".into()).into()));
        let summary = one.summary(&localization);
        assert_eq!(summary.text(), "Too dark");
        assert!(summary.is_error());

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
        let summary = wrong_key.summary(&localization);
        assert_eq!(summary.text(), expected);
        assert!(summary.is_error());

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
        let localization = Localizer::bootstrap();
        let mut canceled = search(2);
        canceled.cancel();
        canceled.count(&Err(AiError::Cancelled.into()));
        canceled.count(&Err(AiError::Cancelled.into()));
        assert!(!canceled.summary(&localization).is_error());
    }

    #[test]
    fn test_summary_preserves_every_english_plural_and_presence_branch() {
        let localization = Localizer::bootstrap();
        let empty = search(2);
        assert_eq!(
            empty.summary(&localization).text(),
            "No keywords were added"
        );

        let mut one = search(2);
        one.tagged = 1;
        assert_eq!(
            one.summary(&localization).text(),
            "Added keywords to 1 photo"
        );

        let stopped = search(2);
        stopped.cancel();
        assert_eq!(
            stopped.summary(&localization).text(),
            "No keywords were added, and stopped before all 2 were done"
        );

        let mut many = search(1000);
        many.tagged = 1000;
        many.cancel();
        assert_eq!(
            many.summary(&localization).text(),
            "Added keywords to 1000 photos, and stopped before all 1000 were done"
        );

        let mut failed = search(2);
        failed.count(&Err(AiError::Provider("first".into()).into()));
        failed.count(&Err(AiError::Provider("second".into()).into()));
        assert_eq!(
            failed.summary(&localization).text(),
            "No keywords were added. 2 photos failed: second"
        );
    }

    #[test]
    fn test_no_keywords_is_a_stable_app_owned_problem() {
        let localization = Localizer::bootstrap();
        let mut search = search(1);
        search.count(&Err(AiError::NoKeywords.into()));
        let summary = search.summary(&localization);
        assert_eq!(summary.text(), "The answer has no keywords");
        assert!(summary.is_error());
        assert!(!AiError::NoKeywords.affects_all());
    }
}
