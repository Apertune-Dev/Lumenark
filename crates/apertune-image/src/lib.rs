//! Image decoding, processing, and encoding.
//!
//! In Milestone 1, this crate handles JPEG/PNG decode, exposure adjustment
//! (CPU-based), and JPEG/PNG encode. GPU compute shaders arrive in M2.

mod decode;
mod encode;
mod error;
mod process;

pub use decode::{decode_image, image_dimensions};
pub use encode::encode_image;
pub use error::ImageError;
pub use process::{apply_edit_graph, apply_exposure};
