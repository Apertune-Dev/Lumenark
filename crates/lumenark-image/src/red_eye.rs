//! Removes the red reflection of a flash in eyes (ADR-052).

use crate::color::{Rgb, decode, encode};

/// How likely a color is that of a red pupil, from 0 to 1. Skin, most brown eyes, and reflections
/// of lamps are not. The color has linear light.
pub fn red_eye_share(color: Rgb) -> f32 {
    /// How much of the red has to be missing in green and blue. Skin has up to 0.35.
    const MISSING: [f32; 2] = [0.36, 0.52];
    /// The same difference in encoded values. Smaller ones are dark or noise.
    const DIFFERENCE: [f32; 2] = [0.1, 0.2];
    /// Where the hue is between red (0) and yellow or magenta (1). Brown is above.
    const HUE: [f32; 2] = [0.35, 0.55];

    let [red, green, blue] = color.map(|value| encode(value.max(0.0)));
    let difference = red - green.max(blue);
    if difference <= 0.0 {
        return 0.0;
    }
    let hue = (green - blue).abs() / (red - green.min(blue));
    smooth_step(MISSING, difference / red)
        * smooth_step(DIFFERENCE, difference)
        * (1.0 - smooth_step(HUE, hue))
}

/// The color of a pupil without the reflection. Changes nothing if it is not red.
pub(crate) fn without_red(color: Rgb) -> Rgb {
    /// Pupils are nearly black. Green and blue have a part of the flash as well.
    const DARKER: f32 = 0.7;

    let share = red_eye_share(color);
    let [_, green, blue] = color.map(|value| encode(value.max(0.0)));
    let pupil = decode(DARKER * (green + blue) / 2.0);
    color.map(|value| value + (pupil - value) * share)
}

fn smooth_step([from, to]: [f32; 2], value: f32) -> f32 {
    let part = ((value - from) / (to - from)).clamp(0.0, 1.0);
    part * part * (3.0 - 2.0 * part)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn linear(color: [u8; 3]) -> Rgb {
        color.map(|value| decode(f32::from(value) / 255.0))
    }

    #[test]
    fn test_only_red_pupils_change() {
        for red in [[200, 40, 45], [150, 30, 20], [240, 90, 100]] {
            assert_eq!(red_eye_share(linear(red)), 1.0, "{red:?}");
            let [r, g, b] = without_red(linear(red));
            assert!((r - g).abs() < 1e-5 && (g - b).abs() < 1e-5);
            assert!(r < linear(red)[1].max(linear(red)[2]));
        }
        // Light and dark skin, a brown and a blue eye, a reflection, and black.
        for other in [
            [230, 175, 150],
            [120, 80, 62],
            [110, 75, 50],
            [90, 120, 160],
            [255, 250, 250],
            [0, 0, 0],
            [20, 5, 5],
        ] {
            assert_eq!(without_red(linear(other)), linear(other), "{other:?}");
        }
    }
}
