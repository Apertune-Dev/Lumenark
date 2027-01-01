//! Text watermark rendering onto an image, in linear light.
//!
//! The watermark is applied once on export, on the CPU, after resizing and
//! output sharpening and before encoding. The original file and the catalog
//! edit are never modified. [`crate::text`] has the font.

use lumenark_core::{WatermarkConfig, WatermarkPosition};

use crate::error::ImageError;
use crate::linear_image::LinearImage;
use crate::text::TextFont;

/// Gap between the watermark and the image edge, as a fraction of the width.
const MARGIN_FRACTION: f32 = 0.02;

/// Render the watermark onto the image in place. Does nothing when the
/// configuration has no text.
pub fn apply_watermark(
    image: &mut LinearImage,
    config: &WatermarkConfig,
) -> Result<(), ImageError> {
    if config.is_empty() {
        return Ok(());
    }
    let [img_w, img_h] = [image.width() as f32, image.height() as f32];
    // Text height in pixels, clamped to a sane range.
    let px = (img_w * config.scale)
        .clamp(6.0, img_h.min(img_w) * 0.5)
        .max(6.0);
    let font = TextFont::with_height(px)?;

    let margin = img_w * MARGIN_FRACTION;
    let opacity = config.opacity.clamp(0.0, 1.0);
    if opacity <= 0.0 {
        return Ok(());
    }
    let color = config.color.linear_rgb();

    // Single line: ignore control characters such as newlines.
    let text: String = config.text.chars().filter(|c| !c.is_control()).collect();
    if text.is_empty() {
        return Ok(());
    }

    let text_width = font.width(&text);
    let line_height = font.height();

    // Anchor of the line box, from the 9-grid position.
    let (column, row) = match config.position {
        WatermarkPosition::TopLeft => (0, 0),
        WatermarkPosition::TopCenter => (1, 0),
        WatermarkPosition::TopRight => (2, 0),
        WatermarkPosition::CenterLeft => (0, 1),
        WatermarkPosition::Center => (1, 1),
        WatermarkPosition::CenterRight => (2, 1),
        WatermarkPosition::BottomLeft => (0, 2),
        WatermarkPosition::BottomCenter => (1, 2),
        WatermarkPosition::BottomRight => (2, 2),
    };
    let line_left = match column {
        0 => margin,
        1 => (img_w - text_width) / 2.0,
        _ => img_w - margin - text_width,
    };
    let line_top = match row {
        0 => margin,
        1 => (img_h - line_height) / 2.0,
        _ => img_h - margin - line_height,
    };

    font.draw(image, &text, [line_left, line_top], color, opacity);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use half::f16;
    use lumenark_core::{WatermarkColor, WatermarkPosition};

    fn gray_image(width: u32, height: u32, value: f32) -> LinearImage {
        let mut image = LinearImage::new(width, height);
        for pixel in image.pixels_mut() {
            *pixel = [f16::from_f32(value); 4];
            pixel[3] = f16::from_f32(1.0);
        }
        image
    }

    fn config(text: &str) -> WatermarkConfig {
        WatermarkConfig {
            text: text.into(),
            position: WatermarkPosition::Center,
            scale: 0.2,
            opacity: 1.0,
            color: WatermarkColor::White,
        }
    }

    #[test]
    fn test_empty_text_leaves_image_unchanged() {
        let mut image = gray_image(200, 100, 0.5);
        let before = image.clone();
        apply_watermark(&mut image, &WatermarkConfig::default()).unwrap();
        assert_eq!(image, before);
    }

    #[test]
    fn test_zero_opacity_leaves_image_unchanged() {
        let mut image = gray_image(200, 100, 0.5);
        let before = image.clone();
        let mut cfg = config("Hi");
        cfg.opacity = 0.0;
        apply_watermark(&mut image, &cfg).unwrap();
        assert_eq!(image, before);
    }

    #[test]
    fn test_watermark_brightens_dark_image() {
        let mut image = gray_image(400, 200, 0.0);
        apply_watermark(&mut image, &config("Hi")).unwrap();
        // Some pixel must have been brightened by the white text.
        let brightened = image.pixels().iter().any(|p| f16::to_f32(p[0]) > 0.1);
        assert!(brightened, "white watermark on black must brighten pixels");
    }

    #[test]
    fn test_black_watermark_darkens_white_image() {
        let mut image = gray_image(400, 200, 1.0);
        let mut cfg = config("Hi");
        cfg.color = WatermarkColor::Black;
        apply_watermark(&mut image, &cfg).unwrap();
        let darkened = image.pixels().iter().any(|p| f16::to_f32(p[0]) < 0.9);
        assert!(darkened, "black watermark on white must darken pixels");
    }

    #[test]
    fn test_bottom_right_position() {
        // With the watermark at bottom-right, the bottom half must change
        // and the top-left corner must stay untouched.
        let mut image = gray_image(400, 200, 0.0);
        let mut cfg = config("Hi");
        cfg.position = WatermarkPosition::BottomRight;
        cfg.scale = 0.1;
        apply_watermark(&mut image, &cfg).unwrap();

        let w = image.width() as usize;
        let lit = |p: &crate::linear_image::Pixel| f16::to_f32(p[0]) > 0.05;
        // Bottom half contains the text.
        assert!(
            image.pixels()[(200 / 2) * w..].iter().any(lit),
            "bottom half must contain the watermark"
        );
        // Top-left corner stays black.
        assert!(
            image.pixels()[..50 * w].iter().all(|p| !lit(p)),
            "top-left must be untouched"
        );
    }

    #[test]
    fn test_opacity_scales_blending() {
        // Half opacity produces a smaller change than full opacity.
        let mut full = gray_image(400, 200, 0.0);
        let mut half = gray_image(400, 200, 0.0);
        let mut cfg = config("Hi");
        cfg.opacity = 1.0;
        apply_watermark(&mut full, &cfg).unwrap();
        cfg.opacity = 0.5;
        apply_watermark(&mut half, &cfg).unwrap();

        let max = |image: &LinearImage| {
            image
                .pixels()
                .iter()
                .map(|p| f16::to_f32(p[0]))
                .fold(0.0f32, f32::max)
        };
        let full_max = max(&full);
        let half_max = max(&half);
        assert!(full_max > 0.5, "full opacity must be strong");
        assert!(
            half_max < full_max,
            "half opacity must be weaker: {half_max} vs {full_max}"
        );
        assert!(half_max > 0.1, "half opacity must still be visible");
    }
}
