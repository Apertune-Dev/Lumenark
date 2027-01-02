//! Prepares adjustments for rendering.
//!
//! White balance and exposure multiply linear light. Everything after them works
//! on encoded values (ADR-014). All of this uses the primaries of Rec. 2020, so that
//! saturated colors are not cut off (ADR-019). All tone settings and curves are combined
//! into one table, so both renderers only look values up.

use lumenark_core::{ADJUSTMENT_RANGE, Adjustments, Light, ToneCurve, ToneCurves};

use crate::color::{Rgb, SRGB_FROM_WIDE, WIDE_FROM_SRGB, decode, encode, multiply, wide_luminance};
use crate::grade::{self, Grading, Mixer};

/// Table entries for a range of 1.
const STEPS: usize = 256;
/// Highest encoded value in the table, about 4.5 stops above white.
const HIGHEST: usize = 4;
/// How much the temperature at 100 changes each channel, in stops.
///
/// This is a shift of 200 mired, enough to correct photos taken in lamp light. It
/// is calculated from the light of black bodies at 600 and 450 nm relative to
/// 545 nm, which by Wien's law is proportional to the shift.
const TEMPERATURE_STOPS: Rgb = [0.7, 0.0, -1.6];
/// How much the tint at 100 changes green, in stops.
const TINT_STOPS: f32 = -1.0;

/// Adjustments in a form that can be applied to a color.
#[derive(Debug, Clone, PartialEq)]
pub struct Adjust {
    /// Factors for linear light.
    pub gain: Rgb,
    /// Encoded values of each channel after the tone settings, for evenly spaced
    /// values before them. Empty if they change nothing.
    pub table: Vec<Rgb>,
    pub mixer: Option<Mixer>,
    /// From -1 to 1.
    pub vibrance: f32,
    pub saturation: f32,
    pub grading: Option<Grading>,
}

impl Adjust {
    pub fn new(adjustments: &Adjustments) -> Self {
        let exposure = adjustments.light.exposure.exp2();
        let white_balance = white_balance_gain(
            adjustments.white_balance.temperature,
            adjustments.white_balance.tint,
        );
        Self {
            gain: white_balance.map(|gain| gain * exposure),
            table: tone_table(&adjustments.light, &adjustments.curves),
            mixer: Mixer::black_white(&adjustments.black_white)
                .or_else(|| Mixer::new(&adjustments.mixer)),
            vibrance: adjustments.color.vibrance / 100.0,
            saturation: adjustments.color.saturation / 100.0,
            grading: Grading::new(&adjustments.grading),
        }
    }

    /// Adjust linear light. Must match `adjust` in `combine.wgsl`.
    pub fn apply(&self, light: Rgb) -> Rgb {
        let light = multiply(&WIDE_FROM_SRGB, light);
        let light: Rgb = std::array::from_fn(|i| light[i] * self.gain[i]);
        multiply(&SRGB_FROM_WIDE, self.change_tone(light))
    }

    /// Whether no color is left.
    pub fn is_black_white(&self) -> bool {
        let is_gray = |mixer: &Mixer| mixer.colors.iter().all(|[_, _, color, _]| *color == -1.0);
        self.saturation == -1.0 || self.mixer.as_ref().is_some_and(is_gray)
    }

    /// Whether this only multiplies light.
    pub fn is_gain(&self) -> bool {
        self.table.is_empty()
            && self.mixer.is_none()
            && self.vibrance == 0.0
            && self.saturation == 0.0
            && self.grading.is_none()
    }

    fn change_tone(&self, light: Rgb) -> Rgb {
        if self.is_gain() {
            return light;
        }
        let mut color = light.map(encode);
        if !self.table.is_empty() {
            color = std::array::from_fn(|i| self.look_up(color[i], i));
        }
        if let Some(mixer) = &self.mixer {
            color = grade::mix_encoded(mixer, color);
        }
        color = self.saturate(color);
        if let Some(grading) = &self.grading {
            color = grading.apply(color);
        }
        color.map(decode)
    }

    fn look_up(&self, value: f32, channel: usize) -> f32 {
        let last = self.table.len() - 1;
        let position = (value * STEPS as f32).clamp(0.0, last as f32);
        let index = (position as usize).min(last - 1);
        let (low, high) = (self.table[index][channel], self.table[index + 1][channel]);
        low + (high - low) * (position - index as f32)
    }

