//! Blend modes, following the W3C Compositing specification (ADR-013).
//!
//! Light above white is kept, which the specification does not cover (ADR-019).
//! For colors up to white, the results are the same.
//!
//! `below` is the backdrop and `above` the adjusted color (the "source").

use lumenark_core::BlendMode;

use crate::color::{Rgb, SRGB_FROM_WIDE, WIDE_FROM_SRGB, decode, encode, multiply};

/// Blend two linear colors and return a linear color.
///
/// Every mode except Normal works on encoded values with the primaries of Rec. 2020.
pub fn blend(mode: BlendMode, below: Rgb, above: Rgb) -> Rgb {
    if mode == BlendMode::Normal {
        return above;
    }
    let to_encoded = |color| multiply(&WIDE_FROM_SRGB, color).map(|c| encode(c.max(0.0)));
    let blended = blend_encoded(mode, to_encoded(below), to_encoded(above));
    multiply(&SRGB_FROM_WIDE, blended.map(|c| decode(c.max(0.0))))
}

fn blend_encoded(mode: BlendMode, below: Rgb, above: Rgb) -> Rgb {
    let each = |f: fn(f32, f32) -> f32| std::array::from_fn(|i| f(below[i], above[i]));
    // The brightest result of modes that keep the luminosity.
    let limit = min_max(below).1.max(min_max(above).1).max(1.0);
    match mode {
        BlendMode::Normal => above,
        BlendMode::Multiply => each(|b, a| b * a),
        BlendMode::Screen => each(screen),
        BlendMode::Overlay => each(|b, a| hard_light(a, b)),
        BlendMode::SoftLight => each(soft_light),
        BlendMode::HardLight => each(hard_light),
        BlendMode::Difference => each(|b, a| (b - a).abs()),
        BlendMode::Color => set_luminosity(above, luminosity(below), limit),
        BlendMode::Luminosity => set_luminosity(below, luminosity(above), limit),
        BlendMode::Hue => {
            let color = set_saturation(above, saturation(below));
            set_luminosity(color, luminosity(below), limit)
        }
        BlendMode::Saturation => {
            let color = set_saturation(below, saturation(above));
            set_luminosity(color, luminosity(below), limit)
        }
        BlendMode::LighterColor if luminosity(above) > luminosity(below) => above,
        BlendMode::DarkerColor if luminosity(above) < luminosity(below) => above,
        BlendMode::LighterColor | BlendMode::DarkerColor => below,
    }
}

/// Above white, the brighter value. The formula would get darker again.
fn screen(below: f32, above: f32) -> f32 {
    if below.max(above) >= 1.0 {
        below.max(above)
    } else {
        below + above - below * above
    }
}

fn hard_light(below: f32, above: f32) -> f32 {
    if above <= 0.5 {
        below * 2.0 * above
    } else {
        // The same at white, but not steeper above it.
        screen(below, (2.0 * above - 1.0).min(above))
    }
}

fn soft_light(below: f32, above: f32) -> f32 {
    let above = above.min(1.0);
    if below >= 1.0 {
        // White does not change, and neither does brighter light.
        below
    } else if above <= 0.5 {
        below - (1.0 - 2.0 * above) * below * (1.0 - below)
    } else {
        let curve = if below <= 0.25 {
            ((16.0 * below - 12.0) * below + 4.0) * below
        } else {
            below.sqrt()
        };
        below + (2.0 * above - 1.0) * (curve - below)
    }
}

fn luminosity([r, g, b]: Rgb) -> f32 {
    0.3 * r + 0.59 * g + 0.11 * b
}

fn min_max([r, g, b]: Rgb) -> (f32, f32) {
    (r.min(g).min(b), r.max(g).max(b))
}

fn saturation(color: Rgb) -> f32 {
    let (min, max) = min_max(color);
    max - min
}

fn set_saturation(color: Rgb, target: f32) -> Rgb {
    let (min, max) = min_max(color);
    if max <= min {
        return [0.0; 3];
    }
    color.map(|c| (c - min) * target / (max - min))
}

