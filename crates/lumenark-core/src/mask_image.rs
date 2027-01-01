//! A small picture that says how strongly each part of a photo is selected.

use std::io::{Read, Write};

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use serde::{Deserialize, Serialize};

/// Largest width and height, so that damaged data cannot use up the memory.
const MAX_SIDE: u32 = 4096;

/// Masks with more runs are compressed. Soft edges of a brush have a run for each pixel.
const MOST_RUNS: usize = 4096;

/// Covers the whole photo. It is stored as runs of equal values, which is short if most of it is
/// either selected or not, and compressed otherwise.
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

    /// Nothing is selected.
    pub fn empty() -> Self {
        Self {
            width: 1,
            height: 1,
            values: vec![0],
        }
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    runs: Vec<u32>,
    /// Instead of `runs`: differences to the value before, compressed (Deflate) and as Base64.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    packed: Option<String>,
}

impl From<MaskImage> for Stored {
    fn from(image: MaskImage) -> Self {
        let MaskImage {
            width,
            height,
            values,
        } = image;
        let count = values.chunk_by(|a, b| a == b).count();
        let packed = (count > MOST_RUNS).then(|| pack(&values)).flatten();
        let runs = values.chunk_by(|a, b| a == b).filter(|_| packed.is_none());
        Self {
            width,
            height,
            runs: runs
                .flat_map(|run| [u32::from(run[0]), run.len() as u32])
                .collect(),
            packed,
        }
    }
}

/// `None` only if there is no memory for it.
fn pack(values: &[u8]) -> Option<String> {
    let mut last = 0;
    let differences: Vec<_> = values
        .iter()
        .map(|value| value.wrapping_sub(std::mem::replace(&mut last, *value)))
        .collect();
    let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
    encoder.write_all(&differences).ok()?;
    Some(STANDARD.encode(encoder.finish().ok()?))
}

/// The reverse of [`pack`]. Reads at most one value more than `count`.
fn unpack(packed: &str, count: usize) -> Option<Vec<u8>> {
    let compressed = STANDARD.decode(packed).ok()?;
    let mut values = Vec::new();
    let decoder = DeflateDecoder::new(compressed.as_slice());
    let mut limited = decoder.take(count as u64 + 1);
    limited.read_to_end(&mut values).ok()?;
    let mut last = 0_u8;
    for value in &mut values {
        last = last.wrapping_add(*value);
        *value = last;
    }
    Some(values)
}

impl TryFrom<Stored> for MaskImage {
    type Error = &'static str;

    fn try_from(stored: Stored) -> Result<Self, Self::Error> {
        const DAMAGED: &str = "damaged mask";

        let highest = stored.width.min(MAX_SIDE) as usize * stored.height.min(MAX_SIDE) as usize;
        if let Some(packed) = &stored.packed {
            if !stored.runs.is_empty() {
                return Err(DAMAGED);
            }
            let values = unpack(packed, highest).ok_or(DAMAGED)?;
            return Self::new(stored.width, stored.height, values).ok_or(DAMAGED);
        }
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
    fn test_soft_edges_are_compressed() {
        let value = |x: u32, y: u32| (x.abs_diff(150) + y.abs_diff(100)).min(255) as u8;
        let values = (0..200).flat_map(|y| (0..300).map(move |x| value(x, y)));
        let image = MaskImage::new(300, 200, values.collect()).unwrap();
        let json = serde_json::to_string(&image).unwrap();
        assert!(json.len() < 300 * 200 / 10, "{} bytes", json.len());
        assert_eq!(serde_json::from_str::<MaskImage>(&json).unwrap(), image);
    }

    #[test]
    fn test_damaged_data_is_an_error() {
        let many = pack(&[0; 1000]).unwrap();
        let few = pack(&[0; 5]).unwrap();
        for json in [
            &format!(r#"{{"width":3,"height":2,"packed":"{many}"}}"#),
            &format!(r#"{{"width":3,"height":2,"packed":"{few}"}}"#),
            r#"{"width":3,"height":2,"packed":"?"}"#,
            r#"{"width":3,"height":2,"runs":[0,6],"packed":"AAAA"}"#,
            r#"{"width":3,"height":2}"#,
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
