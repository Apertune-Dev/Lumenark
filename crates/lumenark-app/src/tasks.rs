//! Background task management (ADR-006).
//!
//! CPU-intensive operations (decoding, export, CPU rendering) run on
//! background threads so the UI never blocks. Results are delivered
//! through channels polled in the update loop.

use std::path::PathBuf;
use std::sync::Arc;

use image::RgbaImage;
use tokio::runtime::Runtime;
use tokio::sync::mpsc;

/// Messages sent from background threads to the UI.
#[allow(dead_code)] // Decoded variant reserved for future async decode integration
pub enum TaskResult {
    /// An image was decoded and is ready to display.
    Decoded { path: PathBuf, image: RgbaImage },
    /// An export completed.
    Exported {
        path: PathBuf,
        result: Result<(), String>,
    },
    /// A background task failed.
    Failed { context: String, error: String },
}

/// Manages the tokio runtime and background task channels.
///
/// Infrastructure for ADR-006. The runtime and channels are active;
/// individual task methods are wired into app flows incrementally.
pub struct TaskManager {
    runtime: Runtime,
    sender: mpsc::UnboundedSender<TaskResult>,
    receiver: mpsc::UnboundedReceiver<TaskResult>,
}

impl TaskManager {
    pub fn new() -> Self {
        let runtime = Runtime::new().expect("Failed to create tokio runtime");
        let (sender, receiver) = mpsc::unbounded_channel();
        Self {
            runtime,
            sender,
            receiver,
        }
    }

    /// Decode an image file on a background thread.
    #[allow(dead_code)] // Wired when async decode is integrated
    pub fn decode_image(&self, path: PathBuf) {
        let sender = self.sender.clone();
        self.runtime
            .spawn_blocking(move || match lumenark_image::decode_image(&path) {
                Ok(image) => {
                    let _ = sender.send(TaskResult::Decoded { path, image });
                }
                Err(e) => {
                    let _ = sender.send(TaskResult::Failed {
                        context: "Failed to decode image".to_string(),
                        error: e.to_string(),
                    });
                }
            });
    }

    /// Encode a pre-rendered image to disk on a background thread.
    ///
    /// Rendering happens on the UI thread (GPU-accelerated, fast).
    /// Encoding (JPEG/PNG compression) is the slow part moved off-thread.
    #[allow(dead_code)] // Wired when async export is integrated
    pub fn encode_export(&self, image: Arc<RgbaImage>, destination: PathBuf, quality: u8) {
        let sender = self.sender.clone();
        self.runtime.spawn_blocking(move || {
            let result = lumenark_image::encode_image(&image, &destination, quality)
                .map_err(|e| e.to_string());
            let _ = sender.send(TaskResult::Exported {
                path: destination,
                result,
            });
        });
    }

    /// Poll for completed tasks. Call this every frame.
    ///
    /// Returns all pending results, or an empty vector if none are ready.
    pub fn poll(&mut self) -> Vec<TaskResult> {
        let mut results = Vec::new();
        while let Ok(result) = self.receiver.try_recv() {
            results.push(result);
        }
        results
    }
}

impl Default for TaskManager {
    fn default() -> Self {
        Self::new()
    }
}