    fn saturate(&self, color: Rgb) -> Rgb {
        let highest = color[0].max(color[1]).max(color[2]);
        let lowest = color[0].min(color[1]).min(color[2]);
        if highest <= 0.0 {
            return color;
        }
        let muted = lowest / highest;
        let factor = (1.0 + self.saturation) * (1.0 + self.vibrance * muted);
        let grey = wide_luminance(color);
        color.map(|value| (grey + (value - grey) * factor).max(0.0))
    }
}

/// Factors for each channel that keep the brightness of grey.
fn white_balance_gain(temperature: f32, tint: f32) -> Rgb {
    let mut stops = TEMPERATURE_STOPS.map(|stops| stops * temperature / 100.0);
    stops[1] += TINT_STOPS * tint / 100.0;
    let gain = stops.map(f32::exp2);
    let brightness = wide_luminance(gain);
    gain.map(|gain| gain / brightness)
}

/// Temperature and tint that turn a color in linear light into grey, as far as the
/// range allows. `None` for colors that are too dark to tell.
pub fn neutralize(color: Rgb) -> Option<[f32; 2]> {
    /// About 8 of 255 when encoded.
    const TOO_DARK: f32 = 0.0025;

    let color = multiply(&WIDE_FROM_SRGB, color);
    if color.iter().any(|light| *light < TOO_DARK) {
        return None;
    }
    let [red, green, blue] = color.map(f32::log2);
    let [red_stops, _, blue_stops] = TEMPERATURE_STOPS;
    let temperature = (blue - red) / (red_stops - blue_stops);
    let tint = (red + red_stops * temperature - green) / TINT_STOPS;
    let (low, high) = (*ADJUSTMENT_RANGE.start(), *ADJUSTMENT_RANGE.end());
    Some([temperature, tint].map(|value| (value * 100.0).clamp(low, high)))
}

fn tone_table(light: &Light, curves: &ToneCurves) -> Vec<Rgb> {
    let has_curves = [&curves.rgb, &curves.red, &curves.green, &curves.blue]
        .iter()
        .any(|curve| !curve.is_neutral());
    // Exposure is part of `gain`.
    let has_tone = *light != Light::with_exposure(light.exposure);
    if !has_curves && !has_tone {
        return Vec::new();
    }

    let all = SampledCurve::new(&curves.rgb);
    let channels = [&curves.red, &curves.green, &curves.blue].map(SampledCurve::new);
    (0..=STEPS * HIGHEST)
        .map(|index| {
            let value = tone(index as f32 / STEPS as f32, light);
            let value = all.apply(value);
            std::array::from_fn(|i| channels[i].apply(value))
        })
        .collect()
}

/// Apply the tone settings to an encoded value, which can be above 1.
///
/// Every step rises everywhere, so brighter areas stay brighter.
fn tone(value: f32, light: &Light) -> f32 {
    /// Highlights are values above this.
    const MIDDLE: f32 = 0.5;

    let mut x = value.powf((-light.brightness / 100.0).exp2());

    if x < 1.0 {
        let contrast = light.contrast / 100.0;
        x += 0.9 * contrast * x * (1.0 - x) * (2.0 * x - 1.0);

        let shadows = light.shadows / 100.0;
        // Darkening is limited, because more would reverse the darkest tones.
        let strength = if shadows > 0.0 { 2.0 } else { 0.9 };
        x += strength * shadows * x * (1.0 - x).powi(3);
    }

    if x > MIDDLE {
        let highlights = light.highlights / 100.0;
        let above = x - MIDDLE;
        x = MIDDLE
            + if highlights < 0.0 {
                // Compresses more the brighter it is, which brings back light
                // above white.
                above / (1.0 - highlights * above)
            } else {
                above + 0.8 * highlights * above * above
            };
    }

    let white = 1.0 - 0.25 * light.whites / 100.0;
    let black = -0.1 * light.blacks / 100.0;
    ((x - black) / (white - black)).max(0.0)
}

/// A curve prepared for fast lookups. `None` if it changes nothing.
struct SampledCurve(Option<Vec<f32>>);

