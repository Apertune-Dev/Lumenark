//! Finds in which direction each photo was taken, and the focal length and distortion of the lens, so that
//! places that several photos show fit together as well as possible (bundle adjustment).

use crate::merge::align::product;

pub(super) type Matrix3 = [[f64; 3]; 3];
pub(super) type Vector = [f64; 3];

const NO_TURN: Matrix3 = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];

/// How the lens maps directions to positions. Positions are relative to the center of the photo, in parts of its longest side.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Lens {
    pub focal: f64,
    /// How much further out positions are, by the second and fourth power of their distance.
    pub distortion: [f64; 2],
}

impl Lens {
    pub fn new(focal: f64) -> Self {
        Self {
            focal,
            distortion: [0.0; 2],
        }
    }

    /// Where the photo shows a direction, which looks along the third number. `None` if it is behind the camera, or far
    /// outside of the photo.
    pub fn project(&self, [x, y, z]: Vector) -> Option<[f64; 2]> {
        if z < 1e-3 {
            return None;
        }
        let (x, y) = (x / z * self.focal, y / z * self.focal);
        let square = x * x + y * y;
        let [a, b] = self.distortion;
        // Further out, the formula would fold the picture back.
        if square > 2.0 || 1.0 + square * (3.0 * a + square * 5.0 * b) <= 0.0 {
            return None;
        }
        let factor = 1.0 + square * (a + square * b);
        Some([x * factor, y * factor])
    }

    /// The direction that a position shows.
    pub fn direction(&self, [x, y]: [f64; 2]) -> Vector {
        let [a, b] = self.distortion;
        let distance = x.hypot(y);
        let mut real = distance;
        for _ in 0..8 {
            let square = real * real;
            let wrong = real * (1.0 + square * (a + square * b)) - distance;
            let slope = 1.0 + square * (3.0 * a + square * 5.0 * b);
            real -= wrong / slope.max(0.2);
        }
        let factor = if distance > 0.0 { real / distance } else { 1.0 };
        normalized([x * factor / self.focal, y * factor / self.focal, 1.0])
    }
}

