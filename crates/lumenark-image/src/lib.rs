//! Image decoding, rendering, and encoding.
//!
//! An edit graph is first turned into a plan (`plan`), which a renderer then
//! runs. `gpu` is the main renderer. `cpu` is the fallback and the reference that
//! the GPU results are tested against.

mod adjust;
mod ai_denoise;
mod black_point;
mod brightness;
mod brush;
mod camera_preview;
mod camera_profile;
mod codecs;
mod color;
mod color_chart;
mod color_table;
mod completeness;
mod cpu;
mod decode;
mod detail;
mod display;
mod dust;
mod edge_region;
mod effects;
mod embed_xmp;
mod encode;
mod enlarge;
mod error;
mod focus;
mod gain_map;
mod glow;
mod gpu;
mod grade;
mod grey;
mod hdr;
mod hdr_file;
mod heif;
mod highlights;
mod histogram;
mod hot_pixels;
mod hue_table;
mod jxl;
mod lens;
mod linear_image;
mod lines;
mod look;
mod look_files;
mod max_flow;
mod merge;
mod metadata;
mod output_color;
mod parallel;
mod perceptual_hash;
mod plan;
mod plugin;
mod printer_table;
mod profile;
mod raw;
mod red_eye;
mod renderer;
mod repair;
mod resize;
mod sharpness;
mod source;
mod subject;
#[cfg(test)]
mod test_support;
mod text;
mod tiff_file;
mod upright;
mod video;
mod view;
mod watermark;
mod webp;

pub use ai_denoise::NoiseChange;
pub use brush::color_similarity;
pub use camera_preview::without_bars;
pub use codecs::{codec_registry, rescan_codecs};
pub use color::{
    Matrix as ColorMatrix, Rgb as ColorRgb, SRGB_FROM_WIDE, WIDE_FROM_SRGB, decode as decode_srgb,
    encode as encode_srgb, multiply as multiply_color,
};
pub use color_chart::{ChartArea, ChartProblem, ChartProfile, ChartReading};
pub use completeness::{Completeness, completeness};
pub use decode::{
    DecodedImage, PhotoInfo, decode_image, decode_image_strict, decode_reduced, photo_info,
};
pub use detail::{apply_denoise, sharpen_for_export};
pub use display::Display;
pub use edge_region::{EdgeLimits, EdgeMap};
pub use encode::{
    BitDepth, EncodeOptions, copy_file, encode_hdr_image, encode_image, encode_image_to_memory,
    encode_rgb_pixels, supports_hdr,
};
pub use enlarge::{add_details, enlarge_smoothly, enlarge_square};
pub use error::ImageError;
pub use gain_map::GainMap;
pub use gpu::GpuRenderer;
pub use gpu::adapter::{
    AdapterIdentity, GraphicsSelection, backend_from_key, backend_key, enumerate_adapters,
    same_card, select_graphics,
};
pub use grade::{hue_color, wheel_place};
pub use grey::{GreyProblem, GreySample};
pub use histogram::Histogram;
pub use lens::{
    Lens, LensDatabase, LensImportReport, LensMove, MAX_IMPORT_NODES, Shot, format_shutter_speed,
    validate_lens_correction,
};
pub use linear_image::{LinearImage, Rgba16Image};
pub use look::Look;
pub use look_files::{LookFile, look_file_problem, set_look_files};
pub use merge::{
    HdrOptions, HdrReport, MAX_EXPOSURES, MAX_PANORAMA_PHOTOS, MergeError, PanoramaOptions,
    PanoramaReport, Projection, hdr_reference, merge_hdr, merge_panorama, panorama_reference,
};
pub use metadata::{ExifInfo, Metadata, Orientation};
pub use output_color::OutputColor;
pub use perceptual_hash::perceptual_hash;
pub use plugin::{Effect, EffectPart, effect_problem, effect_version, set_effects};
pub use profile::{Profile, ProofTransform};
pub use raw::{ProfileSupport, raw_profile_support};
pub use red_eye::red_eye_share;
pub use renderer::{HistogramTask, Photo, Preview, RenderNotice, Renderer};
pub use resize::{resize_image, resize_to};
pub use sharpness::Sharpness;
pub use subject::{blur, follow_edges};
pub use text::{TextBlock, has_unknown_characters};
pub use view::View;
pub use watermark::apply_watermark;
