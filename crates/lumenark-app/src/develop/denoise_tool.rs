//! Removing noise with a neural network: the controls in the Detail tab, and running it in the background.

use std::sync::Arc;

use eframe::egui;
use lumenark_core::{AiDenoise, ImageId};
use lumenark_services::{DenoisedPhoto, ImageSession, NetworkProgress, ServiceError};

use crate::app::LumenarkApp;
use crate::develop::adjustments_panel::strength_localized;
use crate::localization::{MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};
use crate::toggle::ToggleUi;

/// What is happening to the open photo, the one that it is compared with, and the latest capture in
/// the second window.
#[derive(Default)]
pub struct DenoiseTool {
    running: Option<Running>,
    /// It is not tried again with the same settings.
    failed: Vec<(ImageId, AiDenoise)>,
}

struct Running {
    photo: ImageId,
    settings: AiDenoise,
    progress: Arc<NetworkProgress>,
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
        let localization = self.localization.clone();
        let Some(session) = &self.session else { return };
        let photo = session.image_ref().id;
        let before = session.graph().ai_denoise;
        let mut settings = before.unwrap_or_default();
        let mut is_on = before.is_some();
        ui.toggle(
            &mut is_on,
            localization.text(MessageId::DevelopDenoiseToggle),
        )
        .on_hover_text(localization.text(MessageId::DevelopDenoiseToggleHint));
        ui.add_enabled_ui(is_on, |ui| {
            strength_localized(
                ui,
                &localization,
                MessageId::DevelopDenoiseAmount,
                &MessageArgs::new(),
                &mut settings.amount,
                AiDenoise::DEFAULT_AMOUNT,
            );
        });
        let running = self.denoise_tool.running.as_ref();
        if let Some(running) = running.filter(|r| r.photo == photo && r.is_slow && is_on) {
            let done = running.progress.get();
            // The raw formatted percentage; the % unit stays in the message.
            let percent = format!("{:.0}", done * 100.0);
            let args = MessageArgs::new().with("percent", percent.as_str());
            ui.weak(localization.format(MessageId::DevelopDenoiseProgress, &args));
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
            self.denoise_tool.failed.clear();
            self.mark_edits_dirty();
        }
    }

    /// Start what the edits of the shown photos ask for, and stop what they do not need any more.
    pub(crate) fn update_denoise(&mut self, ctx: &egui::Context) {
        let mut has_changed = false;
        for session in [&mut self.session, &mut self.compare_session] {
            has_changed |= session.as_mut().is_some_and(|s| s.show_noise_again());
        }
        let main = self.session.as_ref();
        let latest = self.second_window.latest.own_session(main);
        has_changed |= latest.is_some_and(|s| s.show_noise_again());
        if has_changed {
            self.show_changed_photo();
        }

        let main = self.session.as_ref();
        let latest = self.second_window.latest.own_session(main);
        // The photos of the main window come first, because the user waits for them.
        let sessions = [main, self.compare_session.as_ref(), latest.as_deref()];
        let mut sessions = sessions.into_iter().flatten();
        let failed = &self.denoise_tool.failed;
        let job_of = |session: &ImageSession| {
            let settings = session.graph().ai_denoise?;
            let photo = session.image_ref().id;
            (!failed.contains(&(photo, settings)))
                .then(|| session.denoise_job())
                .flatten()
                .map(|job| (photo, settings, job))
        };
        if let Some(running) = &self.denoise_tool.running {
            // The network does not depend on the amount, so its work is not lost.
            let is_wanted = |session: &ImageSession| {
                session.image_ref().id == running.photo && session.graph().ai_denoise.is_some()
            };
            let mut in_main = [main, self.compare_session.as_ref()].into_iter().flatten();
            let holds_back_main =
                !in_main.clone().any(is_wanted) && in_main.any(|session| job_of(session).is_some());
            if holds_back_main || !sessions.any(is_wanted) {
                running.progress.cancel();
            }
            return;
        }
        let job = sessions.find_map(job_of);
        let Some((photo, settings, job)) = job else {
            return;
        };
        let progress = Arc::new(NetworkProgress::default());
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
                // A cancelled run is not an error; keep this suppression.
                if let Some(ServiceError::Cancelled) = e.downcast_ref() {
                    return;
                }
                let failed = running.map(|r| (r.photo, r.settings));
                self.denoise_tool.failed.extend(failed);
                return self.show_task_error(MessageId::DevelopErrorDenoise, e.as_ref());
            }
        };
        let problem = denoised.problem.clone();
        let latest = self.second_window.latest.session_mut();
        let session = [self.session.as_mut(), self.compare_session.as_mut(), latest]
            .into_iter()
            .flatten()
            .find(|session| denoised.belongs_to(session));
        let Some(session) = session else { return };
        session.show_denoised(*denoised);
        self.show_changed_photo();
        if let Some(problem) = problem {
            // The raw fallback problem text goes only through technical-details
            // in the localized wrapper, and stays verbatim after a language
            // change because the status keeps the message ID and owned args.
            let problem = problem.lines().next().unwrap_or_default();
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, problem);
            self.show_message(MessageId::DevelopStatusDenoiseFallback, &args);
        }
    }

    /// Render a photo again whose pixels changed, and not only its edits.
    pub(crate) fn show_changed_photo(&mut self) {
        self.invalidate_previews();
        self.compare_preview.invalidate();
        self.histogram.invalidate();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::localization::Localizer;

    #[test]
    fn denoise_progress_is_one_complete_message_with_a_percent_arg() {
        let localization = Localizer::bootstrap();
        // Mirror ui_denoise: the raw formatted percentage; the % unit and the
        // ellipsis stay in the message, so nothing is concatenated.
        let progress = |done: f32| {
            let percent = format!("{:.0}", done * 100.0);
            let args = MessageArgs::new().with("percent", percent.as_str());
            localization.format(MessageId::DevelopDenoiseProgress, &args)
        };
        assert_eq!(progress(0.43), "Removing noise… 43%");
        assert_eq!(progress(0.0), "Removing noise… 0%");
        assert_eq!(progress(1.0), "Removing noise… 100%");
    }

    #[test]
    fn denoise_fallback_wraps_the_raw_problem_as_technical_details() {
        let localization = Localizer::bootstrap();
        // The raw fallback problem text goes only through technical-details in
        // the localized wrapper and stays verbatim.
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::DevelopStatusDenoiseFallback, &args),
            "Removed noise without the graphics card, which is slower (disk failure)"
        );
        // The operation error keeps its context with the raw diagnostic.
        let args = MessageArgs::new().with(TECHNICAL_DETAILS, "disk failure");
        assert_eq!(
            localization.format(MessageId::DevelopErrorDenoise, &args),
            "Failed to remove the noise: disk failure"
        );
    }
}
