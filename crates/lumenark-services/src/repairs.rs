//! Repairs of small areas: dust, blemishes, and thin lines.
//!
//! Positions are fractions of the photo as it is shown, after the lens is corrected. The
//! graph stores where they are in the original, so that a repair stays on its blemish when
//! the lens correction changes. As for layers, the caller saves and updates previews.

use lumenark_core::{Repair, RepairKind};

use crate::error::ServiceError;
use crate::session::ImageSession;

/// The settings of a repair, apart from its place.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RepairSettings {
    pub kind: RepairKind,
    /// As a fraction of the photo's width.
    pub radius: f32,
    /// From 0 to 1.
    pub softness: f32,
}

impl Default for RepairSettings {
    fn default() -> Self {
        Self {
            kind: RepairKind::Heal,
            radius: Repair::DEFAULT_RADIUS,
            softness: Repair::DEFAULT_SOFTNESS,
        }
    }
}

impl RepairSettings {
    pub fn of(repair: &Repair) -> Self {
        Self {
            kind: repair.kind,
            radius: repair.radius,
            softness: repair.softness,
        }
    }

    fn limited(self) -> Self {
        let range = Repair::RADIUS_RANGE;
        Self {
            kind: self.kind,
            radius: self.radius.clamp(*range.start(), *range.end()),
            softness: self.softness.clamp(0.0, 1.0),
        }
    }
}

/// Where a repair is on the shown photo.
#[derive(Debug, Clone, PartialEq)]
pub struct RepairPlace {
    /// The path that was painted. A single point is a round spot.
    pub area: Vec<[f32; 2]>,
    /// The same path on the part that replaces it.
    pub source: Vec<[f32; 2]>,
}

/// Repair along a path, with the best fitting part of the photo nearby. Returns the index of
/// the repair.
pub fn add_repair(
    session: &mut ImageSession,
    path: &[[f32; 2]],
    settings: RepairSettings,
) -> Result<usize, ServiceError> {
    let settings = settings.limited();
    let points = path.iter().map(|point| {
        let point = session.to_original(*point);
        point.map(|value| value.clamp(0.0, 1.0))
    });
    let mut repair = Repair {
        kind: settings.kind,
        points: thinned(points, settings.radius, session.photo_size()),
        radius: settings.radius,
        softness: settings.softness,
        offset: [0.0, 0.0],
    };
    let repairs = &session.graph.repairs;
    let offset = session
        .photo
        .find_repair_offset(&repair, repairs, repairs.len(), None);
    repair.offset = offset.ok_or(ServiceError::NoRepairSource)?;
    session.graph.repairs.push(repair);
    Ok(session.graph.repairs.len() - 1)
}

/// Replace a repair's area with another part of the photo than now.
pub fn find_other_source(session: &mut ImageSession, index: usize) -> Result<(), ServiceError> {
    let repair = find(session, index)?.clone();
    let offset = session.photo.find_repair_offset(
        &repair,
        &session.graph.repairs,
        index,
        Some(repair.offset),
    );
    find(session, index)?.offset = offset.ok_or(ServiceError::NoRepairSource)?;
    Ok(())
}

pub fn set_repair_settings(
    session: &mut ImageSession,
    index: usize,
    settings: RepairSettings,
) -> Result<(), ServiceError> {
    let settings = settings.limited();
    let repair = find(session, index)?;
    repair.kind = settings.kind;
    repair.radius = settings.radius;
    repair.softness = settings.softness;
    Ok(())
}

/// Move the repaired area so that the middle of its path is at a position. What replaces it
/// stays the same.
pub fn move_repair(
    session: &mut ImageSession,
    index: usize,
    position: [f32; 2],
) -> Result<(), ServiceError> {
    let position = session.to_original(position);
    let repair = find(session, index)?;
    let by = movement(&repair.points, position);
    repair.move_area(by);
    Ok(())
}

/// Replace a repair's area with the part of the photo around a position.
pub fn move_repair_source(
    session: &mut ImageSession,
    index: usize,
    position: [f32; 2],
) -> Result<(), ServiceError> {
    let position = session.to_original(position);
    let repair = find(session, index)?;
    repair.offset = movement(&repair.points, position);
    Ok(())
}

pub fn remove_repair(session: &mut ImageSession, index: usize) -> Result<(), ServiceError> {
    find(session, index)?;
    session.graph.repairs.remove(index);
    Ok(())
}

pub fn clear_repairs(session: &mut ImageSession) {
    session.graph.repairs.clear();
}

/// Detect dust spots in the session's photo.
///
/// Returns the detected spots as fractions of the original photo size.
/// This is computationally intensive; call it on a background thread.
/// The photo is cheap to clone (Arc), so callers can move it to another
/// thread for detection.
///
/// `threshold` is the minimum brightness difference from the local median,
/// in linear light. Use 0.0 for the default (0.02).
pub fn detect_dust_spots(session: &ImageSession, threshold: f32) -> Vec<lumenark_image::DustSpot> {
    let threshold = if threshold <= 0.0 {
        lumenark_image::DEFAULT_DUST_THRESHOLD
    } else {
        threshold
    };
    lumenark_image::detect_dust(session.photo.source_image(), threshold)
}

