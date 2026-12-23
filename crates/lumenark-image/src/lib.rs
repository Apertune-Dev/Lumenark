//! Image decoding, rendering, and encoding.
//!
//! An edit graph is first turned into a plan (`plan`), which a renderer then
//! runs. `gpu` is the main renderer. `cpu` is the fallback and the reference that
//! the GPU results are tested against.

mod adjust;
mod brush;
mod color;
mod cpu;
mod decode;
mod encode;
mod error;
mod gpu;
mod histogram;
mod metadata;
mod plan;
mod raw;
mod renderer;
mod source;
#[cfg(test)]
mod test_support;
mod view;

pub use cpu::{apply_edit_graph, render_view};
pub use decode::{DecodedImage, PhotoInfo, decode_image, decode_reduced, photo_info};
pub use encode::encode_image;
pub use error::ImageError;
pub use gpu::{GpuRenderer, GpuSource};
pub use histogram::Histogram;
pub use metadata::Metadata;
pub use renderer::{HistogramTask, Photo, Preview, Renderer};
pub use source::Source;
pub use view::View;
