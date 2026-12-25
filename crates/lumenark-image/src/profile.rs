//! Color profiles of files and screens (ADR-019).
//!
//! Photos are stored in linear light with the primaries of sRGB, but without its limits.
//! Profiles describe how the numbers in a file, or those sent to a screen, relate to this.

use std::path::Path;
use std::sync::LazyLock;

use half::f16;
use lumenark_core::{ColorSpace, PrinterProfile, RenderingIntent};
use lumenark_heif::Cicp;
use moxcms::{
    CicpProfile, ColorProfile, DataColorSpace, Layout, Matrix3d, MatrixCoefficients, ProfileClass,
    ToneReprCurve, TransformOptions, Xyzd,
};

use crate::color::{Matrix, Rgb, decode, encode, multiply};
use crate::error::ImageError;
use crate::hdr::HighRange;
use crate::linear_image::{LinearImage, Pixel};
use crate::output_color::FileEncoder;
use crate::printer_table::{ColorTable, Light, Numbers, channels, table_from_printer, to_lab};

pub(crate) const IDENTITY: Matrix = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// Steps between black and white when curves are sampled.
const STEPS: usize = 4096;

/// How the numbers of a file or a screen relate to light.
#[derive(Debug, Clone, PartialEq)]
pub struct Profile {
    pub(crate) to_linear: Matrix,
    pub(crate) from_linear: Matrix,
    /// Light for evenly spaced values of each channel.
    curves: [Vec<f32>; 3],
}

impl Profile {
    pub fn srgb() -> Self {
        let curve: Vec<f32> = steps().map(decode).collect();
        Self {
            to_linear: IDENTITY,
            from_linear: IDENTITY,
            curves: [curve.clone(), curve.clone(), curve],
        }
    }

    /// The linear color for the numbers of a file, from 0 to 1. Ignores the alpha channel.
    pub(crate) fn light(&self, [red, green, blue, _]: [f32; 4]) -> Rgb {
        let numbers = [red, green, blue];
        let light = std::array::from_fn(|i| at(&self.curves[i], numbers[i].clamp(0.0, 1.0)));
        multiply(&self.to_linear, light)
    }

    pub fn of(color_space: ColorSpace) -> Self {
        // The own definition of sRGB is more exact.
        Self::from_icc_profile(&icc_profile(color_space)).unwrap_or_else(Self::srgb)
    }

    /// Read an ICC profile file, such as the one of a calibrated screen.
    ///
    /// Profiles with a matrix and curves are used directly. Profiles with
    /// lookup tables (common for calibrated displays) are sampled through
    /// `moxcms` into an approximation with the neutral axis preserved.
    pub fn read(path: &Path) -> Result<Self, ImageError> {
        let error = |message: &str| ImageError::Profile {
            path: path.to_path_buf(),
            message: message.to_string(),
        };
        Self::from_content(&std::fs::read(path)?).map_err(|message| error(&message))
    }

    /// Like [`read`](Self::read), for the content of a file. Fails with a message.
    pub fn from_content(content: &[u8]) -> Result<Self, String> {
        let profile = ColorProfile::new_from_slice(content).map_err(|e| e.to_string())?;
        Self::from_icc_profile(&profile)
            .or_else(|| Self::from_table_profile(&profile))
            .ok_or_else(|| "only RGB profiles are supported".to_string())
    }

