//! Image decoding, rendering, and encoding.
//!
//! An edit graph is first turned into a plan (`plan`), which a renderer then
//! runs. The CPU renderer is in `cpu`. The GPU renderer follows in Milestone 2.

mod color;
mod cpu;
mod decode;
mod encode;
mod error;
mod plan;
mod source;

pub use cpu::{View, apply_edit_graph, render_view};
pub use decode::{decode_image, image_dimensions};
pub use encode::encode_image;
pub use error::ImageError;
pub use source::Source;
