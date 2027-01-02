//! The colors of exported files: a color space, or an ICC profile of the user.

use std::borrow::Cow;
use std::sync::Arc;

use lumenark_core::{ColorSpace, ExportColor, ImageFormat, PrinterProfile};
use moxcms::ColorProfile;

use crate::error::ImageError;
use crate::linear_image::Pixel;
use crate::printer_table::{PrinterTable, table_to_printer};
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

    /// Whether files contain the four inks of a printing press.
    pub fn is_cmyk(&self) -> bool {
        matches!(self, Self::Profile(profile) if profile.encoder.is_cmyk())
    }

    /// Fails if files of this format cannot have these colors.
    pub fn check_format(&self, format: ImageFormat) -> Result<(), ImageError> {
        if self.is_cmyk() && !matches!(format, ImageFormat::Jpeg | ImageFormat::Tiff) {
            return Err(ImageError::CmykFormat(format));
        }
        Ok(())
    }

    pub(crate) fn is_srgb(&self) -> bool {
        matches!(self, Self::Standard(ColorSpace::Srgb))
    }

    /// The ICC profile to store in the file.
    pub fn icc_data(&self) -> Option<Vec<u8>> {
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
    fn read(profile: &PrinterProfile) -> Result<Self, ImageError> {
        let (icc, data) = read_printer(&profile.path)?;
        let encoder = FileEncoder::for_printer(&icc, profile)?;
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
    pub fn for_printer(icc: &ColorProfile, profile: &PrinterProfile) -> Result<Self, ImageError> {
        let encoder = if table_to_printer(icc, profile.intent).is_some() {
            PrinterTable::new(icc, profile.intent, profile.black_point_compensation)
                .map(|table| Self::Table(Box::new(table)))
        } else {
            // Black is black here.
            Profile::from_icc_profile(icc).map(|simple| Self::Curves(Encoder::new(&simple)))
        };
        encoder.ok_or_else(|| ImageError::Profile {
            path: profile.path.clone(),
            message: "it is not an RGB or CMYK profile that photos can be converted to".to_string(),
        })
    }

    pub fn is_cmyk(&self) -> bool {
        matches!(self, Self::Table(table) if table.is_cmyk())
    }

    /// Numbers from 0 to 1 for a row of pixels. The last one is black ink for CMYK, and otherwise
    /// how opaque the pixel is.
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
    use lumenark_core::RenderingIntent;
    use moxcms::DataColorSpace;

    use super::*;
    use crate::linear_image::LinearImage;
    use crate::profile::ProofTransform;

    /// A table of the type `mft2` with two steps for each channel. `corner` gets which of them are
    /// at the second step. `first` are samples for the first channel, and the others stay as they
    /// are. All values are from 0 to 1.
    fn table<const IN: usize, const OUT: usize>(
        first: impl Fn(f32) -> f32,
        corner: impl Fn([bool; IN]) -> [f32; OUT],
    ) -> Vec<u8> {
        let numbers = |values: &[f32]| -> Vec<u8> {
            let values = values.iter().map(|value| (value * 65535.0).round() as u16);
            values.flat_map(u16::to_be_bytes).collect()
        };
        let straight: Vec<_> = (0..=u8::MAX).map(|i| f32::from(i) / 255.0).collect();
        let mut table = b"mft2\0\0\0\0".to_vec();
        table.extend([IN as u8, OUT as u8, 2, 0]);
        for value in [1u32, 0, 0, 0, 1, 0, 0, 0, 1] {
            table.extend((value << 16).to_be_bytes());
        }
        table.extend([1, 0, 1, 0]);
        table.extend(numbers(
            &straight.iter().map(|x| first(*x)).collect::<Vec<_>>(),
        ));
        table.extend(numbers(&straight.repeat(IN - 1)));
        for number in 0..1 << IN {
            let steps = std::array::from_fn(|i| number >> (IN - 1 - i) & 1 == 1);
            table.extend(numbers(&corner(steps)));
        }
        table.extend(numbers(&straight.repeat(OUT)));
        table
    }

    /// A printer profile of version 2 with one table for each direction.
    fn profile(color_space: &[u8; 4], from_printer: &[u8], to_printer: &[u8], tag: u8) -> Vec<u8> {
        let mut data = vec![0; 128];
        data[8..12].copy_from_slice(&[2, 0x40, 0, 0]);
        data[12..16].copy_from_slice(b"prtr");
        data[16..20].copy_from_slice(color_space);
        data[20..24].copy_from_slice(b"Lab ");
        data[36..40].copy_from_slice(b"acsp");
        let white = [0xf6d6_u32, 0x1_0000, 0xd32d].map(u32::to_be_bytes);
        data[68..80].copy_from_slice(white.as_flattened());
        let white = [&b"XYZ \0\0\0\0"[..], white.as_flattened()].concat();
        let tags = [
            ([b'A', b'2', b'B', tag], from_printer),
            ([b'B', b'2', b'A', tag], to_printer),
            (*b"wtpt", &white),
        ];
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

    /// The profile of a printer whose numbers are those of CIE Lab, with tables for the
    /// perceptual intent only.
    pub(crate) fn table_profile() -> Vec<u8> {
        let same = table(|x| x, |steps: [bool; 3]| steps.map(f32::from));
        profile(b"RGB ", &same, &same, b'0')
    }

    /// CIE Lab of a neutral grey, as in tables of version 2.
    fn grey(lightness: f32) -> [f32; 3] {
        let neutral = 32768.0 / 65535.0;
        [lightness * 65280.0 / 65535.0, neutral, neutral]
    }

    /// The profile of a printing press that only uses black ink. The darkest grey on its paper has
    /// a lightness of 20, and lighter ones are exact.
    pub(crate) fn cmyk_profile() -> Vec<u8> {
        let from_printer = table(
            |x| x,
            |[_, _, _, black]: [bool; 4]| grey(if black { 0.2 } else { 1.0 }),
        );
        // White is a little below 1 in these tables.
        let white = 65280.0 / 65535.0;
        let ink = |encoded: f32| ((encoded / white - 0.2) / 0.8).clamp(0.0, 1.0);
        let to_printer = table(ink, |[light, _, _]: [bool; 3]| {
            [0.0, 0.0, 0.0, if light { 0.0 } else { 1.0 }]
        });
        profile(b"CMYK", &from_printer, &to_printer, b'1')
    }

    pub(crate) fn own(
        data: &[u8],
        intent: RenderingIntent,
        black_point_compensation: bool,
    ) -> Result<OutputColor, ImageError> {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("own.icc");
        std::fs::write(&path, data).unwrap();
        OutputColor::new(&ExportColor::Profile(PrinterProfile {
            path,
            intent,
            black_point_compensation,
        }))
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
            let own = own(&data, RenderingIntent::Perceptual, true).unwrap();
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
            let own = own(&data, intent, true).unwrap();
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
        let proof = ProofTransform::new(&PrinterProfile {
            path,
            intent: RenderingIntent::RelativeColorimetric,
            black_point_compensation: true,
        })
        .unwrap();
        let color = [0.4, 0.2, 0.1];
        let pixel = [color[0], color[1], color[2], 1.0].map(f16::from_f32);
        let image = LinearImage::from_pixels(1, 1, vec![pixel]).unwrap();
        let [r, g, b, _] = proof.apply(&image, true).get(0, 0);
        assert_close([r, g, b, 1.0], [0.4, 0.2, 0.1, 1.0], 0.01);
    }

    /// Linear light for CIE L*.
    fn light(lightness: f32) -> [f32; 3] {
        [crate::printer_table::to_xyz([lightness, 0.0, 0.0])[1]; 3]
    }

    #[test]
    fn test_black_point_compensation() {
        for intent in RenderingIntent::ALL {
            let black_ink = |is_compensated: bool, lightness: f32| {
                let own = own(&cmyk_profile(), intent, is_compensated).unwrap();
                let [c, m, y, k] = encode(&own, light(lightness));
                assert_eq!([c, m, y], [0.0; 3]);
                k
            };
            // Without it, shadows are lost.
            assert!(black_ink(false, 0.0) > 0.999 && black_ink(false, 15.0) > 0.999);
            assert!((black_ink(false, 60.0) - 0.5).abs() < 2e-3);
            // With it, all of them are different, and white stays white.
            assert!(black_ink(true, 0.0) > 0.97);
            assert!(black_ink(true, 15.0) < black_ink(true, 0.0) - 0.03);
            for is_compensated in [false, true] {
                assert!(black_ink(is_compensated, 100.0) < 1e-3);
            }
        }
    }

    #[test]
    fn test_proof_shows_the_black_of_the_paper() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("own.icc");
        std::fs::write(&path, cmyk_profile()).unwrap();
        let proof = |lightness: f32, black_point_compensation| {
            let proof = ProofTransform::new(&PrinterProfile {
                path: path.clone(),
                intent: RenderingIntent::Perceptual,
                black_point_compensation,
            });
            let [r, g, b] = light(lightness);
            let pixel = [r, g, b, 1.0].map(f16::from_f32);
            let image = LinearImage::from_pixels(1, 1, vec![pixel]).unwrap();
            proof.unwrap().apply(&image, true).get(0, 0)
        };
        let [dark, white] = [20.0, 100.0].map(|lightness| {
            let [r, g, b] = light(lightness);
            [r, g, b, 1.0]
        });
        assert_close(proof(0.0, true), dark, 1e-3);
        assert_close(proof(100.0, true), white, 1e-3);
        // Deep shadows are marked as not printable, unless they are made lighter.
        let [red, green, _, _] = proof(0.0, false);
        assert!(red > 0.2 && green < 0.05);
    }

    #[test]
    fn test_unsuitable_profiles_are_refused() {
        let mut gray = ColorProfile::new_gray_with_gamma(2.2);
        assert_eq!(gray.color_space, DataColorSpace::Gray);
        gray.creation_date_time = ColorProfile::new_srgb().creation_date_time;
        // Its tables have three channels.
        let mut cmyk = table_profile();
        cmyk[16..20].copy_from_slice(b"CMYK");
        for data in [b"no profile".to_vec(), gray.encode().unwrap(), cmyk] {
            let result = own(&data, RenderingIntent::Perceptual, true);
            assert!(matches!(result, Err(ImageError::Profile { .. })));
        }
        let missing = ExportColor::Profile(PrinterProfile {
            path: "/nonexistent/lab.icc".into(),
            intent: RenderingIntent::Perceptual,
            black_point_compensation: true,
        });
        let error = OutputColor::new(&missing).unwrap_err().to_string();
        assert!(error.contains("lab.icc"), "{error}");
    }
}