    /// Approximate a table-based (LUT) profile by sampling a `moxcms` transform
    /// along the neutral axis. Cross-channel crosstalk of 3D LUTs is not
    /// captured; the neutral axis and per-channel responses are preserved.
    /// `None` if the profile is not RGB or the transform cannot be created.
    fn from_table_profile(profile: &ColorProfile) -> Option<Self> {
        if profile.color_space != DataColorSpace::Rgb {
            return None;
        }
        // Transform from the profile's numbers to linear sRGB.
        let linear_srgb = ColorProfile::new_srgb();
        let options = TransformOptions::default();
        let transform = profile
            .create_transform_f32(Layout::Rgba, &linear_srgb, Layout::Rgba, options)
            .ok()?;

        // Sample the neutral axis: feed (v, v, v, 1.0), read linear light.
        // The curves map encoded numbers (0-1) to light (0-1) per channel.
        let mut curves: [Vec<f32>; 3] = std::array::from_fn(|_| Vec::with_capacity(STEPS + 1));
        for step in 0..=STEPS {
            let v = step as f32 / STEPS as f32;
            let src = [v, v, v, 1.0];
            let mut dst = [0.0f32; 4];
            transform.transform(&src, &mut dst).ok()?;
            for (i, curve) in curves.iter_mut().enumerate() {
                curve.push(dst[i]);
            }
        }

        // Ensure the curves are monotonically non-decreasing and end above zero,
        // as required by the Decoder/Encoder lookup tables.
        for curve in &mut curves {
            let mut highest = 0.0f32;
            for value in curve.iter_mut() {
                highest = highest.max(*value);
                *value = highest;
            }
            if highest <= 0.0 {
                return None;
            }
        }

        // Sample the colorants: feed pure R, G, B at full intensity to find
        // the to_linear matrix columns. Off-axis crosstalk is averaged into
        // the diagonal to keep the matrix invertible.
        let mut columns: [[f32; 3]; 3] = [[0.0; 3]; 3];
        for (channel, column) in columns.iter_mut().enumerate() {
            let mut src = [0.0f32; 4];
            src[channel] = 1.0;
            src[3] = 1.0;
            let mut dst = [0.0f32; 4];
            transform.transform(&src, &mut dst).ok()?;
            for (row, value) in column.iter_mut().enumerate() {
                *value = dst[row];
            }
        }

        // Build to_linear from the sampled columns. Each column is the linear
        // light produced by a pure channel at full intensity. Normalize so
        // white (1,1,1) maps to equal energy, as from_icc_profile does.
        let to_linear: Matrix =
            std::array::from_fn(|row| std::array::from_fn(|col| columns[col][row]));
        // Check the matrix is usable.
        let precise: Precise = to_linear.map(|row| row.map(f64::from));
        let from_linear = inverse(&precise)?;
        let is_usable = |m: &Precise| m.iter().flatten().all(|v| v.is_finite());
        if !is_usable(&precise) || !is_usable(&from_linear) {
            return None;
        }
        let from_linear: Matrix = from_linear.map(|row| row.map(|v| v as f32));

        Some(Self {
            to_linear,
            from_linear,
            curves,
        })
    }

    /// `None` if the profile does not consist of a matrix and curves. Profiles of
    /// printers and some screens have large tables instead.
    pub(crate) fn from_icc_profile(profile: &ColorProfile) -> Option<Self> {
        if let (DataColorSpace::Gray, Some(curve)) = (profile.color_space, &profile.gray_trc) {
            // White is neutral, and grey has no other color.
            let curve = sample(curve)?;
            return Some(Self {
                to_linear: IDENTITY,
                from_linear: IDENTITY,
                curves: [curve.clone(), curve.clone(), curve],
            });
        }
        if profile.color_space != DataColorSpace::Rgb || profile.pcs != DataColorSpace::Xyz {
            return None;
        }
        let srgb = colorants(&ColorProfile::new_srgb());
        let to_linear = product(&inverse(&srgb)?, &colorants(profile));
        let to_linear = white_balanced(to_linear, [1.0; 3]);
        let from_linear = inverse(&to_linear)?;
        let is_usable = |matrix: &Precise| matrix.iter().flatten().all(|v| v.is_finite());
        if !is_usable(&to_linear) || !is_usable(&from_linear) {
            return None;
        }
        Some(Self {
            to_linear: to_single(to_linear),
            from_linear: to_single(from_linear),
            curves: [
                sample(profile.red_trc.as_ref()?)?,
                sample(profile.green_trc.as_ref()?)?,
                sample(profile.blue_trc.as_ref()?)?,
            ],
        })
    }
}

/// What a file says about its colors.
pub(crate) enum FileProfile {
    Simple(Profile),
    /// A profile with tables, which needs a more general conversion.
    Tables(Box<ColorProfile>),
}

impl FileProfile {
    /// `None` if the data is damaged, or if it is not about RGB or grey.
    pub fn parse(content: &[u8]) -> Option<Self> {
        let profile = ColorProfile::new_from_slice(content).ok()?;
        if let Some(profile) = Profile::from_icc_profile(&profile) {
            return Some(Self::Simple(profile));
        }
        (profile.color_space == DataColorSpace::Rgb).then(|| Self::Tables(Box::new(profile)))
    }

