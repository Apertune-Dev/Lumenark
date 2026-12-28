//! Removing noise with a neural network: the controls in the Detail tab, and running it in the background.

use std::sync::Arc;

use eframe::egui;
use lumenark_core::{AiDenoise, ImageId};
use lumenark_services::{DenoiseProgress, DenoisedPhoto, ServiceError};

use crate::app::LumenarkApp;
use crate::develop::adjustments_panel::strength;
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// What is happening to the open photo and the one that it is compared with.
#[derive(Default)]
pub struct DenoiseTool {
    running: Option<Running>,
    /// It is not tried again with the same settings.
    failed: Option<(ImageId, AiDenoise)>,
}

struct Running {
    photo: ImageId,
    settings: AiDenoise,
    progress: Arc<DenoiseProgress>,
    /// Another amount is calculated so fast that no progress is needed.
    is_slow: bool,
}

impl DenoiseTool {
    /// Stop as soon as possible, because nobody needs the result.
    pub fn cancel(&self) {
        if let Some(running) = &self.running {
            running.progress.cancel();
        }
    }
}

impl LumenarkApp {
    /// Render the controls for the whole photo.
    pub(crate) fn ui_denoise(&mut self, ui: &mut egui::Ui) {
        let Some(session) = &self.session else { return };
        let photo = session.image_ref().id;
        let before = session.graph().ai_denoise;
        let mut settings = before.unwrap_or_default();
        let mut is_on = before.is_some();
        ui.toggle(&mut is_on, "AI noise removal").on_hover_text(
            "For photos taken with little light. A neural network on this computer removes the noise \
             and keeps the details. The photo is not sent anywhere",
        );
        ui.add_enabled_ui(is_on, |ui| {
            strength(
                ui,
                "Amount",
                &mut settings.amount,
                AiDenoise::DEFAULT_AMOUNT,
            );
        });
        let running = self.denoise_tool.running.as_ref();
        if let Some(running) = running.filter(|r| r.photo == photo && r.is_slow && is_on) {
            let done = running.progress.get();
            ui.weak(format!("Removing noise… {:.0}%", done * 100.0));
            let bar = egui::ProgressBar::new(done).desired_height(6.0);
            ui.add(bar);
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }
        ui.add_space(8.0);
        let after = is_on.then_some(settings);
        if after != before
            && let Some(session) = &mut self.session
        {
            session.set_ai_denoise(after);
            self.denoise_tool.failed = None;
            self.mark_edits_dirty();
        }
    }

    /// Start what the edits of the shown photos ask for, and stop what they do not need any more.
    pub(crate) fn update_denoise(&mut self, ctx: &egui::Context) {
        let mut has_changed = false;
        for session in [&mut self.session, &mut self.compare_session] {
            has_changed |= session.as_mut().is_some_and(|s| s.show_noise_again());
        }
        if has_changed {
            self.show_changed_noise();
        }

        let sessions = [&self.session, &self.compare_session];
        let mut sessions = sessions.into_iter().flatten();
        if let Some(running) = &self.denoise_tool.running {
            // The network does not depend on the amount, so its work is not lost.
            let is_needed = sessions.any(|session| {
                session.image_ref().id == running.photo && session.graph().ai_denoise.is_some()
            });
            if !is_needed {
                running.progress.cancel();
            }
            return;
        }
        let failed = self.denoise_tool.failed;
        let job = sessions.find_map(|session| {
            let settings = session.graph().ai_denoise?;
            let photo = session.image_ref().id;
            (failed != Some((photo, settings)))
                .then(|| session.denoise_job())
                .flatten()
                .map(|job| (photo, settings, job))
        });
        let Some((photo, settings, job)) = job else {
            return;
        };
        let progress = Arc::new(DenoiseProgress::default());
        self.denoise_tool.running = Some(Running {
            photo,
            settings,
            progress: Arc::clone(&progress),
            is_slow: job.is_slow(),
        });
        let renderer = Arc::clone(&self.renderer);
        self.tasks.run(
            ctx,
            move || job.run(&renderer, &progress).map(Box::new),
            TaskResult::Denoised,
        );
    }

    /// Show a photo without its noise, if it is still open.
    pub(crate) fn finish_denoise(&mut self, result: Result<Box<DenoisedPhoto>, TaskError>) {
        let running = self.denoise_tool.running.take();
        let denoised = match result {
            Ok(denoised) => denoised,
            Err(e) => {
                if let Some(ServiceError::Cancelled) = e.downcast_ref() {
                    return;
                }
                self.denoise_tool.failed = running.map(|r| (r.photo, r.settings));
                return self.show_error("Failed to remove the noise", e.as_ref());
            }
        };
        let problem = denoised.problem.clone();
        let session = [&mut self.session, &mut self.compare_session]
            .into_iter()
            .filter_map(Option::as_mut)
            .find(|session| denoised.belongs_to(session));
        let Some(session) = session else { return };
        session.show_denoised(*denoised);
        self.show_changed_noise();
        if let Some(problem) = problem {
            let problem = problem.lines().next().unwrap_or_default();
            self.show_status(format!(
                "Removed noise without the graphics card, which is slower ({problem})"
            ));
        }
    }

    fn show_changed_noise(&mut self) {
        self.invalidate_previews();
        self.compare_preview.invalidate();
        self.histogram.invalidate();
    }
}
