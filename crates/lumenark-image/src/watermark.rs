//! Text watermark rendering onto an image, in linear light.
//!
//! The watermark is applied once on export, on the CPU, after resizing and
//! output sharpening and before encoding. The original file and the catalog
//! edit are never modified. Glyphs are rasterized with `ab_glyph` using the
//! bundled Roboto Regular font (Apache-2.0, (c) Google; see
//! `assets/fonts/LICENSE-Roboto.txt`), so rendering is identical on every
//! platform.

use ab_glyph::{Font, FontArc, PxScale, ScaleFont, point};
use half::f16;
use lumenark_core::{WatermarkConfig, WatermarkPosition};

use crate::error::ImageError;
use crate::linear_image::LinearImage;

/// Bundled font, embedded so the binary is self-contained.
static FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Roboto-Regular.ttf");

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
    let font = FontArc::try_from_slice(FONT_BYTES)
        .map_err(|e| ImageError::Watermark(format!("invalid bundled font: {e}")))?;

    let [img_w, img_h] = [image.width() as f32, image.height() as f32];
    // Text height in pixels, clamped to a sane range.
    let px = (img_w * config.scale)
        .clamp(6.0, img_h.min(img_w) * 0.5)
        .max(6.0);
    let scale = PxScale::from(px);
    let scaled = font.as_scaled(scale);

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

    // Measure the line: advance width and line height.
    let mut text_width = 0.0f32;
    let mut previous = None;
    for c in text.chars() {
        let id = scaled.glyph_id(c);
        if let Some(prev) = previous {
            text_width += scaled.kern(prev, id);
        }
        text_width += scaled.h_advance(id);
        previous = Some(id);
    }
    let line_height = scaled.height();
    let ascent = scaled.ascent();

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

    // Render each glyph, alpha-blending the coverage onto the image.
    let width = image.width() as usize;
    let height = image.height() as usize;
    let pixels = image.pixels_mut();
    let mut caret = point(line_left, line_top + ascent);
    let mut previous = None;
    for c in text.chars() {
        let id = scaled.glyph_id(c);
        if let Some(prev) = previous {
            caret.x += scaled.kern(prev, id);
        }
        caret.x += 0.0; // advance after drawing, below
        let glyph = id.with_scale_and_position(scale, caret);
        caret.x += scaled.h_advance(id);
        previous = Some(id);

        let Some(outlined) = scaled.outline_glyph(glyph) else {
            continue;
        };
        let bounds = outlined.px_bounds();
        outlined.draw(|x, y, coverage| {
            let px_x = bounds.min.x as i32 + x as i32;
            let px_y = bounds.min.y as i32 + y as i32;
            if px_x < 0 || px_y < 0 || px_x >= width as i32 || px_y >= height as i32 {
                return;
            }
            let index = px_y as usize * width + px_x as usize;
            let a = coverage * opacity;
            if a <= 0.0 {
                return;
            }
            let pixel = &mut pixels[index];
            let dst = pixel.map(f16::to_f32);
            // Source-over compositing (watermark over image), non-premultiplied.
            let out_a = a + dst[3] * (1.0 - a);
            if out_a <= 0.0 {
                return;
            }
            for channel in 0..3 {
                let blended = (color[channel] * a + dst[channel] * dst[3] * (1.0 - a)) / out_a;
                pixel[channel] = f16::from_f32(blended);
            }
            pixel[3] = f16::from_f32(out_a);
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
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
