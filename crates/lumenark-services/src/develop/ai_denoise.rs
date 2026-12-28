//! Removes noise with a neural network that is part of the app (ADR-057).
//!
//! The edits only say how much noise to remove. The network needs some seconds, so frontends run a [`DenoiseJob`]
//! on another thread, and then give its result to the session. Until then, the photo is shown with its noise. Exports
//! wait for it.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use lumenark_ai::ModelAdapter;
use lumenark_core::{AiDenoise, EditGraph, ImageId, NoiseReduction};
use lumenark_image::{NoiseChange, Photo, Renderer};
use tracing::{info, warn};
use tract_onnx::prelude::*;

use crate::ai::{PreparedModel, RuntimeChoice, has_graphics_card, prepare_bytes};
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

const NETWORK: &[u8] = include_bytes!("../../../../assets/denoise/denoise.onnx");

/// How far around a pixel the network looks. Squares overlap by this on each side.
const MARGIN: u32 = 64;
/// Size of the squares with their margins. Larger ones need more memory, and smaller ones more time.
const SIDE_ON_CARD: u32 = 1024;
const SIDE_ON_PROCESSOR: u32 = 512;

/// The network, prepared for a graphics card or the processor. This takes a moment, so it happens once.
struct Prepared {
    side: u32,
    choice: RuntimeChoice,
    model: OnceLock<Result<PreparedModel, String>>,
}

static ON_CARD: Prepared = Prepared {
    side: SIDE_ON_CARD,
    choice: RuntimeChoice::Wgpu,
    model: OnceLock::new(),
};
static ON_PROCESSOR: Prepared = Prepared {
    side: SIDE_ON_PROCESSOR,
    choice: RuntimeChoice::Cpu,
    model: OnceLock::new(),
};

impl Prepared {
    fn get(&self) -> Result<&PreparedModel, ServiceError> {
        let prepare = || {
            let adapter = ModelAdapter::default();
            let name = Path::new("denoise.onnx");
            prepare_bytes(name, NETWORK, &adapter, self.side, self.side, self.choice)
                .map_err(|e| e.to_string())
        };
        let model = self.model.get_or_init(prepare).as_ref();
        model.map_err(|e| ServiceError::Denoise(e.clone()))
    }

    /// What the network wants to change in one square.
    fn run(&self, square: &[f32]) -> Result<Vec<f32>, ServiceError> {
        let failed = |e: TractError| ServiceError::Denoise(format!("{e:#}"));
        let side = self.side as usize;
        let input = Tensor::from_shape(&[1, 3, side, side], square).map_err(failed)?;
        let outputs = self
            .get()?
            .runnable
            .run(tvec!(input.into_tvalue()))
            .map_err(failed)?;
        let output = outputs
            .first()
            .ok_or_else(|| ServiceError::Denoise("the network has no result".into()))?;
        let values = output.to_plain_array_view::<f32>().map_err(failed)?;
        let values: Vec<f32> = values.iter().copied().collect();
        if values.len() != square.len() || values.iter().any(|value| !value.is_finite()) {
            return Err(ServiceError::Denoise(
                "the network returned something else than colors".into(),
            ));
        }
        Ok(values)
    }

