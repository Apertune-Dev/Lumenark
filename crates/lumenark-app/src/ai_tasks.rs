//! AI capability tasks: auto-tagging, denoise, and other AI operations.
//!
//! These methods bridge the UI and the AI provider system. They look up the
//! assigned provider from settings, prepare image data, run the provider on
//! a background thread, and apply results.

use std::sync::Arc;

use eframe::egui;
use image::ImageEncoder;
use lumenark_ai::{AiCapability, AiRequest, AiResult};
use lumenark_core::ImageId;
use lumenark_image::decode_reduced;
use tokio_util::sync::CancellationToken;

use crate::app::LumenarkApp;
use crate::tasks::TaskError;

impl LumenarkApp {
    /// Start auto-tagging the given photos using the assigned AI provider.
    ///
    /// Looks up the provider for the AutoTagging capability in settings,
    /// checks the cloud warning for remote providers, and starts one
    /// background task per photo.
    pub(crate) fn start_auto_tag(&mut self, ctx: &egui::Context, ids: &[ImageId]) {
        if ids.is_empty() {
            return;
        }

        // Look up the provider assigned to AutoTagging.
        let provider = match self.ai_provider_for(AiCapability::AutoTagging) {
            Ok(provider) => provider,
            Err(message) => {
                self.show_status(message);
                return;
            }
        };

        // Check the cloud warning for remote providers.
        if provider.is_remote() && !self.settings.ai.cloud_warning_acknowledged {
            self.show_status(
                "This provider sends image data off this machine. \
                 Acknowledge the cloud warning in Settings → AI first.",
            );
            return;
        }

        self.show_status(format!("Auto-tagging {} photos…", ids.len()));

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
            let ctx = ctx.clone();

            self.tasks.run_async(
                &ctx,
                async move {
                    // Load a reduced version of the photo.
                    let decoded = decode_reduced(&path).map_err(|e| Box::new(e) as TaskError)?;
                    let rgba = decoded.image.to_rgba8();
                    let (width, height) = (rgba.width(), rgba.height());

                    // Encode as PNG.
                    let mut png_bytes = Vec::new();
                    let encoder = image::codecs::png::PngEncoder::new(&mut png_bytes);
                    encoder
                        .write_image(
                            rgba.as_raw(),
                            width,
                            height,
                            image::ExtendedColorType::Rgba8,
                        )
                        .map_err(|e| Box::new(e) as TaskError)?;

                    // Run the AI provider.
                    let request = AiRequest {
                        capability: AiCapability::AutoTagging,
                        image: Some(lumenark_ai::ImagePayload {
                            png_bytes,
                            width,
                            height,
                        }),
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

    /// Look up the AI provider assigned to a capability.
    ///
    /// Returns a helpful error message if no provider is assigned or the
    /// provider is not registered.
    fn ai_provider_for(
        &self,
        capability: AiCapability,
    ) -> Result<Arc<dyn lumenark_ai::AiProvider>, String> {
        let key = format!("{capability:?}").to_lowercase();
        let Some(provider_id) = self.settings.ai.routing.get(&key) else {
            return Err(format!(
                "No AI provider assigned to {}. \
                 Assign one in Settings → AI.",
                capability.name()
            ));
        };
        self.ai_registry.get(provider_id).ok_or_else(|| {
            format!(
                "AI provider '{provider_id}' is not registered. \
                 Check Settings → AI."
            )
        })
    }

    /// Handle the result of an auto-tagging operation for one photo.
    pub(crate) fn finish_auto_tag(&mut self, id: ImageId, result: Result<Vec<String>, TaskError>) {
        let tags = match result {
            Ok(tags) => tags,
            Err(e) => {
                self.show_status(format!("Auto-tagging failed: {e}"));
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

        // Create or find each keyword and assign it to the photo.
        let mut applied = 0;
        for tag in &tags {
            let tag = tag.trim();
            if tag.is_empty() {
                continue;
            }
            // Use the existing keyword path logic (supports "Parent/Child").
            if let Err(e) = self.library.library.add_keyword_path(catalog, tag, &[id]) {
                tracing::warn!(error = %e, tag, "Failed to apply auto-tag");
                continue;
            }
            applied += 1;
        }

        if applied > 0 {
            self.show_status(format!(
                "Added {applied} keyword{} to photo",
                if applied == 1 { "" } else { "s" }
            ));
            self.library.thumbnails.invalidate(id);
        }
    }
}
