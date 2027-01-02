//! Sharpens with a neural network that is part of the app (ADR-073).
//!
//! The edits only say how much of it to use, for the whole photo or in layers. The network needs some seconds, so
//! frontends run a [`SharpenJob`] on another thread, and then give its result to the session. Until then, the photo is
//! shown without it. Exports wait for it.

use std::sync::Arc;

use lumenark_core::{AiSharpening, EditGraph, ImageId};
use lumenark_image::{NoiseChange, Photo, Renderer, SharpnessChange};

use crate::develop::ai_denoise::{DenoiseJob, DenoisedPhoto};
use crate::develop::network::{Network, NetworkFile, NetworkProgress, OnProgress, SquareWork};
use crate::develop::session::ImageSession;
use crate::error::ServiceError;

/// How far around a pixel the network looks.
const MARGIN: u32 = 64;
const SIDE_ON_CARD: u32 = 1024;
const SIDE_ON_PROCESSOR: u32 = 512;

const FILE: NetworkFile = NetworkFile {
    name: "sharpen.onnx",
    bytes: include_bytes!("../../../../assets/sharpen/sharpen.onnx"),
    scale: 1,
};
static NETWORK: Network = Network::new(&FILE, SIDE_ON_CARD, SIDE_ON_PROCESSOR);

/// Collects what the network wants to change.
struct FindSharpness<'a>(&'a Photo);

impl SquareWork for FindSharpness<'_> {
    type Output = SharpnessChange;

    fn size(&self) -> [u32; 2] {
        self.0.size()
    }

    fn margin(&self) -> u32 {
        MARGIN
    }

    fn start(&self) -> SharpnessChange {
        SharpnessChange::new(self.0.size())
    }

    fn square(&self, start: [i32; 2], side: u32) -> Vec<f32> {
        self.0.noise_square(start, side)
    }

    fn add(&self, change: &mut SharpnessChange, start: [i32; 2], side: u32, values: &[f32]) {
        change.set_square(start, side, MARGIN, values);
    }
}

/// What the network found in the photo. It does not depend on any amount, not even on that of the noise removal.
#[derive(Clone)]
struct Found {
    network: u32,
    without_noise: bool,
    change: Arc<SharpnessChange>,
}

/// Finds what makes one photo sharp, which can run on another thread.
#[derive(Clone)]
pub struct SharpenJob {
    id: ImageId,
    /// What is shown now, maybe without its noise.
    photo: Arc<Photo>,
    original: Arc<Photo>,
    /// All noise of `original`, if the edits remove some of it. The network would take it for details.
    noise: Option<Arc<NoiseChange>>,
    networks: Vec<u32>,
    found: Option<Found>,
}

/// A photo with what its edits need for sharpening, for the session that it came from.
pub struct SharpenedPhoto {
    job: SharpenJob,
    photo: Arc<Photo>,
    /// Why the graphics card was not used, although there is one.
    pub problem: Option<String>,
}

impl SharpenedPhoto {
    /// Whether a session can [use](ImageSession::show_sharpened) it.
    pub fn belongs_to(&self, session: &ImageSession) -> bool {
        Arc::ptr_eq(&self.job.original, &session.denoising.original)
    }
}

impl SharpenJob {
    /// The job for a photo that is not in a session, and that still has its noise. `None` if its edits do not
    /// sharpen this way.
    fn new(original: Arc<Photo>, graph: &EditGraph) -> Option<Self> {
        let networks = graph.sharpening_networks();
        (!networks.is_empty()).then(|| Self {
            id: graph.image_id,
            photo: Arc::clone(&original),
            original,
            noise: None,
            networks,
            found: None,
        })
    }

    /// The same for a photo whose noise was removed meanwhile.
    fn after(self, denoised: &DenoisedPhoto) -> Self {
        Self {
            photo: denoised.photo(),
            noise: denoised.noise(),
            ..self
        }
    }

    pub fn image_id(&self) -> ImageId {
        self.id
    }

    /// What is known already, if it is still right.
    fn known(&self) -> Option<&Found> {
        self.found.as_ref().filter(|found| {
            self.networks == [found.network] && found.without_noise == self.noise.is_some()
        })
    }

    /// Whether the network has to look at the photo. Otherwise, this takes less than a second.
    pub fn is_slow(&self) -> bool {
        self.known().is_none()
    }

    /// Whether a session still needs what this job finds. What was found with noise is wrong without it, and the other way round.
    pub fn is_wanted(&self, session: &ImageSession) -> bool {
        let graph = session.graph();
        Arc::ptr_eq(&self.original, &session.denoising.original)
            && !graph.sharpening_networks().is_empty()
            && self.noise.is_some() == graph.ai_denoise.is_some()
    }

    /// Find what makes the photo sharp. Takes from less than a second to more than a minute.
    pub fn run(
        self,
        renderer: &Renderer,
        progress: &NetworkProgress,
    ) -> Result<SharpenedPhoto, ServiceError> {
        self.run_while(renderer, &|done| {
            progress.set(done);
            !progress.is_cancelled()
        })
    }

    fn run_while(
        mut self,
        renderer: &Renderer,
        on_progress: OnProgress<'_>,
    ) -> Result<SharpenedPhoto, ServiceError> {
        let mut problem = None;
        let found = match self.known() {
            Some(found) => found.clone(),
            None => {
                let change;
                (change, problem) = self.find(on_progress)?;
                Found {
                    network: AiSharpening::NETWORK,
                    without_noise: self.noise.is_some(),
                    change: Arc::new(change),
                }
            }
        };
        if !on_progress(1.0) {
            return Err(ServiceError::Cancelled);
        }
        let sharper = renderer.upload(self.photo.sharpened(&found.change));
        let photo = self.photo.with_sharper(Some(Arc::new(sharper)));
        self.found = Some(found);
        Ok(SharpenedPhoto {
            job: self,
            photo: Arc::new(photo),
            problem,
        })
    }

