//! Sharpening with a neural network: running it in the background for what the edits ask for. Its controls are those of
//! the other sharpening, because it is an adjustment of the background and of layers.

use std::sync::Arc;
use std::time::Duration;

use eframe::egui;
use lumenark_core::ImageId;
use lumenark_services::{ImageSession, NetworkProgress, ServiceError, SharpenJob, SharpenedPhoto};

use crate::app::LumenarkApp;
use crate::localization::{MessageArgs, MessageId, TECHNICAL_DETAILS};
use crate::tasks::{TaskError, TaskResult};

/// What is happening to the open photo, the one that it is compared with, and the latest capture in
/// the second window.
#[derive(Default)]
pub struct SharpenTool {
    running: Option<Running>,
    /// These are not tried again until the sharpening was turned off.
    failed: Vec<ImageId>,
}

struct Running {
    job: SharpenJob,
    progress: Arc<NetworkProgress>,
    /// What the network found already is used so fast that no progress is needed.
    is_slow: bool,
}

impl SharpenTool {
    /// Stop as soon as possible, because nobody needs the result.
    pub fn cancel(&self) {
        if let Some(running) = &self.running {
            running.progress.cancel();
        }
    }
}

fn is_used(session: &ImageSession) -> bool {
    !session.graph().sharpening_networks().is_empty()
}

impl LumenarkApp {
    /// How much is done for the open photo, from 0 to 1, if this takes long.
    fn sharpening_progress(&self) -> Option<f32> {
        let photo = self.session.as_ref()?.image_ref().id;
        let running = self.sharpen_tool.running.as_ref()?;
        (running.job.image_id() == photo && running.is_slow).then(|| running.progress.get())
    }

    /// Start what the edits of the shown photos ask for, and stop what they do not need any more.
    pub(crate) fn update_sharpening(&mut self, ctx: &egui::Context) {
        self.start_sharpening(ctx);
        let progress = self.sharpening_progress();
        self.adjustment_tools.sharpening_progress = progress;
        if progress.is_some() {
            ctx.request_repaint_after(Duration::from_millis(200));
        }
    }

    fn start_sharpening(&mut self, ctx: &egui::Context) {
        let mut has_changed = false;
        for session in [&mut self.session, &mut self.compare_session] {
            has_changed |= session.as_mut().is_some_and(|s| s.forget_sharpness());
        }
        let main = self.session.as_ref();
        let latest = self.second_window.latest.own_session(main);
        has_changed |= latest.is_some_and(|s| s.forget_sharpness());
        if has_changed {
            self.show_changed_photo();
        }

        let main = self.session.as_ref();
        let latest = self.second_window.latest.own_session(main);
        // The photos of the main window come first, because the user waits for them.
        let sessions = [main, self.compare_session.as_ref(), latest.as_deref()];
        let mut sessions = sessions.into_iter().flatten();
        let failed = &mut self.sharpen_tool.failed;
        failed.retain(|photo| {
            let mut sessions = sessions.clone();
            sessions.any(|session| session.image_ref().id == *photo && is_used(session))
        });
        let job_of = |session: &ImageSession| {
            let is_new = !failed.contains(&session.image_ref().id);
            is_new.then(|| session.sharpen_job()).flatten()
        };
        if let Some(running) = &self.sharpen_tool.running {
            let is_wanted = |session: &ImageSession| running.job.is_wanted(session);
            let mut in_main = [main, self.compare_session.as_ref()].into_iter().flatten();
            let holds_back_main =
                !in_main.clone().any(is_wanted) && in_main.any(|session| job_of(session).is_some());
            if holds_back_main || !sessions.any(is_wanted) {
                running.progress.cancel();
            }
            return;
        }
        let Some(job) = sessions.find_map(job_of) else {
            return;
        };
        let progress = Arc::new(NetworkProgress::default());
        self.sharpen_tool.running = Some(Running {
            job: job.clone(),
            progress: Arc::clone(&progress),
            is_slow: job.is_slow(),
        });
        let renderer = Arc::clone(&self.renderer);
        self.tasks.run(
            ctx,
            move || job.run(&renderer, &progress).map(Box::new),
            TaskResult::Sharpened,
        );
    }

    /// Show a photo sharper, if it is still open.
    pub(crate) fn finish_sharpening(&mut self, result: Result<Box<SharpenedPhoto>, TaskError>) {
        let running = self.sharpen_tool.running.take();
        let sharpened = match result {
            Ok(sharpened) => sharpened,
            Err(e) => {
                // A cancelled run is not an error.
                if let Some(ServiceError::Cancelled) = e.downcast_ref() {
                    return;
                }
                self.sharpen_tool
                    .failed
                    .extend(running.map(|r| r.job.image_id()));
                return self.show_task_error(MessageId::DevelopErrorAiSharpening, e.as_ref());
            }
        };
        let problem = sharpened.problem.clone();
        let latest = self.second_window.latest.session_mut();
        let session = [self.session.as_mut(), self.compare_session.as_mut(), latest]
            .into_iter()
            .flatten()
            .find(|session| sharpened.belongs_to(session));
        let Some(session) = session else { return };
        session.show_sharpened(*sharpened);
        self.show_changed_photo();
        if let Some(problem) = problem {
            let problem = problem.lines().next().unwrap_or_default();
            let args = MessageArgs::new().with(TECHNICAL_DETAILS, problem);
            self.show_message(MessageId::DevelopStatusAiSharpeningFallback, &args);
        }
    }
}
