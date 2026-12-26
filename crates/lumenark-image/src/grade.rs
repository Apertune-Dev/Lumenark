//! The color mixer and color grading (ADR-023).
//!
//! Hues are those of Oklab (Björn Ottosson, 2020), where colors with the same hue look alike,
//! no matter how bright or strong they are. All of this must match `grade.wgsl`.

use lumenark_core::{BlackWhite, ColorGrading, ColorMixer, MixerColor, ToneTint};

use crate::color::{
    Matrix, Rgb, SRGB_FROM_WIDE, WIDE_FROM_SRGB, decode, encode, multiply, wide_luminance,
};

/// Linear Rec. 2020 to the cone responses of Oklab.
const CONES_FROM_WIDE: Matrix = [
    [0.616_755_8, 0.360_198_4, 0.023_045_8],
    [0.265_133_1, 0.635_839_4, 0.099_027_6],
    [0.100_102_6, 0.203_906_5, 0.695_990_8],
];
const WIDE_FROM_CONES: Matrix = [
    [2.139_907, -1.246_389_6, 0.106_482_8],
    [-0.884_735_9, 2.163_231, -0.278_495_1],
    [-0.048_573_8, -0.454_503_1, 1.503_076_9],
];
/// Cube roots of cone responses to lightness, green-red, and blue-yellow.
const LAB_FROM_ROOTS: Matrix = [
    [0.210_454_3, 0.793_617_8, -0.004_072],
    [1.977_998_5, -2.428_592_2, 0.450_593_7],
    [0.025_904, 0.782_771_8, -0.808_675_8],
];
const ROOTS_FROM_LAB: Matrix = [
    [1.0, 0.396_337_8, 0.215_803_8],
    [1.0, -0.105_561_3, -0.063_854_2],
    [1.0, -0.089_484_2, -1.291_485_5],
];

/// Hue of each mixer color in degrees.
const HUES: [f32; 8] = [29.0, 53.0, 110.0, 142.0, 195.0, 264.0, 294.0, 328.0];
/// How far 100 moves a hue, as part of the distance to the next color. More could swap hues.
const MOST_HUE: f32 = 0.6;
/// How much 100 brightens a color, in stops.
const MOST_STOPS: f32 = 1.5;
/// Colors with less chroma, relative to their lightness, change less in brightness. The
/// hue of grey is random.
const COLORED: f32 = 0.1;

/// Lightness and chroma of the color that is added at a saturation of 75.
const TINT: [f32; 2] = [0.7, 0.1];
/// Encoded brightness that a luminance of 100 adds, relative to the brightness before.
/// More could make bright tones darker than others.
const MOST_LUMINANCE: f32 = 0.2;
/// Half of the width of the transitions between tones, without and with full blending.
const TRANSITION: [f32; 2] = [0.2, 1.0 / 3.0];
/// The largest exponent of the balance.
const MOST_BALANCE: f32 = 1.5;

fn to_lab(wide: Rgb) -> Rgb {
    let cones = multiply(&CONES_FROM_WIDE, wide);
    multiply(&LAB_FROM_ROOTS, cones.map(|cone| cone.max(0.0).cbrt()))
}

fn from_lab(lab: Rgb) -> Rgb {
    let roots = multiply(&ROOTS_FROM_LAB, lab);
    multiply(&WIDE_FROM_CONES, roots.map(|root| root * root * root))
}

/// Distance between the positions of colors at the largest tolerance.
const FARTHEST: f32 = 0.3;
/// Added to the lightness, because dark areas have hardly any reliable color.
const DARK: f32 = 0.1;

/// Position of a color of the photo (linear sRGB) for color ranges. The distance between two
/// positions says how different the colors look, in parts of the largest tolerance.
///
/// Hue and saturation count most: an object has the same ones in light and in shadow.
pub fn range_position(light: Rgb) -> Rgb {
    const LIGHTNESS_WEIGHT: f32 = 0.25;

    let light = light.map(|light| light.clamp(0.0, 1.0));
    let [lightness, a, b] = to_lab(multiply(&WIDE_FROM_SRGB, light));
    let scale = 1.0 / (FARTHEST * (lightness + DARK));
    [
        lightness * (LIGHTNESS_WEIGHT / FARTHEST),
        a * scale,
        b * scale,
    ]
}

