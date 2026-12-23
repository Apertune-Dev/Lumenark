//! A small picture that says how strongly each part of a photo is selected.

use serde::{Deserialize, Serialize};

/// Largest width and height, so that damaged data cannot use up the memory.
const MAX_SIDE: u32 = 4096;

/// Covers the whole photo. It is stored as runs of equal values, which is short because
/// most of a mask is either selected or not.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "Stored", into = "Stored")]
pub struct MaskImage {
    width: u32,
    height: u32,
    values: Vec<u8>,
}

impl MaskImage {
    /// `values` are rows from top to bottom. `None` if their number does not match.
    pub fn new(width: u32, height: u32, values: Vec<u8>) -> Option<Self> {
        let is_valid = (1..=MAX_SIDE).contains(&width)
            && (1..=MAX_SIDE).contains(&height)
            && values.len() == width as usize * height as usize;
        is_valid.then_some(Self {
            width,
            height,
            values,
        })
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    /// Rows from top to bottom, from 0 (not selected) to 255.
    pub fn values(&self) -> &[u8] {
        &self.values
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct Stored {
    width: u32,
    height: u32,
    /// Value and how often it is repeated, in turns.
    runs: Vec<u32>,
}

impl From<MaskImage> for Stored {
    fn from(image: MaskImage) -> Self {
        let runs = image.values.chunk_by(|a, b| a == b);
        Self {
            width: image.width,
            height: image.height,
            runs: runs
                .flat_map(|run| [u32::from(run[0]), run.len() as u32])
                .collect(),
        }
    }
}

impl TryFrom<Stored> for MaskImage {
    type Error = &'static str;

    fn try_from(stored: Stored) -> Result<Self, Self::Error> {
        const DAMAGED: &str = "damaged mask";

        let highest = stored.width.min(MAX_SIDE) as usize * stored.height.min(MAX_SIDE) as usize;
        let mut values = Vec::new();
        for run in stored.runs.chunks(2) {
            let &[value, count] = run else {
                return Err(DAMAGED);
            };
            let value = u8::try_from(value).map_err(|_| DAMAGED)?;
            let length = values.len() + count as usize;
            if length > highest {
                return Err(DAMAGED);
            }
            values.resize(length, value);
        }
        Self::new(stored.width, stored.height, values).ok_or(DAMAGED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_stored_as_runs() {
        let image = MaskImage::new(3, 2, vec![0, 0, 255, 255, 255, 9]).unwrap();
        let json = serde_json::to_string(&image).unwrap();
        assert_eq!(json, r#"{"width":3,"height":2,"runs":[0,2,255,3,9,1]}"#);
        assert_eq!(serde_json::from_str::<MaskImage>(&json).unwrap(), image);
    }

    #[test]
    fn test_damaged_data_is_an_error() {
        for json in [
            r#"{"width":3,"height":2,"runs":[0,5]}"#,
            r#"{"width":3,"height":2,"runs":[0,4000000000]}"#,
            r#"{"width":3,"height":2,"runs":[0,6,1]}"#,
            r#"{"width":3,"height":2,"runs":[256,6]}"#,
            r#"{"width":0,"height":0,"runs":[]}"#,
        ] {
            assert!(serde_json::from_str::<MaskImage>(json).is_err(), "{json}");
        }
    }
}