    fn find(
        &self,
        on_progress: OnProgress<'_>,
    ) -> Result<(SharpnessChange, Option<String>), ServiceError> {
        if self.networks != [AiSharpening::NETWORK] {
            return Err(ServiceError::UnknownSharpeningNetwork);
        }
        let clean;
        let photo = match &self.noise {
            Some(noise) => {
                clean = self.original.without_noise(noise, 1.0);
                &clean
            }
            None => &*self.original,
        };
        Ok(NETWORK.run(&FindSharpness(photo), on_progress)?)
    }
}

/// What networks have to do before all edits of a photo can be rendered, for exports and others that wait for it.
#[derive(Clone)]
pub struct PhotoNetworks {
    denoise: Option<DenoiseJob>,
    sharpen: Option<SharpenJob>,
}

impl PhotoNetworks {
    /// For a photo that is not in a session. `None` if its edits need no network.
    pub(crate) fn new(original: &Arc<Photo>, graph: &EditGraph) -> Option<Self> {
        Self::of(
            DenoiseJob::new(Arc::clone(original), graph),
            SharpenJob::new(Arc::clone(original), graph),
        )
    }

    fn of(denoise: Option<DenoiseJob>, sharpen: Option<SharpenJob>) -> Option<Self> {
        (denoise.is_some() || sharpen.is_some()).then_some(Self { denoise, sharpen })
    }

    /// The photo that shows all edits.
    pub(crate) fn run_while(
        self,
        renderer: &Renderer,
        on_progress: OnProgress<'_>,
    ) -> Result<Arc<Photo>, ServiceError> {
        let Some(mut sharpen) = self.sharpen else {
            let Some(denoise) = self.denoise else {
                return Err(ServiceError::Cancelled);
            };
            return Ok(denoise.run_while(renderer, on_progress)?.into_photo());
        };
        let mut before = 0.0;
        if let Some(denoise) = self.denoise {
            before = 0.5;
            let denoised = denoise.run_while(renderer, &|done| on_progress(done * before))?;
            sharpen = sharpen.after(&denoised);
        }
        let on_progress = |done| on_progress(before + done * (1.0 - before));
        Ok(sharpen.run_while(renderer, &on_progress)?.photo)
    }

    pub(crate) fn run(self, renderer: &Renderer) -> Result<Arc<Photo>, ServiceError> {
        self.run_while(renderer, &|_| true)
    }
}

/// What is known about the sharpness of the open photo.
#[derive(Default)]
pub(crate) struct FoundSharpness {
    found: Option<Found>,
    /// Whether the photo in the session has it.
    is_shown: bool,
}

impl FoundSharpness {
    /// The session shows another photo now.
    pub(crate) fn photo_changed(&mut self) {
        self.is_shown = false;
    }
}

impl ImageSession {
    /// Turn the sharpening of the whole photo with a network on or off, or change its amount. See
    /// [`Sharpening::set_ai`](lumenark_core::Sharpening::set_ai).
    pub fn set_ai_sharpening(&mut self, settings: Option<AiSharpening>) {
        let start = self.graph.start.sharpening;
        self.graph.base.sharpening.set_ai(settings, &start);
    }

    /// Whether the photo is as sharp as the edits ask for. If not, run the
    /// [`sharpen_job`](Self::sharpen_job).
    pub fn is_sharpness_shown(&self) -> bool {
        self.sharpness.is_shown || self.graph.sharpening_networks().is_empty()
    }

    /// What is needed to sharpen the photo as the edits ask for. `None` if nothing is missing, or if its noise must be
    /// removed first.
    pub fn sharpen_job(&self) -> Option<SharpenJob> {
        (self.is_denoise_shown() && !self.is_sharpness_shown())
            .then(|| self.any_sharpen_job())
            .flatten()
    }

    fn any_sharpen_job(&self) -> Option<SharpenJob> {
        let job = SharpenJob::new(Arc::clone(&self.denoising.original), &self.graph)?;
        Some(SharpenJob {
            photo: Arc::clone(&self.photo),
            noise: self.denoising.shown_noise(),
            found: self.sharpness.found.clone(),
            ..job
        })
    }

    /// What exports have to wait for.
    pub(crate) fn networks(&self) -> Option<PhotoNetworks> {
        let denoise = self.denoise_job();
        let is_missing = denoise.is_some() || !self.is_sharpness_shown();
        let sharpen = is_missing.then(|| self.any_sharpen_job()).flatten();
        PhotoNetworks::of(denoise, sharpen)
    }

    /// Free what only the sharpening needed, if the edits do not ask for it any more. This is fast. Returns whether
    /// something changed.
    pub fn forget_sharpness(&mut self) -> bool {
        if !self.sharpness.is_shown || !self.graph.sharpening_networks().is_empty() {
            return false;
        }
        self.photo = Arc::new(self.photo.with_sharper(None));
        self.sharpness.is_shown = false;
        true
    }

    /// Use the result of a job. Returns `false` if it belongs to another photo.
    pub fn show_sharpened(&mut self, sharpened: SharpenedPhoto) -> bool {
        if !sharpened.belongs_to(self) {
            return false;
        }
        let SharpenedPhoto { job, photo, .. } = sharpened;
        // The noise could have changed meanwhile. Then, another job is needed, but the network does not run again.
        if Arc::ptr_eq(&job.photo, &self.photo) {
            self.photo = photo;
            self.sharpness.is_shown = true;
        }
        self.sharpness.found = job.found;
        self.forget_sharpness();
        true
    }
}

#[cfg(test)]
mod tests;