pub(super) fn dot(a: Vector, b: Vector) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(super) fn cross(a: Vector, b: Vector) -> Vector {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(super) fn normalized(vector: Vector) -> Vector {
    let size = dot(vector, vector).sqrt().max(1e-12);
    vector.map(|value| value / size)
}

pub(super) fn turned(matrix: &Matrix3, vector: Vector) -> Vector {
    matrix.map(|row| dot(row, vector))
}

/// For a rotation, this turns back.
pub(super) fn transposed(matrix: &Matrix3) -> Matrix3 {
    std::array::from_fn(|row| std::array::from_fn(|column| matrix[column][row]))
}

/// A turn around an axis, by its length.
fn turn([x, y, z]: Vector) -> Matrix3 {
    let angle = (x * x + y * y + z * z).sqrt();
    if angle < 1e-12 {
        return NO_TURN;
    }
    let (sin, cos) = angle.sin_cos();
    let (a, b) = (sin / angle, (1.0 - cos) / (angle * angle));
    let axis = [[0.0, -z, y], [z, 0.0, -x], [-y, x, 0.0]];
    let square = product(&axis, &axis);
    std::array::from_fn(|i| {
        std::array::from_fn(|j| NO_TURN[i][j] + a * axis[i][j] + b * square[i][j])
    })
}

/// The rotation that is most like this matrix. `None` if it is too different.
fn nearest_rotation(matrix: &Matrix3) -> Option<Matrix3> {
    let area = dot(matrix[0], cross(matrix[1], matrix[2]));
    if area <= 1e-9 || !area.is_finite() {
        return None;
    }
    let mut result = matrix.map(|row| row.map(|value| value / area.cbrt()));
    for _ in 0..20 {
        // The average with the inverse of the transposed matrix.
        let [a, b, c] = result;
        let area = dot(a, cross(b, c));
        let inverse = [cross(b, c), cross(c, a), cross(a, b)];
        result = std::array::from_fn(|i| {
            std::array::from_fn(|j| (result[i][j] + inverse[i][j] / area) / 2.0)
        });
    }
    result
        .iter()
        .flatten()
        .all(|value| value.is_finite())
        .then_some(result)
}

/// What two photos have in common.
pub(super) struct Link {
    /// The numbers of the photos.
    pub photos: [usize; 2],
    /// Moves positions of the first photo to the second.
    pub movement: Matrix3,
    /// Positions of the same place in both.
    pub pairs: Vec<[[f64; 2]; 2]>,
}

impl Link {
    /// How the camera turned, if the lens had this focal length. Also returns how much this does not look like a turn.
    fn turn(&self, focal: f64) -> Option<(Matrix3, f64)> {
        let mut matrix = self.movement;
        for i in 0..2 {
            matrix[i][2] /= focal;
            matrix[2][i] *= focal;
        }
        let rotation = nearest_rotation(&matrix)?;
        let area = dot(matrix[0], cross(matrix[1], matrix[2])).cbrt();
        let wrong: f64 = (0..9)
            .map(|k| (matrix[k / 3][k % 3] / area - rotation[k / 3][k % 3]).powi(2))
            .sum();
        Some((rotation, wrong.sqrt()))
    }
}

/// The focal length that fits best to how the photos moved, if the camera did not store it.
pub(super) fn guess_focal(links: &[Link]) -> f64 {
    let wrong = |focal: f64| -> f64 {
        links
            .iter()
            .map(|link| {
                // One bad link must not decide.
                let wrong = link.turn(focal).map_or(1.0, |(_, wrong)| wrong.min(1.0));
                wrong * link.pairs.len() as f64
            })
            .sum()
    };
    let tried = (0..80).map(|step| 0.35 * 1.045_f64.powi(step));
    tried
        .map(|focal| (wrong(focal), focal))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map_or(1.0, |(_, focal)| focal)
}

/// All photos of a panorama: the lens, and for each photo how directions of the world turn into those of the camera.
#[derive(Clone)]
pub(super) struct Cameras {
    pub lens: Lens,
    pub turns: Vec<Matrix3>,
}

impl Cameras {
    /// Start with the first photo of `order`, and add the others by their link to one that is there already.
    pub fn from_links(
        focal: f64,
        count: usize,
        order: &[(usize, Option<usize>)],
        links: &[Link],
    ) -> Option<Self> {
        let mut turns = vec![NO_TURN; count];
        for (photo, link) in order {
            let Some(link) = link.map(|link| &links[link]) else {
                continue;
            };
            let (rotation, _) = link.turn(focal)?;
            let [first, second] = link.photos;
            turns[*photo] = if *photo == second {
                product(&rotation, &turns[first])
            } else {
                product(&transposed(&rotation), &turns[second])
            };
        }
        Some(Self {
            lens: Lens::new(focal),
            turns,
        })
    }

    /// Where the second photo shows what is at `place` in the first.
    pub fn seen_from(&self, [first, second]: [usize; 2], place: [f64; 2]) -> Option<[f64; 2]> {
        let world = turned(&transposed(&self.turns[first]), self.lens.direction(place));
        self.lens.project(turned(&self.turns[second], world))
    }

    fn wrong(&self, photos: [usize; 2], [a, b]: [[f64; 2]; 2]) -> Option<[f64; 2]> {
        let found = self.seen_from(photos, a)?;
        Some([found[0] - b[0], found[1] - b[1]])
    }

    /// The median distance between the places that should be the same.
    pub fn typical_error<'a>(&self, links: impl Iterator<Item = &'a Link>) -> f64 {
        let mut distances: Vec<f64> = links
            .flat_map(|link| link.pairs.iter().map(|pair| (link.photos, *pair)))
            .map(|(photos, pair)| self.wrong(photos, pair).map_or(1.0, |[x, y]| x.hypot(y)))
            .collect();
        distances.sort_by(f64::total_cmp);
        distances.get(distances.len() / 2).copied().unwrap_or(1.0)
    }

    /// The same cameras after changing the numbers that describe them: the focal length, the distortion, and three
    /// numbers for the turn of each photo.
    fn changed(&self, step: &[f64]) -> Self {
        let [a, b] = self.lens.distortion;
        let turns = self.turns.iter().zip(step[LENS..].as_chunks::<3>().0);
        Self {
            lens: Lens {
                focal: self.lens.focal * step[0].exp(),
                distortion: [a + step[1], b + step[2]],
            },
            turns: turns
                .map(|(matrix, step)| product(&turn(*step), matrix))
                .collect(),
        }
    }

    /// Change everything a little until the links fit best (Levenberg and Marquardt). Distances below `tolerance` are noise,
    /// and those far above count little, because they are movement or a wrong pair. `focal` is what the
    /// camera says.
    pub fn improve(&mut self, links: &[Link], tolerance: f64, focal: Option<f64>) {
        let mut damping = 1e-3;
        let mut cost = self.cost(links, tolerance, focal);
        for _ in 0..60 {
            let (matrix, right) = self.equations(links, tolerance, focal);
            let mut is_better = false;
            for _ in 0..8 {
                let mut matrix = matrix.clone();
                let count = right.len();
                for i in 0..count {
                    matrix[i * count + i] *= 1.0 + damping;
                    matrix[i * count + i] += 1e-9;
                }
                let next = solve_symmetric(matrix, right.clone()).map(|step| self.changed(&step));
                let next_cost = next
                    .as_ref()
                    .map_or(f64::MAX, |next| next.cost(links, tolerance, focal));
                if let Some(next) = next.filter(|_| next_cost < cost) {
                    is_better = cost - next_cost > cost * 1e-7;
                    (*self, cost) = (next, next_cost);
                    damping = (damping * 0.2).max(1e-9);
                    break;
                }
                damping *= 6.0;
            }
            if !is_better {
                break;
            }
        }
    }

    /// What is expected of a lens: the focal length and the distortion, each divided by how much they usually differ.
    fn expectations(&self, focal: Option<f64>) -> [f64; LENS] {
        [
            focal.map_or(0.0, |focal| (self.lens.focal / focal).ln() / FOCAL_RANGE),
            self.lens.distortion[0] / DISTORTION_RANGE,
            self.lens.distortion[1] / DISTORTION_RANGE,
        ]
    }

    fn cost(&self, links: &[Link], tolerance: f64, focal: Option<f64>) -> f64 {
        let pairs: f64 = links
            .iter()
            .flat_map(|link| link.pairs.iter().map(|pair| (link.photos, *pair)))
            .map(|(photos, pair)| {
                let distance = self
                    .wrong(photos, pair)
                    .map_or(1e3, |[x, y]| x.hypot(y) / tolerance);
                // Cauchy: grows slowly for wrong pairs.
                (1.0 + distance * distance).ln()
            })
            .sum();
        let lens = self.expectations(focal).map(|value| value * value);
        pairs + lens.iter().sum::<f64>()
    }

    /// The linear equations for the best change, as a symmetric matrix and its right side.
    fn equations(
        &self,
        links: &[Link],
        tolerance: f64,
        focal: Option<f64>,
    ) -> (Vec<f64>, Vec<f64>) {
        const STEP: f64 = 1e-6;
        let count = LENS + 3 * self.turns.len();
        let mut matrix = vec![0.0; count * count];
        let mut right = vec![0.0; count];
        for link in links {
            let [a, b] = link.photos;
            // Everything that changes how these two photos fit.
            let places: [usize; LENS + 6] = std::array::from_fn(|k| match k {
                0..LENS => k,
                3..6 => LENS + 3 * a + k - 3,
                _ => LENS + 3 * b + k - 6,
            });
            let near = |photo: usize| self.turns[photo];
            let pair_only = Self {
                lens: self.lens,
                turns: vec![near(a), near(b)],
            };
            let changed: [Self; LENS + 6] = std::array::from_fn(|k| {
                let mut step = [0.0; LENS + 6];
                step[k] = STEP;
                pair_only.changed(&step)
            });
            for pair in &link.pairs {
                let Some(wrong) = pair_only.wrong([0, 1], *pair) else {
                    continue;
                };
                let slopes = changed
                    .each_ref()
                    .map(|changed| changed.wrong([0, 1], *pair));
                if slopes.iter().any(Option::is_none) {
                    continue;
                }
                let slopes = slopes.map(|other| {
                    let other = other.unwrap_or(wrong);
                    [0, 1].map(|i| (other[i] - wrong[i]) / STEP / tolerance)
                });
                let wrong = wrong.map(|value| value / tolerance);
                let weight = 1.0 / (1.0 + wrong[0] * wrong[0] + wrong[1] * wrong[1]);
                for (i, row) in places.iter().enumerate() {
                    for (j, column) in places.iter().enumerate() {
                        matrix[row * count + column] +=
                            weight * (slopes[i][0] * slopes[j][0] + slopes[i][1] * slopes[j][1]);
                    }
                    right[*row] -= weight * (slopes[i][0] * wrong[0] + slopes[i][1] * wrong[1]);
                }
            }
        }
        let ranges = [FOCAL_RANGE, DISTORTION_RANGE, DISTORTION_RANGE];
        for (i, (value, range)) in self.expectations(focal).into_iter().zip(ranges).enumerate() {
            if i > 0 || focal.is_some() {
                matrix[i * count + i] += 1.0 / (range * range);
                right[i] -= value / range;
            }
        }
        (matrix, right)
    }

    /// Turn the world so that the horizon is level, and the middle of all photos is in front.
    pub fn straighten(&mut self) {
        /// How much a camera is held level, compared to how much it is turned to its side.
        const LEVEL: f64 = 0.003;
        let axis = |turns: &[Matrix3], k: usize| {
            let axes = turns.iter().map(|matrix| matrix[k]);
            axes.fold([0.0; 3], |sum, axis| {
                std::array::from_fn(|i| sum[i] + axis[i])
            })
        };
        let count = self.turns.len() as f64;
        let mut front = axis(&self.turns, 2);
        if dot(front, front).sqrt() < 0.2 * count {
            // All around.
            front = self.turns[0][2];
        }
        let front = normalized(front);
        // People hold a camera level, so its sides are all in one plane. What is perpendicular to it points down.
        let mut sides = [[0.0; 3]; 3];
        for (side, weight) in self
            .turns
            .iter()
            .map(|matrix| (matrix[0], 1.0))
            .chain([(front, LEVEL * count)])
        {
            for i in 0..3 {
                for j in 0..3 {
                    sides[i][j] += weight * side[i] * side[j];
                }
            }
        }
        let mut down = smallest_axis(sides);
        if dot(down, axis(&self.turns, 1)) < 0.0 {
            down = down.map(|value| -value);
        }
        let along = dot(front, down);
        let front = normalized(std::array::from_fn(|i| front[i] - along * down[i]));
        let world = [cross(down, front), down, front];
        self.turn_world(&world);
    }

    /// Use other axes for the world. Each row of `axes` is one of them.
    pub fn turn_world(&mut self, axes: &Matrix3) {
        let back = transposed(axes);
        for matrix in &mut self.turns {
            *matrix = product(matrix, &back);
        }
    }
}