    /// Run the network for all squares of a photo.
    fn find_noise(
        &self,
        photo: &Photo,
        threads: usize,
        progress: &DenoiseProgress,
    ) -> Result<NoiseChange, ServiceError> {
        // Only once, and not by all threads at the same time.
        self.get()?;
        let starts = squares(photo.size(), self.side - 2 * MARGIN);
        let change = Mutex::new(NoiseChange::new(photo.size()));
        let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let work = || -> Result<(), ServiceError> {
            while let Some(start) = starts.get(next.fetch_add(1, Ordering::Relaxed)) {
                if progress.is_cancelled() {
                    return Err(ServiceError::Cancelled);
                }
                let start = start.map(|place| place as i32 - MARGIN as i32);
                let values = self.run(&photo.noise_square(start, self.side))?;
                change
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .set_square(start, self.side, MARGIN, &values);
                let done = done.fetch_add(1, Ordering::Relaxed) + 1;
                progress.set(done as f32 / starts.len() as f32);
            }
            Ok(())
        };
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..threads.clamp(1, starts.len().max(1)))
                .map(|_| scope.spawn(work))
                .collect();
            workers.into_iter().try_for_each(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
        })?;
        Ok(change.into_inner().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Where the squares without their margins start, so that they cover the photo.
fn squares([width, height]: [u32; 2], step: u32) -> Vec<[u32; 2]> {
    (0..height)
        .step_by(step as usize)
        .flat_map(|y| (0..width).step_by(step as usize).map(move |x| [x, y]))
        .collect()
}

/// How far a [`DenoiseJob`] is, for the user, who can also stop it.
#[derive(Default)]
pub struct DenoiseProgress {
    /// In thousandths.
    done: AtomicUsize,
    is_cancelled: AtomicBool,
}

impl DenoiseProgress {
    /// From 0 to 1.
    pub fn get(&self) -> f32 {
        self.done.load(Ordering::Relaxed) as f32 / 1000.0
    }

    fn set(&self, done: f32) {
        self.done
            .fetch_max((done * 1000.0) as usize, Ordering::Relaxed);
    }

    /// Stop soon. The job returns [`ServiceError::Cancelled`] then.
    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }
}

/// What the network found in the photo. It does not depend on the amount.
#[derive(Clone)]
struct Found {
    network: u32,
    change: Arc<NoiseChange>,
}

/// Removes the noise of one photo, which can run on another thread.
#[derive(Clone)]
pub struct DenoiseJob {
    id: ImageId,
    original: Arc<Photo>,
    settings: AiDenoise,
    found: Option<Found>,
}

/// A photo without noise, for the session that it came from.
pub struct DenoisedPhoto {
    job: DenoiseJob,
    photo: Arc<Photo>,
    /// Why the graphics card was not used, although there is one.
    pub problem: Option<String>,
}

impl DenoisedPhoto {
    /// Whether a session can [show](ImageSession::show_denoised) it.
    pub fn belongs_to(&self, session: &ImageSession) -> bool {
        Arc::ptr_eq(&self.job.original, &session.denoising.original)
    }

    pub(crate) fn into_photo(self) -> Arc<Photo> {
        self.photo
    }
}

impl DenoiseJob {
    /// The job for a photo that is not in a session. `None` if its edits remove no noise this way.
    pub(crate) fn new(original: Arc<Photo>, graph: &EditGraph) -> Option<Self> {
        Some(Self {
            id: graph.image_id,
            original,
            settings: wanted(graph)?,
            found: None,
        })
    }

    pub fn image_id(&self) -> ImageId {
        self.id
    }

    /// Whether the network has to look at the photo. Otherwise, only the amount changes, which is fast.
    pub fn is_slow(&self) -> bool {
        self.found.is_none()
    }

    /// Remove the noise. Takes from less than a second to more than a minute.
    pub fn run(
        mut self,
        renderer: &Renderer,
        progress: &DenoiseProgress,
    ) -> Result<DenoisedPhoto, ServiceError> {
        let mut problem = None;
        let found = match self.found.take() {
            Some(found) => found,
            None => {
                let change;
                (change, problem) = self.find_noise(progress)?;
                Found {
                    network: self.settings.network,
                    change: Arc::new(change),
                }
            }
        };
        if progress.is_cancelled() {
            return Err(ServiceError::Cancelled);
        }
        let strength = self.settings.amount / 100.0;
        let photo = self.original.without_noise(&found.change, strength);
        self.found = Some(found);
        Ok(DenoisedPhoto {
            job: self,
            photo: Arc::new(renderer.upload(photo)),
            problem,
        })
    }