    /// The codes in ITU-T H.273, which newer profiles contain.
    pub fn cicp(content: &[u8]) -> Option<Cicp> {
        let codes = ColorProfile::new_from_slice(content).ok()?.cicp?;
        Some(Cicp {
            primaries: codes.color_primaries as u16,
            transfer: codes.transfer_characteristics as u16,
        })
    }

    /// From the codes in ITU-T H.273. `None` if they are unknown.
    ///
    /// The curves of video count as sRGB, like in other software, because photos are only labeled
    /// with them.
    pub fn from_cicp(cicp: Cicp) -> Option<Self> {
        const UNKNOWN: u16 = 2;
        const SRGB: [u16; 2] = [1, 13];

        let mut codes = [cicp.primaries, cicp.transfer];
        if codes[0] == UNKNOWN {
            codes[0] = SRGB[0];
        }
        // Those of a high dynamic range have no limit, so only their primaries count here.
        if matches!(codes[1], 1 | UNKNOWN | 6 | 14 | 15) || HighRange::of(cicp).is_some() {
            codes[1] = SRGB[1];
        }
        let mut profile = ColorProfile::new_srgb();
        // The result of the function is always `false`, so check what it changed.
        profile.red_trc = None;
        profile.update_rgb_colorimetry_from_cicp(CicpProfile {
            color_primaries: u8::try_from(codes[0]).ok()?.try_into().ok()?,
            transfer_characteristics: u8::try_from(codes[1]).ok()?.try_into().ok()?,
            matrix_coefficients: MatrixCoefficients::Identity,
            full_range: true,
        });
        let profile = Profile::from_icc_profile(&profile)?;
        Some(Self::Simple(profile))
    }
}

/// Convert pixels with red, green, blue, and alpha to ProPhoto RGB, which is large enough
/// for all photos. `None` if the profile cannot be used.
pub(crate) fn convert_to_pro_photo(profile: &ColorProfile, pixels: &[u16]) -> Option<Vec<u16>> {
    let target = icc_profile(ColorSpace::ProPhotoRgb);
    let options = TransformOptions::default();
    let transform = profile
        .create_transform_16bit(Layout::Rgba, &target, Layout::Rgba, options)
        .ok()?;
    let mut result = vec![0; pixels.len()];
    transform.transform(pixels, &mut result).ok()?;
    Some(result)
}

/// Read the profile of a printer or a color space, and its original data.
pub(crate) fn read_printer(path: &Path) -> Result<(ColorProfile, Vec<u8>), ImageError> {
    let error = |message: String| ImageError::Profile {
        path: path.to_path_buf(),
        message,
    };
    let content = std::fs::read(path).map_err(|e| error(e.to_string()))?;
    let profile = ColorProfile::new_from_slice(&content).map_err(|e| error(e.to_string()))?;
    let has_other_use = matches!(
        profile.profile_class,
        ProfileClass::DeviceLink | ProfileClass::Abstract | ProfileClass::Named
    );
    if channels(&profile).is_none() || has_other_use {
        return Err(error("only RGB and CMYK profiles are supported".into()));
    }
    Ok((profile, content))
}

/// A soft proof transform: simulates printing through an ICC profile.
///
/// The image is converted to the printer's numbers like in an export, and from there to the colors
/// that were measured on paper. White is that of the paper, but black is as dark as it really gets.
pub struct ProofTransform {
    to_printer: FileEncoder,
    /// Keeps all colors that can be printed, to find those that cannot.
    exact: FileEncoder,
    paper: Paper,
    light: Light,
}

/// How the numbers of a printer look.
enum Paper {
    Curves(Box<Profile>),
    Table(ColorTable),
}

impl ProofTransform {
    /// Load the profile of a printer and prepare the proof.
    pub fn new(printer: &PrinterProfile) -> Result<Self, ImageError> {
        let (icc, _) = read_printer(&printer.path)?;
        let exact = PrinterProfile {
            intent: RenderingIntent::RelativeColorimetric,
            ..printer.clone()
        };
        let to_printer = FileEncoder::for_printer(&icc, printer)?;
        let paper = match &to_printer {
            FileEncoder::Curves(_) => {
                Profile::from_icc_profile(&icc).map(|profile| Paper::Curves(Box::new(profile)))
            }
            FileEncoder::Table(_) => table_from_printer(&icc).map(Paper::Table),
        };
        let (Some(paper), Some(light)) = (paper, Light::new()) else {
            return Err(ImageError::Profile {
                path: printer.path.clone(),
                message: "it does not tell how prints look".to_string(),
            });
        };
        Ok(Self {
            to_printer,
            exact: FileEncoder::for_printer(&icc, &exact)?,
            paper,
            light,
        })
    }

