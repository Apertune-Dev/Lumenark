//! The colors of exported files: a color space, or an ICC profile of the user.

use std::borrow::Cow;
use std::path::Path;
use std::sync::Arc;

use lumenark_core::{ColorSpace, ExportColor, ExportProfile, RenderingIntent};
use moxcms::ColorProfile;

use crate::error::ImageError;
use crate::linear_image::Pixel;
use crate::printer_table::PrinterTable;
use crate::profile::{Encoder, Profile, icc_data, read_printer};

/// The colors of a file, ready to use for any number of photos.
#[derive(Debug, Clone)]
pub enum OutputColor {
    Standard(ColorSpace),
    Profile(Arc<OwnProfile>),
}

impl OutputColor {
    /// Reads the profile, if there is one.
    pub fn new(color: &ExportColor) -> Result<Self, ImageError> {
        Ok(match color {
            ExportColor::Standard(color_space) => Self::Standard(*color_space),
            ExportColor::Profile(profile) => Self::Profile(Arc::new(OwnProfile::read(profile)?)),
        })
    }

    pub(crate) fn is_srgb(&self) -> bool {
        matches!(self, Self::Standard(ColorSpace::Srgb))
    }

    /// The ICC profile to store in the file.
    pub(crate) fn icc_data(&self) -> Option<Vec<u8>> {
        match self {
            Self::Standard(color_space) => icc_data(*color_space),
            Self::Profile(profile) => Some(profile.data.clone()),
        }
    }

    pub(crate) fn encoder(&self) -> Cow<'_, FileEncoder> {
        match self {
            Self::Standard(color_space) => {
                Cow::Owned(FileEncoder::Curves(Encoder::of(*color_space)))
            }
            Self::Profile(profile) => Cow::Borrowed(&profile.encoder),
        }
    }
}

/// An ICC profile of the user.
#[derive(Debug)]
pub struct OwnProfile {
    data: Vec<u8>,
    encoder: FileEncoder,
}

impl OwnProfile {
    fn read(profile: &ExportProfile) -> Result<Self, ImageError> {
        let (icc, data) = read_printer(&profile.path)?;
        let encoder = FileEncoder::for_printer(&icc, &profile.path, profile.intent)?;
        Ok(Self { data, encoder })
    }
}

/// Converts linear light to the numbers of a file.
#[derive(Debug, Clone)]
pub(crate) enum FileEncoder {
    /// A matrix and one curve per channel.
    Curves(Encoder),
    /// A large table, which most profiles of printers have.
    Table(Box<PrinterTable>),
}

impl FileEncoder {
    /// Exports and soft proofs both use this, so a proof shows what is in the file.
    pub fn for_printer(
        profile: &ColorProfile,
        path: &Path,
        intent: RenderingIntent,
    ) -> Result<Self, ImageError> {
        let table = match intent {
            RenderingIntent::Perceptual => &profile.lut_b_to_a_perceptual,
            RenderingIntent::RelativeColorimetric => &profile.lut_b_to_a_colorimetric,
        };
        let encoder = match table {
            Some(table) => PrinterTable::new(profile, table).map(|t| Self::Table(Box::new(t))),
            None => Profile::from_icc_profile(profile).map(|p| Self::Curves(Encoder::new(&p))),
        };
        encoder.ok_or_else(|| ImageError::Profile {
            path: path.to_path_buf(),
            message: "it does not tell how to convert photos to its colors".to_string(),
        })
    }

    /// Numbers from 0 to 1 for a row of pixels.
    pub fn encode_row(&self, source: &[Pixel], numbers: &mut Vec<[f32; 4]>) {
        match self {
            Self::Curves(encoder) => encoder.encode_row(source, numbers),
            Self::Table(table) => table.encode_row(source, numbers),
        }
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use half::f16;
    use moxcms::DataColorSpace;

    use super::*;
    use crate::linear_image::LinearImage;
    use crate::profile::ProofTransform;

    /// The profile of a printer whose numbers are those of CIE Lab, with tables for the
    /// perceptual intent only.
    pub(crate) fn table_profile() -> Vec<u8> {
        // Every table changes nothing: "mft2" with 3 channels in and out, and 2 steps for each.
        let mut table = b"mft2\0\0\0\0\x03\x03\x02\0".to_vec();
        for value in [1u32, 0, 0, 0, 1, 0, 0, 0, 1] {
            table.extend((value << 16).to_be_bytes());
        }
        let numbers = |values: &[u16]| -> Vec<u8> {
            values
                .iter()
                .flat_map(|value| value.to_be_bytes())
                .collect()
        };
        table.extend(numbers(&[2, 2]));
        table.extend(numbers(&[0, u16::MAX].repeat(3)));
        for corner in 0..8_u16 {
            table.extend(numbers(
                &[4, 2, 1].map(|bit| if corner & bit > 0 { u16::MAX } else { 0 }),
            ));
        }
        table.extend(numbers(&[0, u16::MAX].repeat(3)));

        let mut data = vec![0; 128];
        data[8..12].copy_from_slice(&[2, 0x40, 0, 0]);
        data[12..24].copy_from_slice(b"prtrRGB Lab ");
        data[36..40].copy_from_slice(b"acsp");
        let white = [0xf6d6_u32, 0x1_0000, 0xd32d].map(u32::to_be_bytes);
        data[68..80].copy_from_slice(white.as_flattened());
        let white = [&b"XYZ \0\0\0\0"[..], white.as_flattened()].concat();
        let tags = [(b"A2B0", &table), (b"B2A0", &table), (b"wtpt", &white)];
        data.extend((tags.len() as u32).to_be_bytes());
        let mut position = data.len() + tags.len() * 12;
        for (name, content) in tags {
            data.extend(name);
            data.extend((position as u32).to_be_bytes());
            data.extend((content.len() as u32).to_be_bytes());
            position += content.len();
        }
        tags.iter().for_each(|(_, content)| data.extend(*content));
        let length = (data.len() as u32).to_be_bytes();
        data[..4].copy_from_slice(&length);
        data
    }

    fn own(data: &[u8], intent: RenderingIntent) -> Result<OutputColor, ImageError> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("own.icc");
        std::fs::write(&path, data).unwrap();
        OutputColor::new(&ExportColor::Profile(ExportProfile { path, intent }))
    }

