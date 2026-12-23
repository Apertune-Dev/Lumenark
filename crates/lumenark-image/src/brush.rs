//! Brush strokes, split into short pieces that a renderer can skip.
//!
//! The strength of a stroke depends on the distance to its path, which must be
//! found for every pixel. Pieces with known bounds keep that fast for long strokes.

use lumenark_core::{BrushStroke, Mask, MaskShape};

/// Path segments in one piece.
const SEGMENTS_PER_PIECE: usize = 16;

/// Part of a stroke. Positions are fractions of the image.
#[derive(Debug, Clone, PartialEq)]
pub struct Piece {
    /// At least one point. The last one is also the first of the next piece.
    pub points: Vec<[f32; 2]>,
    /// Smallest and largest position of the points.
    pub bounds: [[f32; 2]; 2],
    /// Fraction of the image width.
    pub radius: f32,
    /// Part of the radius with full strength.
    pub hardness: f32,
    pub strength: f32,
    pub erase: bool,
    /// Whether the stroke is complete after this piece.
    pub ends_stroke: bool,
}

/// The pieces of every brush in a mask, one list per mask component. Lists of
/// other components are empty.
pub fn pieces(mask: &Mask) -> Vec<Vec<Piece>> {
    mask.components
        .iter()
        .map(|component| match &component.shape {
            MaskShape::Brush { strokes } => strokes.iter().flat_map(split).collect(),
            _ => Vec::new(),
        })
        .collect()
}

fn split(stroke: &BrushStroke) -> Vec<Piece> {
    let last = stroke.points.len().saturating_sub(1);
    let starts = (0..last.max(1)).step_by(SEGMENTS_PER_PIECE);
    starts
        .filter_map(|start| {
            let end = (start + SEGMENTS_PER_PIECE).min(last);
            let points = stroke.points.get(start..=end)?.to_vec();
            let bounds = [f32::min as fn(f32, f32) -> f32, f32::max].map(|pick| {
                let pick_both = |a: [f32; 2], b: &[f32; 2]| [pick(a[0], b[0]), pick(a[1], b[1])];
                points.iter().fold(points[0], pick_both)
            });
            Some(Piece {
                points,
                bounds,
                radius: stroke.radius,
                hardness: stroke.hardness,
                strength: stroke.strength,
                erase: stroke.erase,
                ends_stroke: end == last,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stroke(point_count: usize) -> BrushStroke {
        BrushStroke {
            points: (0..point_count).map(|i| [i as f32, -(i as f32)]).collect(),
            radius: 0.1,
            hardness: 0.5,
            strength: 1.0,
            erase: false,
        }
    }

    #[test]
    fn test_pieces_cover_the_whole_stroke() {
        assert!(split(&stroke(0)).is_empty());
        for point_count in [1, 2, 16, 17, 18, 40] {
            let pieces = split(&stroke(point_count));
            let segments: usize = pieces.iter().map(|p| p.points.len() - 1).sum();
            assert_eq!(segments, point_count - 1);
            assert_eq!(pieces.iter().filter(|p| p.ends_stroke).count(), 1);
            for pair in pieces.windows(2) {
                assert_eq!(pair[0].points.last(), pair[1].points.first());
            }
        }
    }

    #[test]
    fn test_bounds() {
        assert_eq!(split(&stroke(5))[0].bounds, [[0.0, -4.0], [4.0, 0.0]]);
    }
}
