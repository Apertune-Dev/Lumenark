//! Finds the darkest color that a printer profile leads to, for black point compensation.
//!
//! Photos have real black, but a print on matte paper is dark grey at best. This follows the method
//! that Adobe published, and that LittleCMS uses as well.

use lumenark_core::RenderingIntent;
use moxcms::{ColorProfile, ProfileVersion};

use crate::color::Rgb;
use crate::printer_table::{
    ColorTable, channels, table_from_printer, table_to_printer, to_lab, to_xyz,
};
use crate::profile::inverse;

/// Black of all perceptual tables since version 4 of ICC profiles.
const PERCEPTUAL_BLACK: f32 = 0.003_473_1;

/// Steps from black to white.
const STEPS: usize = 256;

/// How bright black has to become, compared to white. 0 if there is nothing to compensate.
///
/// Perceptual tables of version 4 always expect a certain black, no matter what the user wants.
pub(crate) fn black_point(
    profile: &ColorProfile,
    to_printer: &ColorTable,
    intent: RenderingIntent,
    is_wanted: bool,
) -> f32 {
    let is_old = matches!(
        profile.version(),
        ProfileVersion::V2_0
            | ProfileVersion::V2_1
            | ProfileVersion::V2_2
            | ProfileVersion::V2_3
            | ProfileVersion::V2_4
            | ProfileVersion::Unknown
    );
    if intent == RenderingIntent::Perceptual && !is_old {
        return PERCEPTUAL_BLACK;
    }
    let Some(paper) = is_wanted.then(|| table_from_printer(profile)).flatten() else {
        return 0.0;
    };
    let lightness = darkest(profile, to_printer, &paper, intent).unwrap_or(0.0);
    to_xyz([lightness, 0.0, 0.0])[1]
}

/// The lightness (CIE L*) where shadows start to look different from each other.
fn darkest(
    profile: &ColorProfile,
    to_printer: &ColorTable,
    paper: &ColorTable,
    intent: RenderingIntent,
) -> Option<f32> {
    let printed = |table: &ColorTable, lightness: f32| -> f32 {
        let wanted: Rgb = to_xyz([lightness, 0.0, 0.0]);
        to_lab(paper.xyz(table.numbers(wanted)))[0]
    };
    let wanted: [f32; STEPS] = std::array::from_fn(|i| i as f32 * 100.0 / (STEPS - 1) as f32);
    let mut result = wanted.map(|lightness| printed(to_printer, lightness));
    // Never darker for lighter colors.
    for i in (0..STEPS - 1).rev() {
        result[i] = result[i].min(result[i + 1]);
    }
    let (black, white) = (result[0], result[STEPS - 1]);
    let range = white - black;
    if range <= 0.0 {
        return None;
    }
    let is_exact = |(wanted, result): (&f32, &f32)| {
        *wanted <= black + 0.2 * range || (wanted - result).abs() < 4.0
    };
    let is_colorimetric = intent == RenderingIntent::RelativeColorimetric;
    if is_colorimetric && wanted.iter().zip(&result).all(is_exact) {
        // Everything but the shadows is exact, so the darkest color is what counts.
        let darkest = if channels(profile) == Some(4) {
            // Not all inks together, because paper cannot hold that much.
            let (table, _) = table_to_printer(profile, RenderingIntent::Perceptual)?;
            printed(&ColorTable::to_printer(profile, table)?, 0.0)
        } else {
            to_lab(paper.xyz([0.0; 4]))[0]
        };
        return Some(darkest.clamp(0.0, 50.0));
    }
    // Otherwise, continue the curve of the shadows to where it would reach black.
    let shadows = if is_colorimetric {
        0.1..0.5
    } else {
        0.03..0.25
    };
    let points = wanted.iter().zip(&result).filter_map(|(wanted, result)| {
        let part = (result - black) / range;
        shadows
            .contains(&part)
            .then_some((f64::from(*wanted), f64::from(part)))
    });
    let start = parabola_start(&points.collect::<Vec<_>>())?;
    Some(start.clamp(0.0, 50.0) as f32)
}

/// Where the parabola through these points crosses zero on its way up.
fn parabola_start(points: &[(f64, f64)]) -> Option<f64> {
    if points.len() < 3 {
        return None;
    }
    // Least squares for `a * x² + b * x + c`.
    let sum = |power: i32| points.iter().map(|(x, _)| x.powi(power)).sum::<f64>();
    let sum_y = |power: i32| points.iter().map(|(x, y)| x.powi(power) * y).sum::<f64>();
    let matrix = inverse(&[
        [sum(4), sum(3), sum(2)],
        [sum(3), sum(2), sum(1)],
        [sum(2), sum(1), sum(0)],
    ])?;
    let right = [sum_y(2), sum_y(1), sum_y(0)];
    let [a, b, c] = matrix.map(|row| row.iter().zip(right).map(|(m, y)| m * y).sum::<f64>());
    if a.abs() < 1e-10 {
        return (b.abs() > 1e-10).then_some(-c / b);
    }
    let root = b * b - 4.0 * a * c;
    (root > 0.0).then(|| (-b + root.sqrt()) / (2.0 * a))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parabola_start() {
        let points = |f: fn(f64) -> f64| -> Vec<_> {
            (10..30).map(|x| (f64::from(x), f(f64::from(x)))).collect()
        };
        let start = parabola_start(&points(|x| (x - 7.0) * (x + 3.0) * 0.01)).unwrap();
        assert!((start - 7.0).abs() < 1e-6, "{start}");
        let start = parabola_start(&points(|x| (x - 5.0) * 0.1)).unwrap();
        assert!((start - 5.0).abs() < 1e-3, "{start}");
        assert_eq!(parabola_start(&points(|x| x * x + 1.0)), None);
        assert_eq!(parabola_start(&[(1.0, 1.0); 2]), None);
    }
}