/// Create heal repairs for previously detected dust spots.
///
/// `spots` are positions as fractions of the original photo size, as
/// returned by [`detect_dust_spots`]. Spots that fall outside the photo
/// after lens correction, or for which no clean source is found, are
/// skipped.
///
/// Returns the number of repairs created. Call [`ImageSession::finish_step`]
/// and save afterwards.
pub fn apply_dust_spots(session: &mut ImageSession, spots: &[lumenark_image::DustSpot]) -> usize {
    let mut created = 0;
    for spot in spots {
        let settings = RepairSettings {
            kind: RepairKind::Heal,
            radius: spot
                .radius
                .clamp(*Repair::RADIUS_RANGE.start(), *Repair::RADIUS_RANGE.end()),
            softness: Repair::DEFAULT_SOFTNESS,
        };
        // DustSpot positions are fractions of the original; add_repair
        // expects fractions of the shown (lens-corrected) photo.
        let shown = session
            .photo
            .corrected_position(spot.center, &session.graph.lens);
        if !(0.0..=1.0).contains(&shown[0]) || !(0.0..=1.0).contains(&shown[1]) {
            continue;
        }
        // Skip spots where no clean source is found, rather than failing all.
        if add_repair(session, &[shown], settings).is_ok() {
            created += 1;
        }
    }
    created
}

/// The index of the point in the middle of a path, which stands for the whole path.
pub fn middle_of(path: &[[f32; 2]]) -> usize {
    path.len().saturating_sub(1) / 2
}

impl ImageSession {
    /// Where all repairs are, in their order.
    pub fn repair_places(&self) -> Vec<RepairPlace> {
        let shown = |[x, y]: [f32; 2], offset: [f32; 2]| {
            let position = [x + offset[0], y + offset[1]];
            self.photo.corrected_position(position, &self.graph.lens)
        };
        let place = |repair: &Repair| {
            let points = repair.points.iter();
            RepairPlace {
                area: points.clone().map(|p| shown(*p, [0.0, 0.0])).collect(),
                source: points.map(|p| shown(*p, repair.offset)).collect(),
            }
        };
        self.graph.repairs.iter().map(place).collect()
    }

    fn to_original(&self, position: [f32; 2]) -> [f32; 2] {
        self.photo.original_position(position, &self.graph.lens)
    }
}

fn find(session: &mut ImageSession, index: usize) -> Result<&mut Repair, ServiceError> {
    let repair = session.graph.repairs.get_mut(index);
    repair.ok_or(ServiceError::RepairNotFound)
}

/// How to move a path so that its middle is at a position, without leaving the photo.
fn movement(points: &[[f32; 2]], position: [f32; 2]) -> [f32; 2] {
    let Some(middle) = points.get(middle_of(points)) else {
        return [0.0, 0.0];
    };
    [0, 1].map(|axis| {
        let values = points.iter().map(|point| point[axis]);
        let low = values.clone().fold(f32::MAX, f32::min);
        let high = values.fold(f32::MIN, f32::max);
        (position[axis] - middle[axis]).min(1.0 - high).max(-low)
    })
}

/// Leave out points that make no visible difference, because each one costs time.
fn thinned(
    points: impl Iterator<Item = [f32; 2]>,
    radius: f32,
    [width, height]: [u32; 2],
) -> Vec<[f32; 2]> {
    /// Smallest distance between points, as a fraction of the radius.
    const MIN_DISTANCE: f32 = 0.4;

    let ratio = height as f32 / width as f32;
    let mut result: Vec<[f32; 2]> = Vec::new();
    let mut last = None;
    for point in points {
        last = Some(point);
        let is_near = result.last().is_some_and(|previous| {
            let [across, down] = [0, 1].map(|axis| point[axis] - previous[axis]);
            across.hypot(down * ratio) < MIN_DISTANCE * radius
        });
        if !is_near {
            result.push(point);
        }
    }
    // Lines end where the user ended them. A click with a trembling hand is still a spot.
    if let (Some(last), true) = (last, result.len() > 1)
        && result.last() != Some(&last)
    {
        result.push(last);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_thinned_paths_keep_their_ends() {
        let thin = |points: &[[f32; 2]]| thinned(points.iter().copied(), 0.1, [200, 100]);
        assert_eq!(thin(&[[0.5, 0.5], [0.501, 0.5]]), [[0.5, 0.5]]);
        let line = [[0.1, 0.5], [0.11, 0.5], [0.2, 0.5], [0.21, 0.5]];
        assert_eq!(thin(&line), [[0.1, 0.5], [0.2, 0.5], [0.21, 0.5]]);
        // Down, the photo has only half as many pixels.
        assert_eq!(thin(&[[0.5, 0.5], [0.5, 0.57]]).len(), 1);
    }

    #[test]
    fn test_paths_stay_on_the_photo() {
        let path = [[0.25, 0.5], [0.5, 0.5], [0.75, 0.5]];
        assert_eq!(movement(&path, [0.5, 0.25]), [0.0, -0.25]);
        assert_eq!(movement(&path, [3.0, -1.0]), [0.25, -0.5]);
    }
}
