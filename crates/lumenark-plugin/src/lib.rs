//! Runs plugins, which are WebAssembly modules, in a sandbox (ADR-031).
//!
//! A plugin is a single `.wasm` file that also contains its manifest. It gets no functions from
//! the app, so it cannot read files, use the network, or even know the time. Its memory and
//! running time are limited. `docs/plugins.md` describes the interface.

mod error;
mod manifest;
mod runtime;
mod section;

pub use error::{PluginError, PluginErrorKind};
pub use manifest::{Manifest, Parameter, ParameterKind, Reach};
pub use runtime::{Part, Plugin};
