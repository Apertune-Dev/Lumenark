//! Makes one photo from several (ADR-058).
//!
//! Merging works with the light that the sensor measured, before the white balance ([`SensorImage`]). `align` finds how photos fit
//! to each other, `hdr` combines different exposures, `panorama` puts photos side by side, and `dng` writes the result, which
//! the app then reads like any other RAW photo.

mod align;
mod dng;
mod hdr;
mod panorama;
mod sample;
#[cfg(test)]
mod test_photos;

use std::path::{Path, PathBuf};

use half::f16;
use half::slice::HalfFloatSliceExt;
use thiserror::Error;

use crate::camera_profile::CameraResponse;
use crate::color::{Matrix, multiply};
use crate::decode::{PhotoInfo, photo_info};
use crate::error::ImageError;
use crate::linear_image::LinearImage;
use crate::metadata::Metadata;
use crate::raw::{SensorPhoto, decode_for_merging};

pub use hdr::{HdrOptions, HdrReport, MAX_EXPOSURES, hdr_reference, merge_hdr};
pub use panorama::{
    MAX_PANORAMA_PHOTOS, PanoramaOptions, PanoramaReport, Projection, merge_panorama,
    panorama_reference,
};

/// Why photos cannot be merged.
#[derive(Debug, Error)]
pub enum MergeError {
    #[error("Choose from 2 to {0} photos")]
    Count(usize),
    #[error("Only RAW photos can be merged. {} is none", name(.0))]
    NotRaw(PathBuf),
    #[error("{} is from another camera", name(.0))]
    OtherCamera(PathBuf),
    #[error("{} has another size", name(.0))]
    OtherSize(PathBuf),
    #[error("{} does not say how it was exposed", name(.0))]
    UnknownExposure(PathBuf),
    #[error("{} shows something else than the other photos", name(.0))]
    OtherScene(PathBuf),
    #[error("The photos have the same exposure")]
    SameExposure,
    #[error("{} was taken with another focal length", name(.0))]
    OtherFocalLength(PathBuf),
    #[error("{} does not overlap enough with the other photos", name(.0))]
    NoOverlap(PathBuf),
    #[error(
        "The photos do not fit together. The camera may have moved to another place between them"
    )]
    Moved,
    #[error("Merging was stopped")]
    Cancelled,
    #[error(transparent)]
    Image(#[from] ImageError),
    #[error("The merged photo could not be saved: {0}")]
    Write(#[from] tiff::TiffError),
}

impl From<std::io::Error> for MergeError {
    fn from(error: std::io::Error) -> Self {
        Self::Write(error.into())
    }
}

/// Read what is known about RAW photos without decoding them. Fails if they are not from the same camera with the same size.
fn similar_photos(paths: &[PathBuf]) -> Result<Vec<PhotoInfo>, MergeError> {
    let mut photos: Vec<PhotoInfo> = Vec::new();
    for path in paths {
        let extension = path.extension().and_then(|extension| extension.to_str());
        let format = extension.and_then(lumenark_core::ImageFormat::from_extension);
        if !format.is_some_and(|format| format.is_raw()) {
            return Err(MergeError::NotRaw(path.clone()));
        }
        let info = photo_info(path)?;
        if let Some(first) = photos.first() {
            let camera = |info: &PhotoInfo| {
                let shot = &info.shot;
                (shot.camera_maker.clone(), shot.camera.clone())
            };
            if camera(&info) != camera(first) {
                return Err(MergeError::OtherCamera(path.clone()));
            }
            if info.size != first.size {
                return Err(MergeError::OtherSize(path.clone()));
            }
        }
        photos.push(info);
    }
    Ok(photos)
}

fn name(path: &Path) -> String {
    let name = path.file_name().unwrap_or(path.as_os_str());
    name.to_string_lossy().into_owned()
}

/// The light on a sensor. 1 is the most that it can measure. Highlights that the decoder estimated are brighter.
struct SensorImage {
    /// The channels of the camera without a white balance.
    image: LinearImage,
    camera: CameraResponse,
    /// By how many stops photos of this camera are shown brighter.
    exposure: f32,
    metadata: Metadata,
    /// Whether it consists of photos side by side, without the distortion of the lens.
    is_panorama: bool,
}

impl SensorImage {
    fn read(path: &Path) -> Result<Self, MergeError> {
        let SensorPhoto {
            mut image,
            camera,
            exposure,
            metadata,
        } = decode_for_merging(path)?;
        let gain = (-exposure).exp2();
        let to_sensor: Matrix =
            std::array::from_fn(|i| camera.from_srgb[i].map(|v| v * camera.neutral[i] * gain));
        image.for_each_row(|_, row, colors: &mut Vec<f32>| {
            colors.resize(row.len() * 4, 0.0);
            row.as_flattened().convert_to_f32_slice(colors);
            for pixel in colors.as_chunks_mut::<4>().0 {
                let [r, g, b] = multiply(&to_sensor, [pixel[0], pixel[1], pixel[2]]);
                *pixel = [r, g, b, 1.0];
            }
            row.as_flattened_mut().convert_from_f32_slice(colors);
        });
        Ok(Self {
            image,
            camera,
            exposure,
            metadata,
            is_panorama: false,
        })
    }
}

/// Only the colors of a pixel.
fn color(pixel: [f16; 4]) -> [f32; 3] {
    let [r, g, b, _] = pixel.map(f16::to_f32);
    [r, g, b]
}
