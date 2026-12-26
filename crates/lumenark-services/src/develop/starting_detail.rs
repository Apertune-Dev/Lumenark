//! Sharpening and noise reduction that new RAW photos start with (ADR-033).

use std::sync::atomic::{AtomicBool, Ordering};

use lumenark_core::{NoiseReduction, Sharpening, StartingDetail};

/// The same for the whole process, because photos are added in many places.
static IS_USED: AtomicBool = AtomicBool::new(true);

/// ISO values with the noise reduction for them, for brightness and color. Values between are
/// interpolated.
const STEPS: [(f32, [f32; 2]); 7] = [
    (100.0, [0.0, 20.0]),
    (400.0, [0.0, 25.0]),
    (800.0, [5.0, 30.0]),
    (1600.0, [10.0, 35.0]),
    (3200.0, [14.0, 40.0]),
    (6400.0, [19.0, 46.0]),
    (25600.0, [28.0, 56.0]),
];

/// Choose whether new RAW photos start with sharpening and noise reduction.
pub fn use_starting_detail(is_used: bool) {
    IS_USED.store(is_used, Ordering::Relaxed);
}

/// What a new RAW photo starts with.
pub(crate) fn starting_detail(iso: Option<f32>) -> StartingDetail {
    if IS_USED.load(Ordering::Relaxed) {
        detail_for(iso)
    } else {
        StartingDetail::default()
    }
}

fn detail_for(iso: Option<f32>) -> StartingDetail {
    // Reducing too little noise is better than losing details.
    let iso = iso.unwrap_or(0.0);
    let mut luminance_and_color = STEPS[STEPS.len() - 1].1;
    if iso <= STEPS[0].0 {
        luminance_and_color = STEPS[0].1;
    }
    for [(low, from), (high, to)] in STEPS.array_windows() {
        if (*low..*high).contains(&iso) {
            // Noise depends on the stops.
            let share = (iso / low).log2() / (high / low).log2();
            luminance_and_color = [0, 1].map(|i| (from[i] + (to[i] - from[i]) * share).round());
        }
    }
    let [luminance, color] = luminance_and_color;
    StartingDetail {
        noise_reduction: NoiseReduction {
            luminance,
            color,
            ..NoiseReduction::default()
        },
        sharpening: Sharpening {
            amount: 40.0,
            ..Sharpening::default()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_noise_reduction_depends_on_the_iso_value() {
        let values = |iso| {
            let detail = detail_for(iso);
            assert!(!detail.sharpening.is_neutral());
            [
                detail.noise_reduction.luminance,
                detail.noise_reduction.color,
            ]
        };
        assert_eq!(values(None), [0.0, 20.0]);
        assert_eq!(values(Some(50.0)), [0.0, 20.0]);
        assert_eq!(values(Some(200.0)), [0.0, 23.0]);
        assert_eq!(values(Some(1600.0)), [10.0, 35.0]);
        assert_eq!(values(Some(102_400.0)), [28.0, 56.0]);
        let mut before = [0.0; 2];
        for iso in (50..60_000).step_by(50) {
            let values = values(Some(iso as f32));
            assert!((0..2).all(|i| values[i] >= before[i]), "{iso}");
            before = values;
        }
    }
}
