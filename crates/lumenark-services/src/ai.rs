//! AI features that run on this computer, downloads of their models, and the keys of hosted providers.
//!
//! The `AiProvider` trait, the registry, Ollama, and the hosted providers are in `lumenark-ai`. Finding people is in
//! `lumenark-people` and does not use a provider (ADR-045).

mod api_keys;
mod builtin_denoise;
// Dormant until a compiled curated registry consumes this workflow. Keeping the
// modules crate-private is intentional; only their dead-code lint is allowed.
#[allow(dead_code)]
mod model_download;
mod onnx;

pub use api_keys::{ApiKeyStore, SavedKey};
pub use builtin_denoise::BuiltinDenoiseProvider;
pub use onnx::OnnxProvider;
