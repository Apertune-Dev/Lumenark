//! The looks that come with the app.

use crate::adjustments::{Adjustments, ToneCurve};
use crate::color_grade::{MixerColor, ToneTint};
use crate::look::{CreativeLook, LookStyle};

/// What looks have in common, for finding them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LookGroup {
    Color,
    Film,
    Cinema,
    BlackWhite,
}

impl LookGroup {
    pub const ALL: [Self; 4] = [Self::Color, Self::Film, Self::Cinema, Self::BlackWhite];

    pub fn name(self) -> &'static str {
        match self {
            Self::Color => "Color",
            Self::Film => "Film",
            Self::Cinema => "Cinema",
            Self::BlackWhite => "B&W",
        }
    }

    /// All looks of this group.
    pub fn looks(self) -> Vec<CreativeLook> {
        let looks: &[Entry] = match self {
            Self::Color => &COLOR,
            Self::Film => &FILM,
            Self::Cinema => &CINEMA,
            Self::BlackWhite => &BLACK_WHITE,
        };
        let look = |(name, set): &Entry| {
            let mut adjustments = Adjustments::default();
            set(&mut adjustments);
            CreativeLook::new(name, LookStyle::Adjustments(Box::new(adjustments)))
        };
        looks.iter().map(look).collect()
    }
}