    /// What `image` looks like when printed. With `mark_gamut`, colors that the printer
    /// cannot reproduce are tinted magenta.
    pub(crate) fn apply(&self, image: &LinearImage, mark_gamut: bool) -> LinearImage {
        let (width, height) = image.dimensions();
        let mut result = LinearImage::new(width, height);
        result.for_each_row(|y, row, (numbers, exact): &mut (Vec<_>, Vec<_>)| {
            let source = image.row(y);
            self.to_printer.encode_row(source, numbers);
            if mark_gamut {
                self.exact.encode_row(source, exact);
            }
            for (x, pixel) in row.iter_mut().enumerate() {
                let mut light = self.printed(numbers[x]);
                if mark_gamut && !self.is_printable(source[x], exact[x]) {
                    let [r, g, b] = light.map(even);
                    light = [(r + 1.0) * 0.5, g * 0.3, (b + 1.0) * 0.5]
                        .map(|value| decode(value.clamp(0.0, 1.0)));
                }
                let [r, g, b] = light.map(f16::from_f32);
                *pixel = [r, g, b, source[x][3]];
            }
        });
        result
    }

    fn printed(&self, numbers: Numbers) -> Rgb {
        match &self.paper {
            Paper::Curves(profile) => profile.light(numbers),
            Paper::Table(table) => self.light.of_xyz(table.xyz(numbers)),
        }
    }

    /// Whether `numbers` from the exact conversion look like the color of the photo.
    fn is_printable(&self, pixel: Pixel, numbers: Numbers) -> bool {
        /// Distance in CIE Lab. Printable colors are not exact in tables either.
        const TOLERANCE: f32 = 5.0;

        let [r, g, b, _] = pixel.map(f16::to_f32);
        match (&self.exact, &self.paper) {
            (FileEncoder::Table(printer), Paper::Table(paper)) => {
                let wanted = to_lab(printer.wanted([r, g, b]));
                let printed = to_lab(paper.xyz(numbers));
                let distance = (0..3)
                    .map(|i| (wanted[i] - printed[i]).powi(2))
                    .sum::<f32>();
                distance <= TOLERANCE * TOLERANCE
            }
            _ => {
                let wanted = self.light.of_xyz(self.light.to_xyz([r, g, b]));
                !is_changed(wanted, self.printed(numbers))
            }
        }
    }
}

/// Whether the difference between two linear colors is easy to see.
fn is_changed(before: Rgb, after: Rgb) -> bool {
    (0..3).any(|i| (even(before[i]) - even(after[i])).abs() > 0.02)
}

/// Encode light like sRGB, but with negative values, which colors outside of sRGB have.
fn even(light: f32) -> f32 {
    encode(light.abs()).copysign(light)
}

pub(crate) fn icc_profile(color_space: ColorSpace) -> ColorProfile {
    match color_space {
        ColorSpace::Srgb => ColorProfile::new_srgb(),
        ColorSpace::DisplayP3 => ColorProfile::new_display_p3(),
        ColorSpace::AdobeRgb => ColorProfile::new_adobe_rgb(),
        ColorSpace::Rec2020 => ColorProfile::new_bt2020(),
        ColorSpace::ProPhotoRgb => ColorProfile::new_pro_photo_rgb(),
    }
}

/// The ICC profile to store in files. `None` if it could not be written.
pub(crate) fn icc_data(color_space: ColorSpace) -> Option<Vec<u8>> {
    /// Year, month, day, hours, minutes, and seconds in the header.
    const CREATION_DATE: std::ops::Range<usize> = 24..36;
    const WHITE_POINT: std::ops::Range<usize> = 68..80;
    /// The only allowed one, D50.
    const D50: [u32; 3] = [0xf6d6, 0x1_0000, 0xd32d];

    let mut data = align_tags(&icc_profile(color_space).encode().ok()?)?;
    // The library always writes the current time, which would make equal exports differ.
    let date = [2024u16, 1, 1, 0, 0, 0].map(u16::to_be_bytes);
    data.get_mut(CREATION_DATE)?
        .copy_from_slice(date.as_flattened());
    // The library rounds it, which strict readers complain about.
    data.get_mut(WHITE_POINT)?
        .copy_from_slice(D50.map(u32::to_be_bytes).as_flattened());
    Some(data)
}

