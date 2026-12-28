//! Local ONNX models, which run with `tract`.
//!
//! [`provider`] is the entry point. It loads and prepares a model ([`runtime`], [`compat`]), keeps
//! prepared ones ([`cache`]), and runs them on whole photos or tiles ([`execute`], [`image`]).

mod cache;
mod compat;
mod execute;
#[cfg(test)]
pub(in crate::ai) mod fixtures;
mod image;
#[cfg(test)]
mod operator_tests;
mod pad;
mod pixel_shuffle;
pub(in crate::ai) mod provider;
mod runtime;

pub use provider::OnnxProvider;
pub(crate) use runtime::{PreparedModel, RuntimeChoice, has_graphics_card, prepare_bytes};
