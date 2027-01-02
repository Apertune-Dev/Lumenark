//! Runs the neural networks of the app that change photos, square by square.

use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

use lumenark_ai::ModelAdapter;
use tracing::{info, warn};
use tract_onnx::prelude::*;

use crate::ai::{PreparedModel, RuntimeChoice, has_graphics_card, prepare_bytes};
use crate::error::ServiceError;

/// Why a network has no result.
#[derive(Debug)]
pub(crate) enum NetworkError {
    Cancelled,
    Failed(String),
}

impl NetworkError {
    fn new(error: &TractError) -> Self {
        Self::Failed(format!("{error:#}"))
    }
}

impl From<NetworkError> for ServiceError {
    fn from(error: NetworkError) -> Self {
        match error {
            NetworkError::Cancelled => Self::Cancelled,
            NetworkError::Failed(reason) => Self::Network(reason),
        }
    }
}

/// How far a network is, for the user, who can also stop it.
#[derive(Default)]
pub struct NetworkProgress {
    /// In thousandths.
    done: AtomicUsize,
    is_cancelled: AtomicBool,
}

impl NetworkProgress {
    /// From 0 to 1.
    pub fn get(&self) -> f32 {
        self.done.load(Ordering::Relaxed) as f32 / 1000.0
    }

    pub(crate) fn set(&self, done: f32) {
        self.done
            .fetch_max((done * 1000.0) as usize, Ordering::Relaxed);
    }

    /// Stop soon. The job returns [`ServiceError::Cancelled`] then.
    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }
}

/// Gets how much is done, from 0 to 1. Returns whether to go on.
pub(crate) type OnProgress<'a> = &'a (dyn Fn(f32) -> bool + Sync);

/// A network for squares of one size, prepared for a graphics card or the processor. This takes a
/// moment, so it happens once.
pub(crate) struct Prepared {
    name: &'static str,
    bytes: &'static [u8],
    /// Size of the squares with their margins. Larger ones need more memory, and smaller ones more time.
    pub side: u32,
    /// How many times larger the result is.
    scale: u32,
    choice: RuntimeChoice,
    model: OnceLock<Result<PreparedModel, String>>,
}

impl Prepared {
    const fn new(file: &NetworkFile, side: u32, choice: RuntimeChoice) -> Self {
        Self {
            name: file.name,
            bytes: file.bytes,
            side,
            scale: file.scale,
            choice,
            model: OnceLock::new(),
        }
    }

    fn get(&self) -> Result<&PreparedModel, NetworkError> {
        let prepare = || {
            let adapter = ModelAdapter {
                expected_scale: self.scale,
                ..ModelAdapter::default()
            };
            let (name, side) = (Path::new(self.name), self.side);
            prepare_bytes(name, self.bytes, &adapter, side, side, self.choice)
                .map_err(|e| e.to_string())
        };
        let model = self.model.get_or_init(prepare).as_ref();
        model.map_err(|e| NetworkError::Failed(e.clone()))
    }

    /// What the network returns for one square.
    pub fn run(&self, square: &[f32]) -> Result<Vec<f32>, NetworkError> {
        let failed = |e: TractError| NetworkError::new(&e);
        let side = self.side as usize;
        let input = Tensor::from_shape(&[1, 3, side, side], square).map_err(failed)?;
        let model = &self.get()?.runnable;
        let outputs = model.run(tvec!(input.into_tvalue())).map_err(failed)?;
        let output = outputs
            .first()
            .ok_or_else(|| NetworkError::Failed("the network has no result".into()))?;
        let values = output.to_plain_array_view::<f32>().map_err(failed)?;
        let values: Vec<f32> = values.iter().copied().collect();
        let count = square.len() * (self.scale * self.scale) as usize;
        if values.len() != count || values.iter().any(|value| !value.is_finite()) {
            let message = "the network returned something else than colors";
            return Err(NetworkError::Failed(message.into()));
        }
        Ok(values)
    }