    fn encode(color: &OutputColor, [r, g, b]: [f32; 3]) -> [f32; 4] {
        let mut numbers = Vec::new();
        let pixel = [r, g, b, 0.5].map(f16::from_f32);
        color.encoder().encode_row(&[pixel, pixel], &mut numbers);
        assert_eq!(numbers.len(), 2);
        numbers[1]
    }

    fn assert_close(actual: [f32; 4], expected: [f32; 4], tolerance: f32) {
        let is_close = actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() <= tolerance);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    #[test]
    fn test_own_profiles_of_color_spaces_are_exact() {
        for color_space in ColorSpace::ALL {
            let standard = OutputColor::Standard(color_space);
            let data = standard.icc_data().unwrap();
            let own = own(&data, RenderingIntent::Perceptual).unwrap();
            assert_eq!(own.icc_data().unwrap(), data);
            assert!(!own.is_srgb());
            for color in [[0.0; 3], [1.0; 3], [0.2, 0.5, 0.01], [-0.1, 0.8, 2.0]] {
                assert_close(encode(&own, color), encode(&standard, color), 1e-3);
            }
        }
    }

    #[test]
    fn test_profiles_with_tables() {
        let data = table_profile();
        // The second one is missing in the file.
        for intent in RenderingIntent::ALL {
            let own = own(&data, intent).unwrap();
            assert_eq!(own.icc_data().unwrap(), data);
            // Linear light, and CIE Lab for it from the usual formulas, relative to D50.
            for (light, [l, a, b]) in [
                ([0.0; 3], [0.0, 0.0, 0.0]),
                ([1.0; 3], [100.0, 0.0, 0.0]),
                ([0.184_187; 3], [50.0, 0.0, 0.0]),
                ([1.0, 0.0, 0.0], [54.29, 80.81, 69.89]),
                ([0.0, 1.0, 0.0], [87.82, -79.29, 80.99]),
                ([0.0, 0.0, 1.0], [29.57, 68.30, -112.03]),
            ] {
                let expected = [l * 652.8, (a + 128.0) * 256.0, (b + 128.0) * 256.0];
                let [l, a, b] = expected.map(|number| number / 65535.0);
                assert_close(encode(&own, light), [l, a, b, 0.5], 1e-3);
            }
        }
    }

    #[test]
    fn test_soft_proof_and_export_use_the_same_tables() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("own.icc");
        std::fs::write(&path, table_profile()).unwrap();
        let proof = ProofTransform::new(&path, RenderingIntent::RelativeColorimetric).unwrap();
        let color = [0.4, 0.2, 0.1];
        let pixel = [color[0], color[1], color[2], 1.0].map(f16::from_f32);
        let image = LinearImage::from_pixels(1, 1, vec![pixel]).unwrap();
        let [r, g, b, _] = proof.apply(&image, true).unwrap().get(0, 0);
        assert_close([r, g, b, 1.0], [0.4, 0.2, 0.1, 1.0], 0.01);
    }

    #[test]
    fn test_unsuitable_profiles_are_refused() {
        let mut gray = ColorProfile::new_gray_with_gamma(2.2);
        assert_eq!(gray.color_space, DataColorSpace::Gray);
        gray.creation_date_time = ColorProfile::new_srgb().creation_date_time;
        let mut cmyk = table_profile();
        cmyk[16..20].copy_from_slice(b"CMYK");
        for data in [b"no profile".to_vec(), gray.encode().unwrap(), cmyk] {
            let result = own(&data, RenderingIntent::Perceptual);
            assert!(matches!(result, Err(ImageError::Profile { .. })));
        }
        let missing = ExportColor::Profile(ExportProfile {
            path: "/nonexistent/lab.icc".into(),
            intent: RenderingIntent::Perceptual,
        });
        let error = OutputColor::new(&missing).unwrap_err().to_string();
        assert!(error.contains("lab.icc"), "{error}");
    }
}
