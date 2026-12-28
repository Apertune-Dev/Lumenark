//! Offline place names for photo locations.
//!
//! The name of the place where a photo was taken is resolved locally against
//! a dataset bundled with the application. The coordinates never leave the
//! machine. The dataset is from GeoNames (CC-BY-4.0) through the
//! `reverse_geocoder` crate; the attribution is in the About dialog.

use std::sync::OnceLock;

use lumenark_core::Position;
use reverse_geocoder::ReverseGeocoder;

/// The geocoder, loaded on first use and kept in memory.
static GEOCODER: OnceLock<ReverseGeocoder> = OnceLock::new();

/// Squared chord distance on the unit sphere beyond which a position counts
/// as too far from any city to name. About 500 km.
const MAX_DISTANCE: f64 = 0.01;

/// The name of the place at `position`, at city/region level (for example
/// "Helsinki, FI"). `None` if the position is too far from any known place,
/// such as in the middle of an ocean.
///
/// The lookup is local; no network request carries the coordinates.
pub fn place_name(position: Position) -> Option<String> {
    let geocoder = GEOCODER.get_or_init(ReverseGeocoder::new);
    let result = geocoder.search((position.latitude, position.longitude));
    if result.distance > MAX_DISTANCE {
        return None;
    }
    let record = result.record;
    // The region adds context when it is not the city itself, as with
    // city-states or when the admin area has another name.
    let region = (!record.admin1.is_empty() && record.admin1 != record.name)
        .then_some(record.admin1.as_str());
    let parts: Vec<&str> = [Some(record.name.as_str()), region, Some(record.cc.as_str())]
        .into_iter()
        .flatten()
        .collect();
    Some(parts.join(", "))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_known_places() {
        // Helsinki, Finland.
        let name = place_name(Position::new(60.1699, 24.9384).unwrap());
        assert!(name.is_some(), "Helsinki should be found");
        let name = name.unwrap();
        assert!(name.contains("Helsinki"), "{name}");

        // New York, USA.
        let name = place_name(Position::new(40.7128, -74.0060).unwrap());
        assert!(name.is_some(), "New York should be found");
        let name = name.unwrap();
        assert!(name.contains("New York"), "{name}");
    }

    #[test]
    fn test_ocean_has_no_name() {
        // Middle of the Pacific Ocean, far from any city.
        let name = place_name(Position::new(0.0, -150.0).unwrap());
        assert_eq!(name, None);
    }
}