/// Let the content of every tag start at a multiple of 4 bytes, as the ICC specification
/// demands. The library puts them next to each other.
fn align_tags(profile: &[u8]) -> Option<Vec<u8>> {
    /// Header and number of tags.
    const START: usize = 132;
    /// Name, position, and length of a tag.
    const ENTRY: usize = 12;

    let number = |position: usize| {
        let bytes = profile.get(position..position + 4)?;
        Some(u32::from_be_bytes(bytes.try_into().ok()?) as usize)
    };
    let count = number(START - 4)?;
    let mut aligned = profile.get(..START + count * ENTRY)?.to_vec();
    for index in 0..count {
        let entry = START + index * ENTRY;
        let (position, length) = (number(entry + 4)?, number(entry + 8)?);
        let start = u32::try_from(aligned.len()).ok()?;
        aligned[entry + 4..entry + 8].copy_from_slice(&start.to_be_bytes());
        aligned.extend(profile.get(position..position + length)?);
        aligned.resize(aligned.len().next_multiple_of(4), 0);
    }
    let length = u32::try_from(aligned.len()).ok()?;
    aligned[..4].copy_from_slice(&length.to_be_bytes());
    Some(aligned)
}

/// Converts the numbers of a file to linear light.
pub(crate) struct Decoder {
    to_linear: Matrix,
    /// Light for every possible number.
    tables: [Vec<f32>; 3],
}

impl Decoder {
    /// For numbers up to `highest`.
    pub fn new(profile: &Profile, highest: u16) -> Self {
        let table = |curve: &Vec<f32>| {
            (0..=highest)
                .map(|value| at(curve, f32::from(value) / f32::from(highest)))
                .collect()
        };
        Self {
            to_linear: profile.to_linear,
            tables: profile.curves.each_ref().map(table),
        }
    }

    /// For sRGB numbers up to `highest`, without rounding from sampled curves.
    pub fn srgb(highest: u16) -> Self {
        let table: Vec<f32> = (0..=highest)
            .map(|value| decode(f32::from(value) / f32::from(highest)))
            .collect();
        Self {
            to_linear: IDENTITY,
            tables: [table.clone(), table.clone(), table],
        }
    }

    pub fn apply(&self, color: [usize; 3]) -> Rgb {
        let light = std::array::from_fn(|i| self.tables[i][color[i]]);
        multiply(&self.to_linear, light)
    }
}

/// Converts linear light to the numbers of a file or a screen.
#[derive(Debug, Clone)]
pub struct Encoder {
    pub(crate) from_linear: Matrix,
    /// Numbers from 0 to 1 for the bits of every 16-bit floating point number up to 1.
    tables: [Vec<f32>; 3],
}

/// Bits of the number 1.
const WHITE: u16 = 0x3c00;

impl Encoder {
    pub fn new(profile: &Profile) -> Self {
        let table = |curve: &Vec<f32>| {
            let mut index = 0;
            (0..=WHITE)
                .map(|bits| {
                    let light = f16::from_bits(bits).to_f32();
                    while index + 2 < curve.len() && curve[index + 1] < light {
                        index += 1;
                    }
                    let (low, high) = (curve[index], curve[index + 1]);
                    let along = if high > low {
                        ((light - low) / (high - low)).clamp(0.0, 1.0)
                    } else {
                        0.0
                    };
                    (index as f32 + along) / (curve.len() - 1) as f32
                })
                .collect()
        };
        Self {
            from_linear: profile.from_linear,
            tables: profile.curves.each_ref().map(table),
        }
    }

