//! AI features that run on this computer, and downloads of their models.
//!
//! The `AiProvider` trait, the registry, Ollama, and the hosted providers are in `lumenark-ai`. Finding people is in
//! `lumenark-people` and does not use a provider (ADR-045).

mod builtin_denoise;
// Dormant until a compiled curated registry consumes this workflow. Keeping the
// modules crate-private is intentional; only their dead-code lint is allowed.
#[allow(dead_code)]
mod model_download;
mod onnx;

pub use builtin_denoise::BuiltinDenoiseProvider;
pub use onnx::OnnxProvider;
pub(crate) use onnx::{PreparedModel, RuntimeChoice, has_graphics_card, prepare_bytes};