/// Degrees that the end of a range of hues takes at the largest smoothness.
pub const SOFT_HUE: f32 = 60.0;
/// The same for saturation.
pub const SOFT_SATURATION: f32 = 0.5;
/// Less saturated colors have no reliable hue.
pub const GREY_SATURATION: f32 = 0.02;

/// Where a color of the photo (linear sRGB) is in the color wheel: its hue in degrees, and its
/// saturation from 0.0 in the middle to 1.0 at the edge. A color that looks like a place of the
/// wheel is there, and one that is more saturated than the wheel is at its edge.
pub fn wheel_place(light: Rgb) -> [f32; 2] {
    /// Distance between grey and the edge in the positions for color ranges. It follows from the
    /// colors of [`hue_color`].
    const EDGE: f32 = 0.17 / (TINT[0] + DARK) / FARTHEST;

    let [_, a, b] = range_position(light);
    [hue_of([0.0, a, b]), (a.hypot(b) / EDGE).min(1.0)]
}

/// Like [`from_lab`], but less saturated if values were negative otherwise. Cutting them off
/// would change the hue.
fn from_lab_in_range(lab: Rgb) -> Rgb {
    /// Accepted, and cut off.
    const ROUNDING: f32 = -1e-4;
    const HALVINGS: u32 = 8;

    let with_chroma = |part: f32| from_lab([lab[0], lab[1] * part, lab[2] * part]);
    let is_in_range = |wide: Rgb| wide.iter().all(|light| *light >= ROUNDING);
    let mut wide = with_chroma(1.0);
    if !is_in_range(wide) {
        let (mut part, mut step) = (0.0, 0.5);
        for _ in 0..HALVINGS {
            if is_in_range(with_chroma(part + step)) {
                part += step;
            }
            step *= 0.5;
        }
        wide = with_chroma(part);
    }
    wide.map(|light| light.max(0.0))
}

/// The hue in degrees from 0 to 360.
fn hue_of([_, a, b]: Rgb) -> f32 {
    b.atan2(a).to_degrees().rem_euclid(360.0)
}

fn color_of_hue(hue: f32, lightness: f32, chroma: f32) -> Rgb {
    let (sine, cosine) = hue.to_radians().sin_cos();
    from_lab([lightness, chroma * cosine, chroma * sine])
}

/// The encoded sRGB color to show for a hue in degrees and a strength from 0 to 1.
pub fn hue_color(hue: f32, strength: f32) -> [u8; 3] {
    let wide = color_of_hue(hue, TINT[0], 0.17 * strength);
    multiply(&SRGB_FROM_WIDE, wide).map(|light| (encode(light).clamp(0.0, 1.0) * 255.0) as u8)
}