    pub fn srgb() -> &'static Self {
        static SRGB: LazyLock<Encoder> = LazyLock::new(|| {
            let table: Vec<f32> = (0..=WHITE)
                .map(|bits| encode(f16::from_bits(bits).to_f32()))
                .collect();
            Encoder {
                from_linear: IDENTITY,
                tables: [table.clone(), table.clone(), table],
            }
        });
        &SRGB
    }

    pub fn of(color_space: ColorSpace) -> Self {
        match color_space {
            ColorSpace::Srgb => Self::srgb().clone(),
            _ => Self::new(&Profile::of(color_space)),
        }
    }

    /// Numbers from 0 to 1. Colors that the profile does not contain are clipped.
    pub fn apply(&self, color: Rgb) -> Rgb {
        // Infinity would turn into NaN, which would spread to the other channels.
        let highest = f32::from(f16::MAX);
        let color = color.map(|light| {
            if light.is_nan() {
                0.0
            } else {
                light.clamp(-highest, highest)
            }
        });
        let light = multiply(&self.from_linear, color);
        std::array::from_fn(|i| self.look_up(i, light[i]))
    }

    /// Numbers from 0 to 1 for a row of pixels.
    pub fn encode_row(&self, source: &[Pixel], numbers: &mut Vec<[f32; 4]>) {
        numbers.clear();
        numbers.extend(source.iter().map(|pixel| {
            let [r, g, b, a] = pixel.map(f16::to_f32);
            let [r, g, b] = self.apply([r, g, b]);
            [r, g, b, a.clamp(0.0, 1.0)]
        }));
    }

    /// The number for the light of one channel.
    pub(crate) fn look_up(&self, channel: usize, light: f32) -> f32 {
        // Zero must not be negative, because its bits are the index.
        let light = light.clamp(0.0, 1.0).abs();
        self.tables[channel][usize::from(f16::from_f32(light).to_bits())]
    }
}

fn steps() -> impl Iterator<Item = f32> {
    (0..=STEPS).map(|step| step as f32 / STEPS as f32)
}

/// Sample a curve from numbers to light. The result never falls.
pub(crate) fn sample(curve: &ToneReprCurve) -> Option<Vec<f32>> {
    let light: Vec<f32> = match curve {
        ToneReprCurve::Lut(values) => match values.as_slice() {
            [] => steps().collect(),
            // A single number is a gamma value with 8 fractional bits.
            [gamma] => {
                let gamma = f32::from(*gamma) / 256.0;
                steps().map(|value| value.powf(gamma)).collect()
            }
            _ => {
                let values: Vec<f32> = values.iter().map(|v| f32::from(*v) / 65535.0).collect();
                steps().map(|value| at(&values, value)).collect()
            }
        },
        ToneReprCurve::Parametric(parameters) => {
            // Types 0 to 4 of the ICC specification.
            let [g, a, b, c, d, e, f] = match *parameters.as_slice() {
                [g] => [g, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0],
                [g, a, b] => [g, a, b, 0.0, -b / a, 0.0, 0.0],
                [g, a, b, c] => [g, a, b, 0.0, -b / a, c, c],
                [g, a, b, c, d] => [g, a, b, c, d, 0.0, 0.0],
                [g, a, b, c, d, e, f] => [g, a, b, c, d, e, f],
                _ => return None,
            };
            let light = |x: f32| {
                if x < d {
                    c * x + f
                } else {
                    (a * x + b).max(0.0).powf(g) + e
                }
            };
            steps().map(light).collect()
        }
    };
    let mut highest = 0.0_f32;
    let rising = light.into_iter().map(|light| {
        highest = highest.max(light.min(1.0));
        highest
    });
    let rising: Vec<f32> = rising.collect();
    // Otherwise, it would only contain black.
    rising
        .last()
        .is_some_and(|last| *last > 0.0)
        .then_some(rising)
}

/// The value of a sampled curve at a position from 0 to 1.
pub(crate) fn at(samples: &[f32], position: f32) -> f32 {
    let last = samples.len() - 1;
    let position = position * last as f32;
    let index = (position as usize).min(last - 1);
    let (low, high) = (samples[index], samples[index + 1]);
    low + (high - low) * (position - index as f32)
}

pub(crate) type Precise = [[f64; 3]; 3];

/// Linear colors of a profile to CIE XYZ.
pub(crate) fn colorants(profile: &ColorProfile) -> Precise {
    let [red, green, blue]: [Xyzd; 3] = [
        profile.red_colorant,
        profile.green_colorant,
        profile.blue_colorant,
    ];
    [
        [red.x, green.x, blue.x],
        [red.y, green.y, blue.y],
        [red.z, green.z, blue.z],
    ]
}

/// Scale the rows so that white has these values, in spite of rounded numbers in the profile.
pub(crate) fn white_balanced(matrix: Precise, white: [f64; 3]) -> Precise {
    std::array::from_fn(|row| {
        let sum: f64 = matrix[row].iter().sum();
        matrix[row].map(|value| value * white[row] / sum)
    })
}

