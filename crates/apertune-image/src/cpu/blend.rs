//! Blend modes, following the W3C Compositing specification (ADR-013).
//!
//! `below` is the backdrop and `above` the adjusted color (the "source").

use apertune_core::BlendMode;

use crate::color::{Rgb, decode, encode};

/// Blend two linear colors and return a linear color.
///
/// Every mode except Normal works on sRGB-encoded values clipped to 0-1.
pub fn blend(mode: BlendMode, below: Rgb, above: Rgb) -> Rgb {
    if mode == BlendMode::Normal {
        return above;
    }
    let to_encoded = |color: Rgb| color.map(|c| encode(c.clamp(0.0, 1.0)));
    blend_encoded(mode, to_encoded(below), to_encoded(above)).map(|c| decode(c.clamp(0.0, 1.0)))
}

fn blend_encoded(mode: BlendMode, below: Rgb, above: Rgb) -> Rgb {
    let each = |f: fn(f32, f32) -> f32| std::array::from_fn(|i| f(below[i], above[i]));
    match mode {
        BlendMode::Normal => above,
        BlendMode::Multiply => each(|b, a| b * a),
        BlendMode::Screen => each(screen),
        BlendMode::Overlay => each(|b, a| hard_light(a, b)),
        BlendMode::SoftLight => each(soft_light),
        BlendMode::HardLight => each(hard_light),
        BlendMode::Difference => each(|b, a| (b - a).abs()),
        BlendMode::Color => set_luminosity(above, luminosity(below)),
        BlendMode::Luminosity => set_luminosity(below, luminosity(above)),
        BlendMode::Hue => {
            set_luminosity(set_saturation(above, saturation(below)), luminosity(below))
        }
        BlendMode::Saturation => {
            set_luminosity(set_saturation(below, saturation(above)), luminosity(below))
        }
        BlendMode::LighterColor if luminosity(above) > luminosity(below) => above,
        BlendMode::DarkerColor if luminosity(above) < luminosity(below) => above,
        BlendMode::LighterColor | BlendMode::DarkerColor => below,
    }
}

fn screen(below: f32, above: f32) -> f32 {
    below + above - below * above
}

fn hard_light(below: f32, above: f32) -> f32 {
    if above <= 0.5 {
        below * 2.0 * above
    } else {
        screen(below, 2.0 * above - 1.0)
    }
}

fn soft_light(below: f32, above: f32) -> f32 {
    if above <= 0.5 {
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

fn set_luminosity(color: Rgb, target: f32) -> Rgb {
    let shift = target - luminosity(color);
    let color = color.map(|c| c + shift);

    // Pull out-of-range channels toward grey, keeping the luminosity.
    let (min, max) = min_max(color);
    if min < 0.0 {
        color.map(|c| target + (c - target) * target / (target - min))
    } else if max > 1.0 {
        color.map(|c| target + (c - target) * (1.0 - target) / (max - target))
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

    #[test]
    fn test_white_is_neutral_for_multiply() {
        assert_close(blend(BlendMode::Multiply, RED, [1.0; 3]), RED);
    }
}