/// The mixer color that is nearest to a color in linear light. `None` for grey.
pub fn mixer_color(light: Rgb) -> Option<MixerColor> {
    /// Smallest chroma relative to the lightness.
    const GREY: f32 = 0.02;

    let lab = to_lab(multiply(&WIDE_FROM_SRGB, light));
    if lab[1].hypot(lab[2]) <= GREY * lab[0].max(0.05) {
        return None;
    }
    let hue = hue_of(lab);
    let distance = |color: MixerColor| {
        let distance = (hue - HUES[color as usize]).rem_euclid(360.0);
        distance.min(360.0 - distance)
    };
    MixerColor::ALL
        .into_iter()
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The color mixer in a form that can be applied.
#[derive(Debug, Clone, PartialEq)]
pub struct Mixer {
    /// For each color: its hue in degrees, how far the hue moves in radians, and how much
    /// the saturation and the brightness in stops change.
    pub colors: [[f32; 4]; 8],
}

impl Mixer {
    /// Black and white, which is the only thing that is left of the color mixer then.
    pub fn black_white(settings: &BlackWhite) -> Option<Self> {
        settings.enabled.then(|| Self {
            colors: MixerColor::ALL.map(|color| {
                let stops = MOST_STOPS * settings.get(color) / 100.0;
                [HUES[color as usize], 0.0, -1.0, stops]
            }),
        })
    }

    /// `None` if it changes nothing.
    pub fn new(mixer: &ColorMixer) -> Option<Self> {
        let colors = MixerColor::ALL.map(|color| {
            let change = mixer.get(color);
            let hue = HUES[color as usize];
            let [before, after] = color.neighbors().map(|other| HUES[other as usize]);
            let distance = if change.hue < 0.0 {
                (hue - before).rem_euclid(360.0)
            } else {
                (after - hue).rem_euclid(360.0)
            };
            let shift = MOST_HUE * distance * change.hue / 100.0;
            [
                hue,
                shift.to_radians(),
                change.saturation / 100.0,
                MOST_STOPS * change.luminance / 100.0,
            ]
        });
        (!mixer.is_neutral()).then_some(Self { colors })
    }

    /// Change a color in linear light with the primaries of Rec. 2020.
    pub fn apply(&self, wide: Rgb) -> Rgb {
        let lab = to_lab(wide);
        let chroma = lab[1].hypot(lab[2]);
        if chroma <= 1e-6 {
            return wide;
        }
        let [shift, saturation, stops] = self.change_at(hue_of(lab));
        let colored = smooth(chroma / (COLORED * lab[0]));
        // Scaling all values by the cube root of a factor multiplies light by it.
        let brightness = (stops * colored / 3.0).exp2();
        let (sine, cosine) = shift.sin_cos();
        let color = brightness * (1.0 + saturation);
        from_lab_in_range([
            lab[0] * brightness,
            (lab[1] * cosine - lab[2] * sine) * color,
            (lab[1] * sine + lab[2] * cosine) * color,
        ])
    }

    /// Fades smoothly between the two nearest colors.
    fn change_at(&self, hue: f32) -> [f32; 3] {
        let mut result = [0.0; 3];
        for (index, color) in self.colors.iter().enumerate() {
            let next = &self.colors[(index + 1) % self.colors.len()];
            let width = (next[0] - color[0]).rem_euclid(360.0);
            let position = (hue - color[0]).rem_euclid(360.0);
            if position < width {
                let part = smooth(position / width);
                result =
                    std::array::from_fn(|i| color[i + 1] + (next[i + 1] - color[i + 1]) * part);
            }
        }
        result
    }
}

/// Color grading in a form that can be applied.
#[derive(Debug, Clone, PartialEq)]
pub struct Grading {
    /// For shadows, midtones, and highlights: the encoded color to add, which does not
    /// change the brightness, and the relative change of the brightness.
    pub tones: [[f32; 4]; 3],
    /// Half of the width of the transitions between tones.
    pub transition: f32,
    /// Moves the tones.
    pub exponent: f32,
}

impl Grading {
    /// `None` if it changes nothing.
    pub fn new(grading: &ColorGrading) -> Option<Self> {
        let [least, most] = TRANSITION;
        (!grading.is_neutral()).then(|| Self {
            tones: [grading.shadows, grading.midtones, grading.highlights].map(tone),
            transition: least + (most - least) * grading.blending / 100.0,
            exponent: MOST_BALANCE.powf(-grading.balance / 100.0),
        })
    }

    /// Change an encoded color with the primaries of Rec. 2020.
    pub fn apply(&self, color: Rgb) -> Rgb {
        let brightness = wide_luminance(color).clamp(0.0, 1.0);
        let tone = brightness.powf(self.exponent);
        let part =
            |center: f32| smooth((tone - center + self.transition) / (2.0 * self.transition));
        let shadows = 1.0 - part(1.0 / 3.0);
        let highlights = part(2.0 / 3.0);
        let weights = [shadows, 1.0 - shadows - highlights, highlights];
        let [red, green, blue, luminance]: [f32; 4] =
            std::array::from_fn(|i| (0..3).map(|tone| self.tones[tone][i] * weights[tone]).sum());
        // Black stays black.
        let darkness = 1.0 - brightness;
        let strength = 1.0 - darkness * darkness * darkness * darkness;
        let tint = [red, green, blue];
        std::array::from_fn(|i| (color[i] * (1.0 + luminance) + tint[i] * strength).max(0.0))
    }
}

fn tone(tint: ToneTint) -> [f32; 4] {
    let [lightness, chroma] = TINT;
    let color = color_of_hue(tint.hue, lightness, chroma).map(encode);
    let grey = wide_luminance(color);
    let [red, green, blue] = color.map(|value| (value - grey) * tint.saturation / 75.0);
    [red, green, blue, MOST_LUMINANCE * tint.luminance / 100.0]
}

/// Apply the mixer to an encoded color.
pub fn mix_encoded(mixer: &Mixer, color: Rgb) -> Rgb {
    mixer.apply(color.map(decode)).map(encode)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Like [`Mixer::apply`] for linear sRGB.
    fn mix(change: impl FnOnce(&mut ColorMixer), color: Rgb) -> Rgb {
        let mut mixer = ColorMixer::default();
        change(&mut mixer);
        let wide = multiply(&WIDE_FROM_SRGB, color);
        multiply(&SRGB_FROM_WIDE, Mixer::new(&mixer).unwrap().apply(wide))
    }

    fn assert_close(actual: Rgb, expected: Rgb) {
        let is_close = (0..3).all(|i| (actual[i] - expected[i]).abs() < 2e-3);
        assert!(is_close, "{actual:?} instead of {expected:?}");
    }

    const BLUE: Rgb = [0.05, 0.1, 0.6];
    const RED: Rgb = [0.6, 0.05, 0.03];

    #[test]
    fn test_nearest_mixer_color() {
        for (color, light) in [
            (MixerColor::Red, [1.0, 0.0, 0.0]),
            (MixerColor::Orange, [1.0, 0.21, 0.0]),
            (MixerColor::Yellow, [1.0, 1.0, 0.0]),
            (MixerColor::Green, [0.0, 1.0, 0.0]),
            (MixerColor::Aqua, [0.0, 1.0, 1.0]),
            (MixerColor::Blue, [0.0, 0.0, 1.0]),
            (MixerColor::Purple, [0.21, 0.0, 1.0]),
            (MixerColor::Magenta, [1.0, 0.0, 1.0]),
        ] {
            assert_eq!(mixer_color(light), Some(color));
        }
        assert_eq!(mixer_color([0.4; 3]), None);
        assert_eq!(mixer_color([0.0; 3]), None);
    }

    #[test]
    fn test_mixer_changes_only_its_color() {
        let change = |mixer: &mut ColorMixer| {
            let blue = mixer.get_mut(MixerColor::Blue);
            (blue.hue, blue.saturation, blue.luminance) = (50.0, -40.0, 80.0);
        };
        assert_close(mix(change, RED), RED);
        assert_close(mix(change, [0.4; 3]), [0.4; 3]);
        assert_close(mix(change, [3.0, 0.2, 0.1]), [3.0, 0.2, 0.1]);
        assert!(mix(change, BLUE)[0] > BLUE[0] + 0.1);
    }

    #[test]
    fn test_mixer_settings() {
        let grey = mix(
            |m| m.get_mut(MixerColor::Red).saturation = -100.0,
            [1.0, 0.0, 0.0],
        );
        assert!((grey[0] - grey[1]).abs() < 0.02 && (grey[1] - grey[2]).abs() < 0.02);
        // Red becomes more orange, or more magenta.
        let hue_after = |change| {
            let color = mix(|m| m.get_mut(MixerColor::Red).hue = change, [1.0, 0.0, 0.0]);
            hue_of(to_lab(multiply(&WIDE_FROM_SRGB, color)))
        };
        assert!((hue_after(100.0) - (29.0 + 0.6 * 24.0)).abs() < 1.0);
        assert!((hue_after(-50.0) - (29.0 - 0.3 * 61.0)).abs() < 1.0);
        // 1.5 stops, without changing the color.
        let wanted = mix(
            |m| m.get_mut(MixerColor::Red).luminance = -100.0,
            [1.0, 0.0, 0.0],
        );
        assert_close(wanted, [0.3536, 0.0, 0.0]);
    }

    fn grade(change: impl FnOnce(&mut ColorGrading), color: Rgb) -> Rgb {
        let mut grading = ColorGrading::default();
        change(&mut grading);
        Grading::new(&grading).unwrap().apply(color)
    }

    #[test]
    fn test_teal_and_orange() {
        let change = |grading: &mut ColorGrading| {
            (grading.shadows.hue, grading.shadows.saturation) = (195.0, 60.0);
            (grading.highlights.hue, grading.highlights.saturation) = (55.0, 60.0);
        };
        let dark = grade(change, [0.2; 3]);
        assert!(dark[0] < 0.19 && dark[2] > 0.21, "{dark:?}");
        let bright = grade(change, [0.85; 3]);
        assert!(bright[0] > 0.87 && bright[2] < 0.8, "{bright:?}");
        assert_eq!(grade(change, [0.0; 3]), [0.0; 3]);
        for color in [dark, bright] {
            let before = if color == dark { 0.2 } else { 0.85 };
            assert!((wide_luminance(color) - before).abs() < 1e-3);
        }
    }

    #[test]
    fn test_black_and_white() {
        let grey_of = |settings: &BlackWhite, color: Rgb| {
            let result = Mixer::black_white(settings).unwrap().apply(color);
            let [low, high] = [f32::min, f32::max].map(|f| result.into_iter().reduce(f).unwrap());
            assert!(high - low < 1e-4, "{result:?} is not grey");
            result[0]
        };
        let mut settings = BlackWhite::default();
        assert_eq!(Mixer::black_white(&settings), None);
        settings.enabled = true;
        let (red, blue) = ([0.4, 0.05, 0.05], [0.05, 0.1, 0.5]);
        let before = [red, blue].map(|color| grey_of(&settings, color));
        assert!((grey_of(&settings, [0.3; 3]) - 0.3).abs() < 1e-3);
        settings.set_filter(3);
        let after = [red, blue].map(|color| grey_of(&settings, color));
        assert!(after[0] > 1.2 * before[0] && after[1] < 0.6 * before[1]);
        assert!((grey_of(&settings, [0.3; 3]) - 0.3).abs() < 1e-3);
    }

    #[test]
    fn test_grading_luminance_never_swaps_tones() {
        for blending in [0.0, 100.0] {
            for balance in [-100.0, 0.0, 100.0] {
                for case in 0..6 {
                    let change = |grading: &mut ColorGrading| {
                        (grading.blending, grading.balance) = (blending, balance);
                        let tone = match case % 3 {
                            0 => &mut grading.shadows,
                            1 => &mut grading.midtones,
                            _ => &mut grading.highlights,
                        };
                        tone.luminance = if case < 3 { 100.0 } else { -100.0 };
                    };
                    let tones: Vec<_> = (0..=100)
                        .map(|step| grade(change, [step as f32 / 100.0; 3])[0])
                        .collect();
                    assert!(tones.is_sorted(), "{blending} {balance} {case}");
                }
            }
        }
    }

    #[test]
    fn test_balance_moves_tones() {
        let grey_after = |balance: f32| {
            let change = |grading: &mut ColorGrading| {
                grading.highlights.luminance = 100.0;
                grading.balance = balance;
            };
            grade(change, [0.6; 3])[0]
        };
        assert!(grey_after(-100.0) < grey_after(0.0) && grey_after(0.0) < grey_after(100.0));
    }
}