    /// Run the network for all squares of a photo.
    pub fn run_all<T: Send>(
        &self,
        work: &impl SquareWork<Output = T>,
        threads: usize,
        on_progress: OnProgress<'_>,
    ) -> Result<T, NetworkError> {
        // Only once, and not by all threads at the same time.
        self.get()?;
        let margin = work.margin();
        let starts = squares(work.size(), self.side - 2 * margin);
        let output = Mutex::new(work.start());
        let (next, done) = (AtomicUsize::new(0), AtomicUsize::new(0));
        let run = || -> Result<(), NetworkError> {
            while let Some(start) = starts.get(next.fetch_add(1, Ordering::Relaxed)) {
                let part = |done: usize| done as f32 / starts.len() as f32;
                if !on_progress(part(done.load(Ordering::Relaxed))) {
                    return Err(NetworkError::Cancelled);
                }
                let start = start.map(|place| place as i32 - margin as i32);
                let values = self.run(&work.square(start, self.side))?;
                let mut output = output.lock().unwrap_or_else(PoisonError::into_inner);
                work.add(&mut output, start, self.side, &values);
                drop(output);
                on_progress(part(done.fetch_add(1, Ordering::Relaxed) + 1));
            }
            Ok(())
        };
        std::thread::scope(|scope| {
            let workers: Vec<_> = (0..threads.clamp(1, starts.len().max(1)))
                .map(|_| scope.spawn(run))
                .collect();
            workers.into_iter().try_for_each(|worker| {
                worker
                    .join()
                    .unwrap_or_else(|panic| std::panic::resume_unwind(panic))
            })
        })?;
        Ok(output.into_inner().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Where the squares without their margins start, so that they cover the photo.
fn squares([width, height]: [u32; 2], step: u32) -> Vec<[u32; 2]> {
    (0..height)
        .step_by(step as usize)
        .flat_map(|y| (0..width).step_by(step as usize).map(move |x| [x, y]))
        .collect()
}

/// What a network does with a photo.
pub(crate) trait SquareWork: Sync {
    type Output: Send;

    /// Width and height of the photo.
    fn size(&self) -> [u32; 2];

    /// How far around a pixel the network looks. Squares overlap by this on each side.
    fn margin(&self) -> u32;

    /// The result before the first square.
    fn start(&self) -> Self::Output;

    /// The input for the square that starts at `start`, which can be outside of the photo.
    fn square(&self, start: [i32; 2], side: u32) -> Vec<f32>;

    /// Use what the network returned for a square, without its margin.
    fn add(&self, output: &mut Self::Output, start: [i32; 2], side: u32, values: &[f32]);
}

/// A network that is built into the app.
pub(crate) struct NetworkFile {
    pub name: &'static str,
    pub bytes: &'static [u8],
    /// How many times larger the result is.
    pub scale: u32,
}

/// The network for a graphics card and for the processor.
pub(crate) struct Network {
    pub on_card: Prepared,
    pub on_processor: Prepared,
}

impl Network {
    pub const fn new(file: &NetworkFile, side_on_card: u32, side_on_processor: u32) -> Self {
        Self {
            on_card: Prepared::new(file, side_on_card, RuntimeChoice::Wgpu),
            on_processor: Prepared::new(file, side_on_processor, RuntimeChoice::Cpu),
        }
    }

    /// Run on the graphics card, or on the processor without one, or if it fails. Also returns why
    /// the graphics card was not used, although there is one.
    pub fn run<T: Send>(
        &self,
        work: &impl SquareWork<Output = T>,
        on_progress: OnProgress<'_>,
    ) -> Result<(T, Option<String>), NetworkError> {
        let name = self.on_card.name;
        let started = std::time::Instant::now();
        let mut problem = None;
        if has_graphics_card() {
            match self.on_card.run_all(work, 1, on_progress) {
                Ok(output) => {
                    let seconds = started.elapsed().as_secs_f32();
                    info!(name, seconds, "Ran a network on the graphics card");
                    return Ok((output, None));
                }
                Err(NetworkError::Cancelled) => return Err(NetworkError::Cancelled),
                Err(NetworkError::Failed(error)) => {
                    warn!(name, %error, "Running a network without the graphics card");
                    problem = Some(error);
                }
            }
        }
        let threads = std::thread::available_parallelism().map_or(1, usize::from);
        let output = self.on_processor.run_all(work, threads, on_progress)?;
        let seconds = started.elapsed().as_secs_f32();
        info!(name, seconds, "Ran a network on the processor");
        Ok((output, problem))
    }
}
