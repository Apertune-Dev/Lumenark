//! Conversion between sRGB-encoded values and linear light (IEC 61966-2-1).

use std::sync::LazyLock;

/// A color without alpha. Whether it is linear or encoded depends on context.
pub type Rgb = [f32; 3];

/// Decode an sRGB value to linear light.
pub fn decode(value: f32) -> f32 {
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

/// Encode linear light as sRGB.
pub fn encode(light: f32) -> f32 {
    if light <= 0.003_130_8 {
        light * 12.92
    } else {
        1.055 * light.powf(1.0 / 2.4) - 0.055
    }
}

/// Decode an 8-bit sRGB value to linear light.
pub fn decode_u8(value: u8) -> f32 {
    static TABLE: LazyLock<[f32; 256]> =
        LazyLock::new(|| std::array::from_fn(|value| decode(value as f32 / 255.0)));
    TABLE[usize::from(value)]
}

/// Clip linear light to 0-1 and encode it as 8-bit sRGB.
pub fn encode_u8(light: f32) -> u8 {
    static TABLE: LazyLock<Vec<u8>> = LazyLock::new(|| {
        (0..=u16::MAX)
            .map(|step| (encode(f32::from(step) / 65535.0) * 255.0).round() as u8)
            .collect()
    });
    TABLE[(light.clamp(0.0, 1.0) * 65535.0).round() as usize]
}

/// Perceived brightness of a color in linear light (Rec. 709).
pub fn luminance([red, green, blue]: Rgb) -> f32 {
    0.2126 * red + 0.7152 * green + 0.0722 * blue
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_8_bit_roundtrip() {
        for value in 0..=255 {
            assert_eq!(encode_u8(decode_u8(value)), value);
        }
    }

    #[test]
    fn test_known_values() {
        assert_eq!(encode_u8(0.5), 188);
        assert_eq!(encode_u8(0.25), 137);
        assert_eq!(encode_u8(2.0), 255);
    }
}
