//! Core domain types for Apertune.
//!
//! This crate contains the fundamental data structures used throughout
//! the application: image references, edit graphs, and layer definitions.
//! It has zero I/O dependencies — pure types only.

mod edit_graph;
mod error;
mod image_ref;

pub use edit_graph::{EditGraph, Layer, LayerId, LayerType};
pub use error::CoreError;
pub use image_ref::{ImageFormat, ImageId, ImageRef};
