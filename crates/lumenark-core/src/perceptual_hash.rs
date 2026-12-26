//! A short description of what a photo looks like, to find similar photos.

/// Bits in each direction.
const SIDE: usize = 16;
/// Set for all waves that change their sign if the photo is mirrored left to right.
const ODD_COLUMNS: u64 = 0xaaaa_aaaa_aaaa_aaaa;
/// Set for all waves that change their sign if the photo is mirrored top to bottom.
const ODD_ROWS: u64 = 0xffff_0000_ffff_0000;

/// Describes what a photo looks like. Similar photos have similar hashes.
///
/// It only suggests photos to the user. Different photos can have similar hashes, so nothing may be
/// skipped, replaced, or deleted because of it. The BLAKE3 hash of a file tells whether two files are
/// the same.
///
/// The brightness of the photo is described by 16 × 16 waves (a discrete cosine transform). Each bit
/// tells whether one of them starts bright or dark. The bit of the first wave, which is the average
/// brightness, is never set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PerceptualHash([u64; 4]);

impl PerceptualHash {
    /// Increase this when the same photo gets another hash than before. Hashes of different versions
    /// cannot be compared.
    pub const VERSION: u8 = 1;

    /// Number of waves in each direction.
    pub const SIDE: usize = SIDE;

    /// The largest distance of photos that are shown to the user as similar. See
    /// `openspec/changes/archive/2026-12-26-similar-photos/evaluation.md`.
    pub const SIMILAR_DISTANCE: u32 = 72;

    /// The same for a photo that was turned or mirrored. Copies have small distances even then, but
    /// there are seven more ways for other photos to look similar.
    pub const TURNED_DISTANCE: u32 = 40;

    /// `is_bright` is asked for each wave, with its number from left to right and from top to bottom.
    pub fn from_waves(is_bright: impl Fn(usize, usize) -> bool) -> Self {
        let mut bits = [0; 4];
        for index in 1..SIDE * SIDE {
            let is_set = is_bright(index % SIDE, index / SIDE);
            bits[index / 64] |= u64::from(is_set) << (index % 64);
        }
        Self(bits)
    }

    /// For storing the hash, together with [`Self::VERSION`].
    pub fn to_bytes(self) -> [u8; 32] {
        let mut bytes = [0; 32];
        let (parts, _) = bytes.as_chunks_mut::<8>();
        for (part, bits) in parts.iter_mut().zip(self.0) {
            *part = bits.to_le_bytes();
        }
        bytes
    }

    /// `None` if the hash has another version or is damaged. It has to be calculated again then.
    pub fn from_bytes(version: u8, bytes: &[u8]) -> Option<Self> {
        let (parts, rest) = bytes.as_chunks::<8>();
        let bits: [[u8; 8]; 4] = parts.try_into().ok()?;
        let hash = Self(bits.map(u64::from_le_bytes));
        let is_valid = version == Self::VERSION && rest.is_empty() && hash.0[0] & 1 == 0;
        is_valid.then_some(hash)
    }

    /// The number of different bits, from 0 to 255. Unrelated photos have about 127.
    pub fn distance(&self, other: &Self) -> u32 {
        let pairs = self.0.iter().zip(other.0);
        pairs.map(|(a, b)| (a ^ b).count_ones()).sum()
    }

    /// The distance to a similar photo, whose [`Self::orientations`] are given. `None` if it is not
    /// similar.
    pub fn similar_distance(&self, orientations: &[Self; 8]) -> Option<u32> {
        let [upright, turned @ ..] = orientations;
        let upright = Some(self.distance(upright)).filter(|x| *x <= Self::SIMILAR_DISTANCE);
        let turned = turned.iter().map(|other| self.distance(other));
        let turned = turned.filter(|distance| *distance <= Self::TURNED_DISTANCE);
        turned.chain(upright).min()
    }

