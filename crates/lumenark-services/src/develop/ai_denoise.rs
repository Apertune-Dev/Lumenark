//! Removes noise with a neural network that is part of the app (ADR-057).
//!
//! The edits only say how much noise to remove. The network needs some seconds, so frontends run a [`DenoiseJob`]
//! on another thread, and then give its result to the session. Until then, the photo is shown with its noise. Exports
//! wait for it.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

use lumenark_core::{AiDenoise, EditGraph, ImageId, NoiseReduction};
use lumenark_image::{NoiseChange, Photo, Renderer};

use crate::develop::network::{Network, NetworkFile, OnProgress, SquareWork};
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// How far around a pixel the network looks.
const MARGIN: u32 = 64;
const SIDE_ON_CARD: u32 = 1024;
const SIDE_ON_PROCESSOR: u32 = 512;

const FILE: NetworkFile = NetworkFile {
    name: "denoise.onnx",
    bytes: include_bytes!("../../../../assets/denoise/denoise.onnx"),
    scale: 1,
};
static NETWORK: Network = Network::new(&FILE, SIDE_ON_CARD, SIDE_ON_PROCESSOR);

/// Collects what the network wants to change.
struct FindNoise<'a>(&'a Photo);

impl SquareWork for FindNoise<'_> {
    type Output = NoiseChange;

    fn size(&self) -> [u32; 2] {
        self.0.size()
    }

    fn margin(&self) -> u32 {
        MARGIN
    }

    fn start(&self) -> NoiseChange {
        NoiseChange::new(self.0.size())
    }

    fn square(&self, start: [i32; 2], side: u32) -> Vec<f32> {
        self.0.noise_square(start, side)
    }

    fn add(&self, change: &mut NoiseChange, start: [i32; 2], side: u32, values: &[f32]) {
        change.set_square(start, side, MARGIN, values);
    }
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
        self,
        renderer: &Renderer,
        progress: &DenoiseProgress,
    ) -> Result<DenoisedPhoto, ServiceError> {
        self.run_while(renderer, &|done| {
            progress.set(done);
            !progress.is_cancelled()
        })
    }

    /// Like [`run`](Self::run), for work with a progress of its own.
    pub(crate) fn run_while(
        mut self,
        renderer: &Renderer,
        on_progress: OnProgress<'_>,
    ) -> Result<DenoisedPhoto, ServiceError> {
        let mut problem = None;
        let found = match self.found.take() {
            Some(found) => found,
            None => {
                let change;
                (change, problem) = self.find_noise(on_progress)?;
                Found {
                    network: self.settings.network,
                    change: Arc::new(change),
                }
            }
        };
        if !on_progress(1.0) {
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
        on_progress: OnProgress<'_>,
    ) -> Result<(NoiseChange, Option<String>), ServiceError> {
        if self.settings.network != AiDenoise::NETWORK {
            return Err(ServiceError::UnknownDenoiseNetwork);
        }
        Ok(NETWORK.run(&FindNoise(&self.original), on_progress)?)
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