    fn find_noise(
        &self,
        progress: &DenoiseProgress,
    ) -> Result<(NoiseChange, Option<String>), ServiceError> {
        if self.settings.network != AiDenoise::NETWORK {
            return Err(ServiceError::UnknownDenoiseNetwork);
        }
        let started = std::time::Instant::now();
        let mut problem = None;
        if has_graphics_card() {
            match ON_CARD.find_noise(&self.original, 1, progress) {
                Ok(change) => {
                    info!(seconds = started.elapsed().as_secs_f32(), "Removed noise");
                    return Ok((change, None));
                }
                Err(ServiceError::Cancelled) => return Err(ServiceError::Cancelled),
                Err(e) => {
                    warn!(error = %e, "Removing noise without the graphics card");
                    problem = Some(e.to_string());
                }
            }
        }
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let change = ON_PROCESSOR.find_noise(&self.original, threads, progress)?;
        info!(
            seconds = started.elapsed().as_secs_f32(),
            "Removed noise on the processor"
        );
        Ok((change, problem))
    }
}

/// What the edits ask for, if it has an effect.
fn wanted(graph: &EditGraph) -> Option<AiDenoise> {
    graph.ai_denoise.filter(|settings| settings.amount > 0.0)
}

/// The open photo with and without its noise.
pub(crate) struct Denoising {
    /// The photo as it was decoded.
    pub(crate) original: Arc<Photo>,
    /// What the photo in the session shows.
    shown: Option<AiDenoise>,
    found: Option<Found>,
}

impl Denoising {
    pub(crate) fn new(original: Arc<Photo>) -> Self {
        Self {
            original,
            shown: None,
            found: None,
        }
    }
}

impl ImageSession {
    /// Turn the removal of noise with a network on or off, or change its amount.
    ///
    /// The other noise reduction would only cost details then, so it is turned off if the user did not
    /// change it, and comes back with the noise.
    pub fn set_ai_denoise(&mut self, settings: Option<AiDenoise>) {
        let start = self.graph.start.noise_reduction;
        let off = NoiseReduction {
            luminance: 0.0,
            color: 0.0,
            ..start
        };
        let current = &mut self.graph.base.noise_reduction;
        match (self.graph.ai_denoise.is_some(), settings.is_some()) {
            (false, true) if *current == start => *current = off,
            (true, false) if *current == off => *current = start,
            _ => {}
        }
        self.graph.ai_denoise = settings.map(|settings| AiDenoise {
            amount: settings.amount.clamp(0.0, 100.0),
            ..settings
        });
    }

    /// Whether the photo is shown with the noise that the edits ask for. If not, run the
    /// [`denoise_job`](Self::denoise_job).
    pub fn is_denoise_shown(&self) -> bool {
        self.denoising.shown == wanted(&self.graph)
    }

    /// What is needed to show the photo as the edits ask for. `None` if nothing is missing.
    pub fn denoise_job(&self) -> Option<DenoiseJob> {
        if self.is_denoise_shown() {
            return None;
        }
        let mut job = DenoiseJob::new(Arc::clone(&self.denoising.original), &self.graph)?;
        let network = job.settings.network;
        let found = self.denoising.found.as_ref();
        job.found = found.filter(|found| found.network == network).cloned();
        Some(job)
    }

    /// Show the photo with its noise again, if the edits do not remove it any more. This is
    /// fast. Returns whether something changed.
    pub fn show_noise_again(&mut self) -> bool {
        if self.denoising.shown.is_none() || wanted(&self.graph).is_some() {
            return false;
        }
        self.photo = Arc::clone(&self.denoising.original);
        self.denoising.shown = None;
        true
    }

    /// Show the result of a job. Returns `false` if it belongs to another photo.
    pub fn show_denoised(&mut self, denoised: DenoisedPhoto) -> bool {
        if !denoised.belongs_to(self) {
            return false;
        }
        let DenoisedPhoto { job, photo, .. } = denoised;
        self.denoising.found = job.found;
        self.denoising.shown = Some(job.settings);
        self.photo = photo;
        // The edits could have changed meanwhile.
        self.show_noise_again();
        true
    }
}

#[cfg(test)]
mod tests;
