//! Calculations for the screen on another thread. Only the newest result matters, so these are
//! not tasks that the app waits for when it closes.

use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::thread;

use eframe::egui::{Context, ViewportId};

use crate::tasks::TaskError;

/// A running calculation. Its result is ignored if this is dropped.
pub struct Background<T>(Receiver<Result<T, TaskError>>);

/// Shows a new frame at the end, also after a panic.
struct RepaintAtEnd(Context);

impl Drop for RepaintAtEnd {
    fn drop(&mut self) {
        // This also draws the second window.
        self.0.request_repaint_of(ViewportId::ROOT);
    }
}

impl<T: Send + 'static> Background<T> {
    pub fn start<E: Into<TaskError>>(
        ctx: &Context,
        work: impl FnOnce() -> Result<T, E> + Send + 'static,
    ) -> Self {
        let (sender, receiver) = channel();
        let repaint = RepaintAtEnd(ctx.clone());
        let run = move || {
            let _repaint = repaint;
            // Dropped before `_repaint`, so that the new frame notices a panic.
            let sender = sender;
            // Fails only if nobody needs the result any more.
            let _ = sender.send(work().map_err(Into::into));
        };
        if let Err(e) = thread::Builder::new().name("preview".into()).spawn(run) {
            tracing::error!(error = %e, "Failed to start a thread");
        }
        Self(receiver)
    }

    /// The result, once it is there.
    pub fn result(&self) -> Option<Result<T, TaskError>> {
        match self.0.try_recv() {
            Ok(result) => Some(result),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("the calculation was interrupted".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::panic::resume_unwind;
    use std::time::{Duration, Instant};

    use super::*;

    fn wait<T: Send + 'static>(work: Background<T>) -> Result<T, TaskError> {
        /// Only reached if something is broken. Busy computers can take several seconds.
        const LIMIT: Duration = Duration::from_secs(60);

        let start = Instant::now();
        while start.elapsed() < LIMIT {
            if let Some(result) = work.result() {
                return result;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("no result");
    }

    #[test]
    fn test_results_errors_and_panics_arrive() {
        let ctx = Context::default();
        let start = |work: fn() -> Result<u8, TaskError>| wait(Background::start(&ctx, work));
        assert_eq!(start(|| Ok(7)).unwrap(), 7);
        assert_eq!(start(|| Err("no".into())).unwrap_err().to_string(), "no");
        // Like a panic, but without a backtrace, which can take longer than everything else.
        assert!(start(|| resume_unwind(Box::new("bug"))).is_err());
    }
}
