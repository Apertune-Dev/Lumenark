//! Where a photo was taken.

use serde::{Deserialize, Serialize};

/// A geographic position, in degrees. Positive latitudes are north, positive
/// longitudes are east.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Position {
    /// Latitude in degrees, from -90 (south) to 90 (north).
    pub latitude: f64,
    /// Longitude in degrees, from -180 (west) to 180 (east).
    pub longitude: f64,
}

impl Position {
    /// A position from latitude and longitude in degrees. `None` if either is
    /// out of range or if both are zero (cameras without a GPS signal write
    /// zeros).
    pub fn new(latitude: f64, longitude: f64) -> Option<Self> {
        let is_real = latitude.abs() <= 90.0
            && longitude.abs() <= 180.0
            && (latitude != 0.0 || longitude != 0.0);
        is_real.then_some(Self {
            latitude,
            longitude,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_position_validation() {
        assert!(Position::new(60.1699, 24.9384).is_some());
        assert!(Position::new(-33.8568, 151.2153).is_some());
        // Out of range.
        assert!(Position::new(91.0, 0.0).is_none());
        assert!(Position::new(0.0, 181.0).is_none());
        assert!(Position::new(-91.0, 0.0).is_none());
        assert!(Position::new(0.0, -181.0).is_none());
        // Cameras without a signal write zeros.
        assert!(Position::new(0.0, 0.0).is_none());
    }
}
