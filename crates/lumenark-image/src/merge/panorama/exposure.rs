//! Finds how much brighter each photo is than the others, and how much darker the lens makes the corners, from what
//! several photos show.

use super::camera::solve_symmetric;

/// The same place in two photos.
pub(super) struct Sample {
    pub photos: [usize; 2],
    /// The logarithm of the light in both.
    pub light: [f32; 2],
    /// The squared distance to the middle of each photo, in parts of its longest side.
    pub far: [f32; 2],
}

/// What must be taken away from the logarithm of the light, so that all photos fit.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Exposures {
    photos: Vec<f32>,
    /// By powers of the squared distance.
    corners: [f32; CORNERS],
}

const CORNERS: usize = 3;
/// The squared distance of a corner, about.
const FARTHEST: f32 = 0.36;
/// More would only make noise visible.
const DARKEST: f32 = -1.2;

impl Exposures {
    /// How much brighter the photo is at this distance from its middle than it should be.
    pub fn at(&self, photo: usize, far: f32) -> f32 {
        let far = (far / FARTHEST).min(1.2);
        let [a, b, c] = self.corners;
        let corner = far * (a + far * (b + far * c));
        self.photos[photo] + corner.clamp(DARKEST, 0.3)
    }

    /// Leave this photo as bright as it is, and fit the others to it.
    pub fn relative_to(mut self, photo: usize) -> Self {
        let reference = self.photos[photo];
        self.photos.iter_mut().for_each(|value| *value -= reference);
        self
    }

    /// `count` is the number of photos.
    pub fn find(count: usize, samples: &[Sample]) -> Self {
        /// Differences above this are movement or another view, and count little.
        const TOLERANCE: f64 = 0.04;
        let size = count + CORNERS;
        let mut found = vec![0.0_f64; size];
        for _ in 0..12 {
            let mut matrix = vec![0.0; size * size];
            let mut right = vec![0.0; size];
            for sample in samples {
                let far = sample.far.map(|far| f64::from(far / FARTHEST));
                let powers = |k: i32| far[0].powi(k) - far[1].powi(k);
                let row = [
                    (sample.photos[0], 1.0),
                    (sample.photos[1], -1.0),
                    (count, powers(1)),
                    (count + 1, powers(2)),
                    (count + 2, powers(3)),
                ];
                let real = f64::from(sample.light[0] - sample.light[1]);
                let expected: f64 = row
                    .iter()
                    .map(|(place, factor)| found[*place] * factor)
                    .sum();
                let wrong = (real - expected) / TOLERANCE;
                let weight = 1.0 / (1.0 + wrong * wrong);
                for (i, a) in row {
                    for (j, b) in row {
                        matrix[i * size + j] += weight * a * b;
                    }
                    right[i] += weight * a * real;
                }
            }
            // Without other knowledge, nothing is changed.
            let weight = samples.len() as f64 * 1e-4 + 1e-6;
            for i in 0..size {
                matrix[i * size + i] += weight;
            }
            let Some(solution) = solve_symmetric(matrix, right) else {
                break;
            };
            found = solution;
        }
        Self {
            photos: found[..count].iter().map(|value| *value as f32).collect(),
            corners: std::array::from_fn(|k| found[count + k] as f32),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_finds_exposures_and_dark_corners() {
        let real = Exposures {
            photos: vec![0.2, -0.3, 0.1],
            corners: [-0.3, -0.2, 0.0],
        };
        let mut samples = Vec::new();
        for photos in [[0, 1], [1, 2]] {
            for step in 0..200_u16 {
                let part = f32::from(step) / 200.0;
                let far = [0.02 + 0.3 * part, 0.3 - 0.25 * part * part];
                let scene = (f32::from(step) * 0.7).sin() - 3.0;
                let mut light = [0, 1].map(|k| scene + real.at(photos[k], far[k]));
                if step % 10 == 0 {
                    light[0] += 1.0;
                }
                samples.push(Sample { photos, light, far });
            }
        }
        let found = Exposures::find(3, &samples);
        for (photo, far) in [(0, 0.0), (1, 0.1), (2, 0.3)] {
            let (found, real) = (found.at(photo, far), real.at(photo, far));
            assert!((found - real).abs() < 0.02, "{found} {real}");
        }
        let relative = found.clone().relative_to(1);
        assert_eq!(relative.at(1, 0.0), 0.0);
        assert!((relative.at(0, 0.0) - 0.5).abs() < 0.02);
        assert_eq!(Exposures::find(2, &[]).at(1, 0.3), 0.0);
    }
}
