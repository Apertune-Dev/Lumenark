//! Numbers in rows, such as the brightness of a part of a photo.

#[derive(Clone)]
pub struct Plane {
    pub width: usize,
    pub height: usize,
    pub values: Vec<f32>,
}

impl Plane {
    pub fn new(width: usize, height: usize, value: impl Fn(usize, usize) -> f32) -> Self {
        let places = (0..height).flat_map(|y| (0..width).map(move |x| (x, y)));
        Self {
            width,
            height,
            values: places.map(|(x, y)| value(x, y)).collect(),
        }
    }

    pub fn at(&self, x: usize, y: usize) -> f32 {
        self.values[y * self.width + x]
    }

    pub fn with(&self, other: &Self, change: impl Fn(f32, f32) -> f32) -> Self {
        let pairs = self.values.iter().zip(&other.values);
        Self {
            values: pairs.map(|(a, b)| change(*a, *b)).collect(),
            ..*self
        }
    }

    /// Average with the pixels around, with weights of a normal distribution. Pixels outside count
    /// as 0.
    pub fn blurred(&self, deviation: f32) -> Self {
        let reach = (3.0 * deviation).ceil() as usize;
        let weights: Vec<_> = (0..=reach)
            .map(|at| (-0.5 * (at as f32 / deviation).powi(2)).exp())
            .collect();
        let total = weights[0] + 2.0 * weights[1..].iter().sum::<f32>();
        let average = |at: usize, end: usize, value: &dyn Fn(usize) -> f32| {
            let mut sum = weights[0] * value(at);
            for (distance, weight) in weights.iter().enumerate().skip(1) {
                if at >= distance {
                    sum += weight * value(at - distance);
                }
                if at + distance < end {
                    sum += weight * value(at + distance);
                }
            }
            sum / total
        };
        let (width, height) = (self.width, self.height);
        let across = Self::new(width, height, |x, y| average(x, width, &|x| self.at(x, y)));
        Self::new(width, height, |x, y| {
            average(y, height, &|y| across.at(x, y))
        })
    }
}