impl SampledCurve {
    fn new(curve: &ToneCurve) -> Self {
        Self((!curve.is_neutral()).then(|| curve.samples(4 * STEPS + 1)))
    }

    /// Above white, the curve continues in the direction that it has there, so that
    /// light is only cut off where the curve is flat.
    fn apply(&self, value: f32) -> f32 {
        let Some(samples) = &self.0 else {
            return value;
        };
        let last = samples.len() - 1;
        if value > 1.0 {
            let slope = (samples[last] - samples[last - 1]) * last as f32;
            return (samples[last] + (value - 1.0) * slope).max(0.0);
        }
        let position = value.max(0.0) * last as f32;
        let index = (position as usize).min(last - 1);
        let (low, high) = (samples[index], samples[index + 1]);
        low + (high - low) * (position - index as f32)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linear(wide: Rgb) -> Rgb {
        multiply(&SRGB_FROM_WIDE, wide.map(decode))
    }

    /// Apply to an encoded color with the primaries of Rec. 2020.
    fn adjust(change: impl FnOnce(&mut Adjustments), color: Rgb) -> Rgb {
        let mut adjustments = Adjustments::default();
        change(&mut adjustments);
        let result = Adjust::new(&adjustments).apply(linear(color));
        multiply(&WIDE_FROM_SRGB, result).map(encode)
    }

    fn adjust_grey(change: impl FnOnce(&mut Adjustments), grey: f32) -> f32 {
        adjust(change, [grey; 3])[0]
    }

    fn assert_close(actual: Rgb, expected: Rgb) {
        let is_close = (0..3).all(|i| (actual[i] - expected[i]).abs() < 2e-3);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    #[test]
    fn test_tones_never_swap() {
        let extremes = [-100.0, 0.0, 100.0];
        for case in 0..3_usize.pow(6) {
            let value = |digit| extremes[case / 3_usize.pow(digit) % 3];
            let light = Light {
                brightness: value(0),
                contrast: value(1),
                highlights: value(2),
                shadows: value(3),
                whites: value(4),
                blacks: value(5),
                ..Default::default()
            };
            let tones: Vec<_> = (0..=STEPS * HIGHEST)
                .map(|index| tone(index as f32 / STEPS as f32, &light))
                .collect();
            assert!(tones.is_sorted_by(|a, b| *b >= *a - 1e-6), "{light:?}");
        }
    }

    #[test]
    fn test_each_setting_changes_its_tones() {
        // Black and white stay, dark gets darker, bright gets brighter.
        for (before, change) in [(0.0, 0.0), (0.25, -1.0), (0.75, 1.0), (1.0, 0.0)] {
            let after = adjust_grey(|a| a.light.contrast = 60.0, before);
            let direction = if (after - before).abs() < 1e-3 {
                0.0
            } else {
                (after - before).signum()
            };
            assert_eq!(direction, change, "{before} became {after}");
        }
        assert!(adjust_grey(|a| a.light.brightness = 50.0, 0.5) > 0.55);
        assert!((adjust_grey(|a| a.light.brightness = 50.0, 1.0) - 1.0).abs() < 1e-3);
        assert!(adjust_grey(|a| a.light.shadows = 100.0, 0.2) > 0.35);
        assert!((adjust_grey(|a| a.light.shadows = 100.0, 0.9) - 0.9).abs() < 0.01);
        assert!(adjust_grey(|a| a.light.highlights = -100.0, 0.8) < 0.75);
        assert!((adjust_grey(|a| a.light.highlights = -100.0, 0.4) - 0.4).abs() < 1e-3);
        assert!(adjust_grey(|a| a.light.whites = 100.0, 0.8) > 1.0);
        assert!(adjust_grey(|a| a.light.blacks = -100.0, 0.09) < 1e-3);
        assert!(adjust_grey(|a| a.light.blacks = 100.0, 0.0) > 0.05);
    }

    #[test]
    fn test_highlights_bring_back_light_above_white() {
        let recovered = |grey| {
            let change =
                |a: &mut Adjustments| (a.light.exposure, a.light.highlights) = (1.0, -100.0);
            adjust_grey(change, grey)
        };
        assert!(recovered(0.9) < recovered(1.0));
        assert!(recovered(1.0) < 1.0);
    }

    #[test]
    fn test_curves() {
        let color = [0.2, 0.5, 0.8];
        let inverted = |curve: &mut ToneCurve| {
            curve.move_point(0, [0.0, 1.0]);
            curve.move_point(1, [1.0, 0.0]);
        };
        assert_close(
            adjust(|a| inverted(&mut a.curves.rgb), color),
            [0.8, 0.5, 0.2],
        );
        assert_close(
            adjust(|a| inverted(&mut a.curves.blue), color),
            [0.2, 0.5, 0.2],
        );
    }

    #[test]
    fn test_saturation() {
        let color = [0.3, 0.4, 0.6];
        let [red, green, blue] = adjust(|a| a.color.saturation = -100.0, color);
        assert!((red - green).abs() < 1e-3 && (green - blue).abs() < 1e-3);
        assert_close(adjust(|a| a.color.saturation = 80.0, [0.5; 3]), [0.5; 3]);

        // Vibrance changes muted colors more.
        let gain = |color: Rgb| {
            let [red, _, blue] = adjust(|a| a.color.vibrance = 50.0, color);
            (blue - red) / (color[2] - color[0])
        };
        assert!(gain([0.4, 0.45, 0.5]) > gain([0.1, 0.3, 0.6]) + 0.1);
    }

    #[test]
    fn test_white_balance() {
        let [red, _, blue] = adjust(|a| a.white_balance.temperature = 50.0, [0.5; 3]);
        assert!(red > 0.5 && blue < 0.5);
        let [red, green, _] = adjust(|a| a.white_balance.tint = 50.0, [0.5; 3]);
        assert!(red > 0.5 && green < 0.5);

        let gain = white_balance_gain(-70.0, 40.0);
        assert!((wide_luminance(gain) - 1.0).abs() < 1e-5);
    }

    #[test]
    fn test_picked_color_becomes_grey() {
        let cast = [0.6, 0.5, 0.42];
        let [temperature, tint] = neutralize(linear(cast)).unwrap();
        assert!(temperature < 0.0);
        let change = |a: &mut Adjustments| {
            (a.white_balance.temperature, a.white_balance.tint) = (temperature, tint)
        };
        let [red, green, blue] = adjust(change, cast);
        assert!((red - green).abs() < 1e-3 && (green - blue).abs() < 1e-3);

        assert_eq!(neutralize([0.001; 3]), None);
        assert_eq!(neutralize(linear([1.0, 1.0, 0.04])).unwrap()[0], -100.0);
    }

    #[test]
    fn test_curves_keep_light_above_white() {
        let mut curves = ToneCurves::default();
        curves.rgb.add([0.5, 0.6]);
        let table = tone_table(&Light::default(), &curves);
        let at = |value: f32| table[(value * STEPS as f32) as usize][0];
        assert!((at(1.0) - 1.0).abs() < 1e-4);
        // The curve has a slope of 0.8 at white.
        assert!((at(1.5) - 1.4).abs() < 0.01, "{}", at(1.5));

        // Flat at white, because the user moved the white point.
        curves.rgb.move_point(2, [0.8, 1.0]);
        assert_eq!(table_at_two(&curves), 1.0);
        // Falling curves end at black.
        let mut curves = ToneCurves::default();
        curves.red.move_point(0, [0.0, 1.0]);
        curves.red.move_point(1, [1.0, 0.0]);
        assert_eq!(table_at_two(&curves), 0.0);
    }

    #[test]
    fn test_regions_of_curves() {
        let after = adjust_grey(|a| a.curves.rgb.regions.lights = 100.0, 0.6);
        assert!((after - 0.7).abs() < 2e-3, "{after}");
        assert_close(
            adjust(|a| a.curves.green.regions.shadows = -100.0, [0.2; 3]),
            [0.2, 0.1, 0.2],
        );
        // Light above white stays.
        let mut curves = ToneCurves::default();
        curves.rgb.regions.highlights = -100.0;
        assert!((table_at_two(&curves) - 2.0).abs() < 0.01);
    }

    fn table_at_two(curves: &ToneCurves) -> f32 {
        tone_table(&Light::default(), curves)[2 * STEPS][0]
    }
}