pub(crate) fn to_single(matrix: Precise) -> Matrix {
    matrix.map(|row| row.map(|value| value as f32))
}

fn product(a: &Precise, b: &Precise) -> Precise {
    a.map(|row| std::array::from_fn(|i| (0..3).map(|k| row[k] * b[k][i]).sum()))
}

/// `None` if the matrix cannot be inverted.
pub(crate) fn inverse(matrix: &Precise) -> Option<Precise> {
    let matrix = Matrix3d { v: *matrix };
    (matrix.determinant()?.abs() > 1e-9).then(|| matrix.inverse().v)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: Rgb, expected: Rgb, tolerance: f32) {
        let is_close = (0..3).all(|i| (actual[i] - expected[i]).abs() <= tolerance);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    #[test]
    fn test_profiles_follow_the_specification() {
        for color_space in ColorSpace::ALL {
            let data = icc_data(color_space).unwrap();
            let number = |position: usize| {
                u32::from_be_bytes(data[position..position + 4].try_into().unwrap()) as usize
            };
            assert_eq!((number(0), data.len() % 4), (data.len(), 0));
            assert_eq!([68, 72, 76].map(number), [0xf6d6, 0x1_0000, 0xd32d]);
            for index in 0..number(128) {
                let position = number(132 + index * 12 + 4);
                assert_eq!(position % 4, 0, "{color_space:?}");
                assert!(position + number(132 + index * 12 + 8) <= data.len());
            }
            let original = Profile::from_icc_profile(&icc_profile(color_space)).unwrap();
            let read = ColorProfile::new_from_slice(&data).unwrap();
            let read = Profile::from_icc_profile(&read).unwrap();
            for number in [0.0, 0.02, 0.3, 0.7, 1.0] {
                let numbers = [number, 0.5, 1.0 - number, 1.0];
                assert_close(read.light(numbers), original.light(numbers), 1e-3);
            }
        }
    }

    #[test]
    fn test_profiles_do_not_contain_the_current_time() {
        let data = icc_data(ColorSpace::ProPhotoRgb).unwrap();
        assert_eq!(&data[24..36], &[7, 232, 0, 1, 0, 1, 0, 0, 0, 0, 0, 0]);
        assert_eq!(&data[36..40], b"acsp");
    }

    #[test]
    fn test_icc_profile_of_srgb_matches_its_definition() {
        let profile = Profile::of(ColorSpace::Srgb);
        for (actual, expected) in profile.to_linear.iter().zip(IDENTITY) {
            assert_close(*actual, expected, 1e-6);
        }
        let encoder = Encoder::new(&profile);
        for color in [[0.5; 3], [0.4, 0.1, 0.02], [0.001; 3]] {
            assert_close(encoder.apply(color), Encoder::srgb().apply(color), 1e-3);
        }
    }

    /// Values calculated from the primaries and curves in the published definitions.
    #[test]
    fn test_known_colors() {
        let red = Decoder::srgb(255).apply([255, 0, 0]);
        let in_space = |space| Encoder::of(space).apply(red);
        assert_close(in_space(ColorSpace::Srgb), [1.0, 0.0, 0.0], 1e-3);
        assert_close(in_space(ColorSpace::DisplayP3), [0.918, 0.200, 0.139], 2e-3);
        assert_close(in_space(ColorSpace::AdobeRgb), [0.859, 0.0, 0.0], 0.012);
        assert_close(
            in_space(ColorSpace::ProPhotoRgb),
            [0.702, 0.276, 0.104],
            2e-3,
        );
    }

    #[test]
    fn test_roundtrip_in_every_color_space() {
        for space in ColorSpace::ALL {
            let decoder = Decoder::new(&Profile::of(space), 255);
            let encoder = Encoder::of(space);
            for color in [
                [0; 3],
                [255; 3],
                [128; 3],
                [200, 100, 50],
                [3, 9, 250],
                [255, 0, 0],
            ] {
                let result = encoder.apply(decoder.apply(color));
                let result = result.map(|value| (value * 255.0).round() as usize);
                assert_eq!(result, color, "{space:?}");
            }
        }
    }

    #[test]
    fn test_stored_profile_can_be_read() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("screen.icc");
        for space in ColorSpace::ALL {
            std::fs::write(&path, icc_data(space).unwrap()).unwrap();
            let profile = Profile::read(&path).unwrap();
            for (actual, expected) in profile.to_linear.iter().zip(Profile::of(space).to_linear) {
                assert_close(*actual, expected, 1e-3);
            }
        }
        std::fs::write(&path, b"not a profile").unwrap();
        assert!(matches!(
            Profile::read(&path),
            Err(ImageError::Profile { .. })
        ));
    }

    #[test]
    fn test_grey_profile() {
        let content = ColorProfile::new_gray_with_gamma(1.0).encode().unwrap();
        let Some(FileProfile::Simple(profile)) = FileProfile::parse(&content) else {
            panic!("not supported");
        };
        assert_close(Decoder::new(&profile, 255).apply([51; 3]), [0.2; 3], 1e-3);
        assert!(FileProfile::parse(b"damaged").is_none());
    }

    #[test]
    fn test_general_conversion() {
        let source = Profile::of(ColorSpace::AdobeRgb);
        let pixel = [50000, 20000, 10000, 65535];
        let converted = convert_to_pro_photo(&icc_profile(ColorSpace::AdobeRgb), &pixel).unwrap();
        let color = |pixel: &[u16]| std::array::from_fn(|i| usize::from(pixel[i]));
        let target = Profile::of(ColorSpace::ProPhotoRgb);
        assert_close(
            Decoder::new(&target, u16::MAX).apply(color(&converted)),
            Decoder::new(&source, u16::MAX).apply(color(&pixel)),
            2e-3,
        );
        assert_eq!(converted[3], 65535);
    }

    /// A proof for a printer that can print the colors of a color space.
    fn proof(color_space: ColorSpace, intent: RenderingIntent) -> ProofTransform {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("printer.icc");
        std::fs::write(&path, icc_data(color_space).unwrap()).unwrap();
        ProofTransform::new(&PrinterProfile {
            path,
            intent,
            black_point_compensation: true,
        })
        .unwrap()
    }

    fn image(colors: &[Rgb]) -> LinearImage {
        let pixels = colors
            .iter()
            .map(|[r, g, b]| [*r, *g, *b, 1.0].map(f16::from_f32));
        LinearImage::from_pixels(colors.len() as u32, 1, pixels.collect()).unwrap()
    }

    fn assert_same_look(actual: &LinearImage, x: u32, expected: Rgb) {
        let [r, g, b, _] = actual.get(x, 0);
        assert_close([r, g, b].map(even), expected.map(even), 0.01);
    }

    #[test]
    fn test_proof_changes_nothing_if_the_printer_has_all_colors() {
        let colors = [
            [0.2, 0.03, 0.01],
            [0.0; 3],
            [0.001; 3],
            [1.0; 3],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
        ];
        for color_space in ColorSpace::ALL {
            for intent in RenderingIntent::ALL {
                let proof = proof(color_space, intent);
                for mark_gamut in [false, true] {
                    let result = proof.apply(&image(&colors), mark_gamut);
                    for (x, color) in (0..).zip(colors) {
                        assert_same_look(&result, x, color);
                    }
                }
            }
        }
    }

    #[test]
    fn test_proof_shows_and_marks_colors_outside_of_srgb() {
        // Pure green of Display P3.
        let green = multiply(
            &Profile::of(ColorSpace::DisplayP3).to_linear,
            [0.0, 1.0, 0.0],
        );
        assert!(green[0] < -0.2, "{green:?}");
        let photo = image(&[green, [0.2; 3]]);

        let large = proof(ColorSpace::DisplayP3, RenderingIntent::RelativeColorimetric);
        let result = large.apply(&photo, true);
        assert_same_look(&result, 0, green);

        let small = proof(ColorSpace::Srgb, RenderingIntent::RelativeColorimetric);
        let result = small.apply(&photo, false);
        assert!(result.get(0, 0)[0] > -0.01, "{:?}", result.get(0, 0));
        let marked = small.apply(&photo, true);
        let [red, green, blue, _] = marked.get(0, 0);
        assert!(red > 0.2 && blue > 0.2 && green < 0.1);
        assert_same_look(&marked, 1, [0.2; 3]);
    }

    #[test]
    fn test_proof_transform_rejects_missing_file() {
        let result = ProofTransform::new(&PrinterProfile {
            path: "/nonexistent/printer.icc".into(),
            intent: RenderingIntent::Perceptual,
            black_point_compensation: true,
        });
        assert!(result.is_err());
    }
}
