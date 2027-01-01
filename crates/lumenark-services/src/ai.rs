//! AI features that run on this computer, and downloads of their models.
//!
//! The `AiProvider` trait, the registry, Ollama, and the hosted providers are in `lumenark-ai`. Finding people is in
//! `lumenark-people` and does not use a provider (ADR-045).

mod builtin_denoise;
mod keywords;
mod model_download;
mod model_download_api;
mod onnx;
mod settings;

pub use builtin_denoise::BuiltinDenoiseProvider;
pub use keywords::{MAX_AI_FAILURES, photo_for_ai, suggest_keywords};
pub use model_download_api::{
    ModelDownloadHandle, available_models, build_consent, download_model_with_handle, model_by_id,
};
pub use onnx::OnnxProvider;
pub(crate) use onnx::{PreparedModel, RuntimeChoice, has_graphics_card, prepare_bytes};
pub use settings::{AiSettings, DownloadedModel};