/// The numbers that describe the lens.
const LENS: usize = 3;
/// Cameras round the focal length, and it changes with the focus.
const FOCAL_RANGE: f64 = 0.03;
const DISTORTION_RANGE: f64 = 0.1;

/// The direction in which a symmetric matrix is smallest (Jacobi).
fn smallest_axis(mut matrix: Matrix3) -> Vector {
    let mut axes = NO_TURN;
    for _ in 0..30 {
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if matrix[p][q].abs() < 1e-15 {
                continue;
            }
            let angle = 0.5 * (2.0 * matrix[p][q]).atan2(matrix[q][q] - matrix[p][p]);
            let (sin, cos) = angle.sin_cos();
            let mut rotation = NO_TURN;
            (rotation[p][p], rotation[q][q]) = (cos, cos);
            (rotation[p][q], rotation[q][p]) = (sin, -sin);
            matrix = product(&transposed(&rotation), &product(&matrix, &rotation));
            axes = product(&axes, &rotation);
        }
    }
    let smallest = (0..3)
        .min_by(|a, b| matrix[*a][*a].total_cmp(&matrix[*b][*b]))
        .unwrap_or(0);
    normalized(axes.map(|row| row[smallest]))
}

/// Solve linear equations with a symmetric, positive matrix (Cholesky). `None` if it is not like that.
pub(super) fn solve_symmetric(mut matrix: Vec<f64>, mut right: Vec<f64>) -> Option<Vec<f64>> {
    let count = right.len();
    for i in 0..count {
        for j in 0..=i {
            let sum: f64 = (0..j)
                .map(|k| matrix[i * count + k] * matrix[j * count + k])
                .sum();
            let value = matrix[i * count + j] - sum;
            if i == j {
                if value <= 0.0 || !value.is_finite() {
                    return None;
                }
                matrix[i * count + i] = value.sqrt();
            } else {
                matrix[i * count + j] = value / matrix[j * count + j];
            }
        }
        let sum: f64 = (0..i).map(|k| matrix[i * count + k] * right[k]).sum();
        right[i] = (right[i] - sum) / matrix[i * count + i];
    }
    for i in (0..count).rev() {
        let sum: f64 = (i + 1..count)
            .map(|k| matrix[k * count + i] * right[k])
            .sum();
        right[i] = (right[i] - sum) / matrix[i * count + i];
    }
    Some(right)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LENS: Lens = Lens {
        focal: 0.8,
        distortion: [-0.08, 0.03],
    };

    fn assert_near(a: &[f64], b: &[f64], tolerance: f64) {
        let is_near = a.iter().zip(b).all(|(a, b)| (a - b).abs() < tolerance);
        assert!(is_near, "{a:?} {b:?}");
    }

    #[test]
    fn test_lens_goes_both_ways() {
        for place in [[0.0, 0.0], [0.2, -0.1], [-0.5, 0.33]] {
            let direction = LENS.direction(place);
            assert_near(&LENS.project(direction).unwrap(), &place, 1e-9);
        }
        assert_eq!(LENS.project([0.0, 0.0, -1.0]), None);
        assert_eq!(LENS.project([5.0, 0.0, 1.0]), None);
    }

    /// Photos in two rows, held a little crooked, with exact pairs and some wrong ones.
    fn links(turns: &[Matrix3]) -> Vec<Link> {
        let cameras = Cameras {
            lens: LENS,
            turns: turns.to_vec(),
        };
        let mut links = Vec::new();
        for a in 0..turns.len() {
            for b in a + 1..turns.len() {
                let mut pairs = Vec::new();
                for i in 0..20 {
                    for j in 0..14 {
                        let place = [f64::from(i) / 20.0 - 0.48, f64::from(j) / 20.0 - 0.32];
                        let seen = cameras.seen_from([a, b], place);
                        let seen = seen.filter(|[x, y]| x.abs() < 0.5 && y.abs() < 0.33);
                        pairs.extend(seen.map(|[x, y]| {
                            let wrong = if (i + j) % 9 == 0 { 0.02 } else { 0.0 };
                            [place, [x + wrong, y]]
                        }));
                    }
                }
                if pairs.len() > 20 {
                    // Nearly right, without the distortion.
                    let turn = product(&turns[b], &transposed(&turns[a]));
                    let mut movement = turn;
                    for i in 0..2 {
                        movement[i][2] *= LENS.focal;
                        movement[2][i] /= LENS.focal;
                    }
                    links.push(Link {
                        photos: [a, b],
                        movement,
                        pairs,
                    });
                }
            }
        }
        links
    }

    fn turns() -> Vec<Matrix3> {
        let places = [
            [0.0, 0.0, 0.0],
            [0.05, 0.5, 0.03],
            [-0.04, 1.0, -0.02],
            [0.5, 0.1, 0.02],
            [0.45, 0.6, -0.05],
        ];
        places.map(turn).to_vec()
    }

    #[test]
    fn test_finds_cameras() {
        let real = turns();
        let links = links(&real);
        let order = [(0, None), (1, Some(0))];
        let next = |photo: usize| {
            let link = links
                .iter()
                .position(|link| link.photos[1] == photo && (photo != 2 || link.photos[0] == 1));
            (photo, link)
        };
        let order: Vec<_> = order.into_iter().chain([2, 3, 4].map(next)).collect();
        let guessed = guess_focal(&links);
        assert!((guessed / LENS.focal - 1.0).abs() < 0.05, "{guessed}");
        let mut found = Cameras::from_links(guessed * 1.1, real.len(), &order, &links).unwrap();
        found.improve(&links, 0.0005, None);
        assert_near(&[found.lens.focal], &[LENS.focal], 1e-3);
        assert_near(&found.lens.distortion, &LENS.distortion, 3e-3);
        let to_first = transposed(&found.turns[0]);
        for (found, real) in found.turns.iter().zip(&real) {
            let found = product(found, &to_first);
            assert_near(found.as_flattened(), real.as_flattened(), 1e-3);
        }
        assert!(found.typical_error(links.iter()) < 1e-5);
    }

    #[test]
    fn test_levels_the_horizon() {
        // A camera that looks up a little, and is turned to the side.
        let up = turn([0.2, 0.0, 0.0]);
        let sides = [-0.6, -0.2, 0.2, 0.6].map(|angle| product(&up, &turn([0.0, angle, 0.0])));
        let crooked = turn([0.3, 0.4, 0.5]);
        let mut cameras = Cameras {
            lens: LENS,
            turns: sides.map(|matrix| product(&matrix, &crooked)).to_vec(),
        };
        cameras.straighten();
        for (found, real) in cameras.turns.iter().zip(&sides) {
            assert_near(found.as_flattened(), real.as_flattened(), 0.01);
        }

        // From bottom to top, only the sides of the camera say what is level.
        let rows = [-0.4, 0.0, 0.4].map(|angle| turn([angle, 0.0, 0.0]));
        cameras.turns = rows.map(|matrix| product(&matrix, &crooked)).to_vec();
        cameras.straighten();
        for (found, real) in cameras.turns.iter().zip(&rows) {
            assert_near(found.as_flattened(), real.as_flattened(), 1e-6);
        }
    }

    #[test]
    fn test_equations() {
        let solution = solve_symmetric(vec![4.0, 2.0, 2.0, 3.0], vec![2.0, 5.0]).unwrap();
        assert_near(&solution, &[-0.5, 2.0], 1e-12);
        assert_eq!(
            solve_symmetric(vec![1.0, 2.0, 2.0, 1.0], vec![1.0, 1.0]),
            None
        );
    }
}
