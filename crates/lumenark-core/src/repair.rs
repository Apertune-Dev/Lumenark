//! Repairs of small areas of a photo, and red eyes.

use std::ops::RangeInclusive;

use serde::{Deserialize, Serialize};

/// Changes an area, mostly by replacing it with another part of the same photo.
///
/// All positions are fractions of the original photo's size, before the lens is corrected.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Repair {
    pub kind: RepairKind,
    /// The path that was painted. A single point is a round spot.
    pub points: Vec<[f32; 2]>,
    /// As a fraction of the photo's width. See [`RADIUS_RANGE`](Self::RADIUS_RANGE).
    pub radius: f32,
    /// How much of the radius fades out, from 0 to 1.
    pub softness: f32,
    /// From the area to the part that replaces it. Unused if the [kind](RepairKind::has_source)
    /// needs no other part.
    pub offset: [f32; 2],
}

/// How the other part of the photo is used.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RepairKind {
    /// Use its structure, with the color and brightness around the repaired area.
    #[default]
    Heal,
    /// Copy it as it is.
    Clone,
    /// Use no other part, but make red pupils dark. Everything else in the area stays.
    RedEye,
}

impl RepairKind {
    /// Whether another part of the photo replaces the area.
    pub fn has_source(self) -> bool {
        self != Self::RedEye
    }
}

impl Repair {
    pub const RADIUS_RANGE: RangeInclusive<f32> = 0.001..=0.08;
    pub const DEFAULT_RADIUS: f32 = 0.01;
    pub const DEFAULT_SOFTNESS: f32 = 0.3;

    /// Move the repaired area, but not the part that replaces it.
    pub fn move_area(&mut self, by: [f32; 2]) {
        for point in &mut self.points {
            *point = [point[0] + by[0], point[1] + by[1]];
        }
        if self.kind.has_source() {
            self.offset = [self.offset[0] - by[0], self.offset[1] - by[1]];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_moving_the_area_keeps_the_source() {
        let mut repair = Repair {
            kind: RepairKind::Heal,
            points: vec![[0.25, 0.5], [0.5, 0.5]],
            radius: 0.01,
            softness: 0.0,
            offset: [0.125, 0.0],
        };
        repair.move_area([0.0625, -0.25]);
        assert_eq!(repair.points, [[0.3125, 0.25], [0.5625, 0.25]]);
        assert_eq!(repair.offset, [0.0625, 0.25]);

        repair.kind = RepairKind::RedEye;
        repair.offset = [0.0, 0.0];
        repair.move_area([0.0625, 0.0]);
        assert_eq!(repair.offset, [0.0, 0.0]);
    }
}