fn set_luminosity(color: Rgb, target: f32, limit: f32) -> Rgb {
    let shift = target - luminosity(color);
    let color = color.map(|c| c + shift);

    // Pull out-of-range channels toward grey, keeping the luminosity.
    let (min, max) = min_max(color);
    if min < 0.0 {
        color.map(|c| target + (c - target) * target / (target - min))
    } else if max > limit {
        color.map(|c| target + (c - target) * (limit - target) / (max - target))
    } else {
        color
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RED: Rgb = [0.8, 0.2, 0.2];
    const BLUE: Rgb = [0.2, 0.2, 0.8];

    fn assert_close(actual: Rgb, expected: Rgb) {
        for (a, e) in actual.iter().zip(expected) {
            assert!((a - e).abs() < 1e-4, "{actual:?} is not {expected:?}");
        }
    }

    // Expected values are worked out by hand from the W3C formulas.

    #[test]
    fn test_channel_modes() {
        let check = |mode, expected| {
            assert_close(blend_encoded(mode, [0.4; 3], [0.7; 3]), [expected; 3]);
        };
        check(BlendMode::Normal, 0.7);
        check(BlendMode::Multiply, 0.28);
        check(BlendMode::Screen, 0.82);
        check(BlendMode::Overlay, 0.56);
        check(BlendMode::HardLight, 0.64);
        check(BlendMode::SoftLight, 0.492_982); // 0.4 + 0.4 * (sqrt(0.4) - 0.4)
        check(BlendMode::Difference, 0.3);
    }

    #[test]
    fn test_color_modes() {
        let check = |mode, expected| assert_close(blend_encoded(mode, RED, BLUE), expected);
        check(BlendMode::Color, [0.314, 0.314, 0.914]);
        check(BlendMode::Hue, [0.314, 0.314, 0.914]);
        check(BlendMode::Luminosity, [0.686, 0.086, 0.086]);
        check(BlendMode::Saturation, RED);
        check(BlendMode::LighterColor, RED);
        check(BlendMode::DarkerColor, BLUE);
    }

    #[test]
    fn test_out_of_range_colors_keep_luminosity() {
        for (below, above) in [([0.95; 3], RED), ([0.02; 3], RED)] {
            let result = blend_encoded(BlendMode::Color, below, above);
            assert!((luminosity(result) - luminosity(below)).abs() < 1e-4);
            assert!(result.iter().all(|c| (-1e-4..=1.0001).contains(c)));
        }
    }

    const MODES: [BlendMode; 12] = [
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::SoftLight,
        BlendMode::HardLight,
        BlendMode::Color,
        BlendMode::Luminosity,
        BlendMode::Hue,
        BlendMode::Saturation,
        BlendMode::Difference,
        BlendMode::LighterColor,
        BlendMode::DarkerColor,
    ];

    #[test]
    fn test_light_above_white_is_kept() {
        let bright = [3.0, 2.0, 1.5];
        for mode in MODES {
            // A layer without adjustments.
            let result = blend(mode, bright, bright);
            let highest = min_max(result).1;
            if mode == BlendMode::Difference {
                assert_eq!(result, [0.0; 3]);
            } else {
                assert!(highest > 2.9, "{mode:?}: {result:?}");
            }
        }
        for mode in [BlendMode::Screen, BlendMode::Overlay, BlendMode::Color] {
            let result = blend(mode, bright, [0.6; 3]);
            assert!(min_max(result).1 > 1.5, "{mode:?}: {result:?}");
        }
    }

    /// The transition to light above white must not be visible.
    #[test]
    fn test_no_jump_at_white() {
        let around = [0.9999, 1.0001];
        for mode in MODES {
            for other in [0.2, 0.7, 0.9999, 1.0001, 1.5] {
                let [low, high] = around.map(|v| blend_encoded(mode, [v, 0.5, 0.3], [other; 3]));
                assert!((low[0] - high[0]).abs() < 1e-3, "{mode:?} below, {other}");
                let [low, high] = around.map(|v| blend_encoded(mode, [other; 3], [v, 0.5, 0.3]));
                assert!((low[0] - high[0]).abs() < 1e-3, "{mode:?} above, {other}");
            }
        }
    }

    #[test]
    fn test_white_is_neutral_for_multiply() {
        assert_close(blend(BlendMode::Multiply, RED, [1.0; 3]), RED);
    }
}