type Entry = (&'static str, fn(&mut Adjustments));

const COLOR: [Entry; 6] = [
    ("Vivid", |a| {
        a.light.contrast = 14.0;
        a.color.vibrance = 35.0;
        a.color.saturation = 8.0;
        mix(a, MixerColor::Blue, [0.0, 10.0, -8.0]);
    }),
    ("Rich earth", |a| {
        a.light.contrast = 12.0;
        a.white_balance.temperature = 6.0;
        mix(a, MixerColor::Orange, [-6.0, 14.0, -8.0]);
        mix(a, MixerColor::Yellow, [-15.0, 6.0, -8.0]);
        mix(a, MixerColor::Green, [-18.0, -22.0, -14.0]);
        mix(a, MixerColor::Blue, [-8.0, -18.0, -6.0]);
    }),
    ("Warm glow", |a| {
        a.white_balance.temperature = 14.0;
        a.light.shadows = 14.0;
        a.light.contrast = -6.0;
        a.color.vibrance = 10.0;
        a.grading.highlights = tint(75.0, 22.0);
        a.grading.shadows = tint(45.0, 10.0);
    }),
    ("Cool morning", |a| {
        a.white_balance.temperature = -12.0;
        a.light.brightness = 6.0;
        a.color.vibrance = -8.0;
        a.grading.shadows = tint(245.0, 18.0);
        a.grading.highlights = tint(95.0, 8.0);
    }),
    ("Pastel", |a| {
        a.light.contrast = -18.0;
        a.light.brightness = 14.0;
        a.color.vibrance = 10.0;
        a.color.saturation = -18.0;
        a.curves.rgb = curve(&[[0.0, 0.07], [0.5, 0.55], [1.0, 0.98]]);
    }),
    ("Muted", |a| {
        a.color.saturation = -32.0;
        a.light.contrast = 8.0;
        a.curves.rgb = curve(&[[0.0, 0.04], [0.25, 0.23], [0.75, 0.76], [1.0, 0.97]]);
        a.grading.shadows = tint(220.0, 8.0);
    }),
];

const FILM: [Entry; 8] = [
    ("Portrait negative", |a| {
        a.curves.rgb = curve(&[[0.0, 0.04], [0.25, 0.26], [0.7, 0.75], [1.0, 0.98]]);
        a.white_balance.temperature = 4.0;
        a.color.saturation = -10.0;
        mix(a, MixerColor::Orange, [3.0, -4.0, 10.0]);
        mix(a, MixerColor::Green, [12.0, -24.0, 4.0]);
        mix(a, MixerColor::Blue, [-10.0, -14.0, 6.0]);
        a.grading.highlights = tint(80.0, 10.0);
        grain(a, 12.0, 20.0);
    }),
    ("Golden negative", |a| {
        a.curves.rgb = curve(&[[0.0, 0.03], [0.25, 0.23], [0.7, 0.75], [1.0, 1.0]]);
        a.white_balance.temperature = 10.0;
        a.color.vibrance = 12.0;
        mix(a, MixerColor::Yellow, [-12.0, 14.0, 4.0]);
        mix(a, MixerColor::Green, [-14.0, -8.0, 0.0]);
        mix(a, MixerColor::Red, [6.0, 8.0, 0.0]);
        a.grading.shadows = tint(150.0, 8.0);
        grain(a, 20.0, 30.0);
    }),
    ("Cool negative", |a| {
        a.curves.rgb = curve(&[[0.0, 0.04], [0.25, 0.25], [0.75, 0.78], [1.0, 0.99]]);
        a.white_balance.temperature = -5.0;
        a.white_balance.tint = -5.0;
        mix(a, MixerColor::Green, [16.0, 6.0, -4.0]);
        mix(a, MixerColor::Red, [-4.0, 8.0, 0.0]);
        a.grading.shadows = tint(175.0, 16.0);
        a.grading.highlights = tint(350.0, 6.0);
        grain(a, 18.0, 25.0);
    }),
    ("Vivid slide", |a| {
        a.curves.rgb = curve(&[[0.0, 0.0], [0.25, 0.18], [0.7, 0.77], [1.0, 1.0]]);
        a.color.vibrance = 22.0;
        a.color.saturation = 14.0;
        mix(a, MixerColor::Green, [6.0, 14.0, -10.0]);
        mix(a, MixerColor::Blue, [6.0, 14.0, -14.0]);
        mix(a, MixerColor::Red, [0.0, 10.0, -4.0]);
        grain(a, 6.0, 12.0);
    }),
    ("Classic slide", |a| {
        a.curves.rgb = curve(&[[0.0, 0.0], [0.25, 0.2], [0.7, 0.74], [1.0, 0.98]]);
        a.white_balance.temperature = 5.0;
        mix(a, MixerColor::Red, [4.0, 18.0, -6.0]);
        mix(a, MixerColor::Yellow, [-6.0, 10.0, 0.0]);
        mix(a, MixerColor::Green, [-8.0, -12.0, -10.0]);
        mix(a, MixerColor::Blue, [-6.0, 4.0, -14.0]);
        a.grading.shadows = tint(265.0, 6.0);
        grain(a, 10.0, 18.0);
    }),
    ("Faded print", |a| {
        a.curves.rgb = curve(&[[0.0, 0.13], [0.3, 0.33], [0.75, 0.74], [1.0, 0.93]]);
        a.color.saturation = -22.0;
        a.white_balance.temperature = 8.0;
        a.grading.shadows = tint(210.0, 14.0);
        a.grading.highlights = tint(85.0, 18.0);
        grain(a, 16.0, 28.0);
    }),
    ("Instant photo", |a| {
        a.curves.rgb = curve(&[[0.0, 0.09], [0.3, 0.33], [0.7, 0.77], [1.0, 0.95]]);
        a.curves.blue = curve(&[[0.0, 0.08], [0.5, 0.49], [1.0, 0.88]]);
        a.color.saturation = -14.0;
        a.grading.midtones = tint(165.0, 6.0);
        a.vignette.amount = -22.0;
        grain(a, 14.0, 35.0);
    }),
    ("Cross process", |a| {
        a.curves.red = curve(&[[0.0, 0.0], [0.25, 0.17], [0.7, 0.8], [1.0, 1.0]]);
        a.curves.green = curve(&[[0.0, 0.0], [0.3, 0.29], [0.7, 0.77], [1.0, 0.98]]);
        a.curves.blue = curve(&[[0.0, 0.14], [0.5, 0.5], [1.0, 0.82]]);
        a.color.saturation = 10.0;
        grain(a, 18.0, 25.0);
    }),
];

const CINEMA: [Entry; 5] = [
    ("Teal and orange", |a| {
        a.light.contrast = 10.0;
        mix(a, MixerColor::Orange, [0.0, 12.0, 4.0]);
        mix(a, MixerColor::Green, [22.0, -28.0, -8.0]);
        mix(a, MixerColor::Blue, [-32.0, -8.0, -4.0]);
        a.grading.shadows = tint(205.0, 32.0);
        a.grading.highlights = tint(62.0, 24.0);
    }),
    ("Bleach bypass", |a| {
        a.color.saturation = -58.0;
        a.curves.rgb = curve(&[[0.0, 0.0], [0.25, 0.16], [0.7, 0.8], [1.0, 1.0]]);
        a.grading.shadows = tint(225.0, 8.0);
        grain(a, 14.0, 22.0);
    }),
    ("Night city", |a| {
        a.white_balance.temperature = -14.0;
        a.light.contrast = 10.0;
        a.color.vibrance = 14.0;
        a.grading.shadows = tint(275.0, 30.0);
        a.grading.highlights = tint(200.0, 14.0);
        a.vignette.amount = -14.0;
    }),
    ("Desert heat", |a| {
        a.white_balance.temperature = 18.0;
        a.light.contrast = 8.0;
        a.color.saturation = -10.0;
        mix(a, MixerColor::Blue, [-26.0, -20.0, 0.0]);
        mix(a, MixerColor::Green, [-30.0, -30.0, 0.0]);
        a.grading.highlights = tint(80.0, 20.0);
        a.grading.shadows = tint(40.0, 14.0);
    }),
    ("Soft drama", |a| {
        a.curves.rgb = curve(&[[0.0, 0.05], [0.25, 0.21], [0.7, 0.7], [1.0, 0.94]]);
        a.color.saturation = -20.0;
        a.grading.shadows = tint(235.0, 18.0);
        a.grading.highlights = tint(70.0, 12.0);
        a.vignette.amount = -18.0;
    }),
];

const BLACK_WHITE: [Entry; 10] = [
    ("Neutral gray", |a| black_white(a, 0)),
    ("Classic silver", |a| {
        black_white(a, 1);
        a.curves.rgb = curve(&[[0.0, 0.01], [0.25, 0.21], [0.7, 0.75], [1.0, 0.99]]);
        grain(a, 22.0, 26.0);
    }),
    ("High contrast", |a| {
        black_white(a, 2);
        a.curves.rgb = curve(&[[0.0, 0.0], [0.25, 0.13], [0.65, 0.76], [1.0, 1.0]]);
        grain(a, 16.0, 24.0);
    }),
    ("Soft gray", |a| {
        black_white(a, 1);
        a.curves.rgb = curve(&[[0.0, 0.09], [0.3, 0.35], [0.75, 0.77], [1.0, 0.96]]);
        grain(a, 8.0, 18.0);
    }),
    ("Dark sky", |a| {
        black_white(a, 3);
        a.light.contrast = 14.0;
        grain(a, 14.0, 22.0);
    }),
    ("Green filter", |a| {
        black_white(a, 4);
        a.light.contrast = 8.0;
        grain(a, 12.0, 20.0);
    }),
    ("Fast grainy film", |a| {
        black_white(a, 0);
        a.curves.rgb = curve(&[[0.0, 0.03], [0.25, 0.19], [0.65, 0.73], [1.0, 1.0]]);
        grain(a, 62.0, 46.0);
        a.vignette.amount = -10.0;
    }),
    ("Infrared", |a| {
        a.black_white.enabled = true;
        *a.black_white.get_mut(MixerColor::Yellow) = 60.0;
        *a.black_white.get_mut(MixerColor::Green) = 90.0;
        *a.black_white.get_mut(MixerColor::Aqua) = -40.0;
        *a.black_white.get_mut(MixerColor::Blue) = -90.0;
        *a.black_white.get_mut(MixerColor::Red) = 20.0;
        a.light.contrast = 16.0;
        grain(a, 28.0, 30.0);
    }),
    ("Sepia", |a| {
        black_white(a, 1);
        a.curves.rgb = curve(&[[0.0, 0.05], [0.25, 0.25], [0.75, 0.77], [1.0, 0.97]]);
        a.grading.shadows = tint(55.0, 34.0);
        a.grading.midtones = tint(70.0, 30.0);
        a.grading.highlights = tint(85.0, 20.0);
        grain(a, 14.0, 26.0);
    }),
    ("Blue print", |a| {
        black_white(a, 0);
        a.curves.rgb = curve(&[[0.0, 0.05], [0.25, 0.24], [0.75, 0.78], [1.0, 0.98]]);
        a.grading.shadows = tint(255.0, 65.0);
        a.grading.midtones = tint(245.0, 50.0);
        a.grading.highlights = tint(225.0, 15.0);
    }),
];

/// `values` are hue, saturation, and luminance.
fn mix(adjustments: &mut Adjustments, color: MixerColor, values: [f32; 3]) {
    let change = adjustments.mixer.get_mut(color);
    [change.hue, change.saturation, change.luminance] = values;
}

fn tint(hue: f32, saturation: f32) -> ToneTint {
    ToneTint {
        hue,
        saturation,
        luminance: 0.0,
    }
}

fn grain(adjustments: &mut Adjustments, amount: f32, size: f32) {
    adjustments.grain.amount = amount;
    adjustments.grain.size = size;
}

/// See [`BlackWhite::FILTERS`](crate::BlackWhite::FILTERS).
fn black_white(adjustments: &mut Adjustments, filter: usize) {
    adjustments.black_white.enabled = true;
    adjustments.black_white.set_filter(filter);
}

/// The first and last point must be at 0 and 1.
fn curve(points: &[[f32; 2]]) -> ToneCurve {
    let mut curve = ToneCurve::default();
    let last = points.len() - 1;
    curve.move_point(0, points[0]);
    curve.move_point(1, points[last]);
    for point in &points[1..last] {
        curve.add(*point);
    }
    curve
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_looks_are_different_and_do_something() {
        let looks: Vec<_> = LookGroup::ALL
            .iter()
            .flat_map(|group| group.looks())
            .collect();
        for (index, look) in looks.iter().enumerate() {
            let LookStyle::Adjustments(adjustments) = &look.style else {
                panic!("{} needs a file", look.name);
            };
            assert_ne!(**adjustments, Adjustments::default(), "{}", look.name);
            // These would make rendering slow.
            assert!(adjustments.noise_reduction.is_neutral());
            assert!(adjustments.sharpening.is_neutral());
            for other in &looks[..index] {
                assert_ne!(look.name, other.name);
                assert_ne!(look.style, other.style, "{} and {}", look.name, other.name);
            }
        }
    }

    #[test]
    fn test_black_and_white_looks_have_no_color() {
        for look in LookGroup::BlackWhite.looks() {
            let LookStyle::Adjustments(adjustments) = &look.style else {
                panic!("{} needs a file", look.name);
            };
            assert!(adjustments.black_white.enabled, "{}", look.name);
        }
    }

    #[test]
    fn test_curves_have_all_points() {
        let points = [[0.0, 0.1], [0.3, 0.4], [0.6, 0.65], [1.0, 0.9]];
        assert_eq!(curve(&points).points(), points);
    }
}