    /// The hashes of the photo in all orientations, turned and mirrored. The first one is the hash
    /// itself.
    pub fn orientations(&self) -> [Self; 8] {
        let turned = self.with_swapped_sides();
        [*self, turned, self.mirrored(), turned.mirrored()]
            .map(|hash| [hash, hash.upside_down()])
            .as_flattened()
            .try_into()
            .unwrap_or([*self; 8])
    }

    /// Mirrored left to right.
    fn mirrored(&self) -> Self {
        Self(self.0.map(|bits| bits ^ ODD_COLUMNS))
    }

    /// Mirrored top to bottom.
    fn upside_down(&self) -> Self {
        Self(self.0.map(|bits| bits ^ ODD_ROWS))
    }

    /// Mirrored at the diagonal from the top left.
    fn with_swapped_sides(&self) -> Self {
        Self::from_waves(|x, y| {
            let index = x * SIDE + y;
            self.0[index / 64] >> (index % 64) & 1 == 1
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Any mix of bits.
    fn hash() -> PerceptualHash {
        PerceptualHash::from_waves(|x, y| (x * 7 + y * 13 + x * y) % 5 < 2)
    }

    #[test]
    fn test_distance() {
        let all = PerceptualHash::from_waves(|_, _| true);
        let none = PerceptualHash::from_waves(|_, _| false);
        let row = PerceptualHash::from_waves(|_, y| y == 3);

        assert_eq!(all.distance(&all), 0);
        // The average brightness is not counted.
        assert_eq!(all.distance(&none), 255);
        assert_eq!(row.distance(&none), 16);
        assert_eq!(none.distance(&row), 16);
    }

    #[test]
    fn test_stored_hash() {
        let bytes = hash().to_bytes();
        let version = PerceptualHash::VERSION;

        assert_eq!(PerceptualHash::from_bytes(version, &bytes), Some(hash()));
        assert_eq!(PerceptualHash::from_bytes(version + 1, &bytes), None);
        assert_eq!(PerceptualHash::from_bytes(version, &bytes[..31]), None);
        assert_eq!(PerceptualHash::from_bytes(version, &[0; 33]), None);
        assert_eq!(PerceptualHash::from_bytes(version, &[]), None);
        // The bit that is never set.
        assert_eq!(PerceptualHash::from_bytes(version, &[1; 32]), None);
    }

    /// The format in catalogs. If this fails, increase the version.
    #[test]
    fn test_order_of_bits() {
        let hash = PerceptualHash::from_waves(|x, y| (x, y) == (1, 0) || (x, y) == (3, 2));
        let mut bytes = [0; 32];
        bytes[0] = 0b10;
        bytes[4] = 0b1000;
        assert_eq!(hash.to_bytes(), bytes);
    }

    #[test]
    fn test_orientations() {
        let all = hash().orientations();
        assert_eq!(all[0], hash());
        for (index, orientation) in all.iter().enumerate() {
            // All of them are different, and each one has the same set of orientations.
            assert!(!all[..index].contains(orientation));
            assert!(
                orientation
                    .orientations()
                    .iter()
                    .all(|other| all.contains(other))
            );
            assert_eq!(orientation.similar_distance(&all), Some(0));
            assert_eq!(
                hash().similar_distance(&orientation.orientations()),
                Some(0)
            );
        }
    }

    #[test]
    fn test_limits_of_similar_photos() {
        // A hash with some bits that are different.
        let changed = |count: usize| {
            PerceptualHash::from_waves(|x, y| {
                let index = y * SIDE + x;
                let is_set = hash().0[index / 64] >> (index % 64) & 1 == 1;
                is_set != (index <= count)
            })
        };
        let upright = hash().orientations();
        assert_eq!(changed(72).similar_distance(&upright), Some(72));
        assert_eq!(changed(73).similar_distance(&upright), None);

        let turned = upright[3].orientations();
        assert_eq!(changed(40).similar_distance(&turned), Some(40));
        assert_eq!(changed(41).similar_distance(&turned), None);
    }
}
