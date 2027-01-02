//! Rendering a watermark onto an image, in linear light: a text or a logo.
//!
//! The watermark is applied once on export, on the CPU, after resizing and
//! output sharpening and before encoding. The original file and the catalog
//! edit are never modified. [`crate::text`] draws the text.

use ab_glyph::{Font, FontArc, FontRef, FontVec, VariableFont};
use half::f16;
use lumenark_core::{WatermarkConfig, WatermarkPosition};

use crate::error::ImageError;
use crate::linear_image::LinearImage;
use crate::resize::resize_to;
use crate::text::{TextFont, blend, bundled_font};

/// Gap between the watermark and the image edge, as a fraction of the width.
const MARGIN_FRACTION: f32 = 0.02;
/// The same as a fraction of the height, for very wide images.
const MAX_MARGIN_FRACTION: f32 = 0.1;
/// Smaller text cannot be read.
const MIN_TEXT_HEIGHT: f32 = 6.0;

/// A font that is not the one of the app.
pub struct FontFile {
    pub content: Vec<u8>,
    /// The number of the font in the file.
    pub index: u32,
    /// The values of its axes, such as `wght`, if it is a variable font.
    pub axes: Vec<([u8; 4], f32)>,
}

/// Whether text can be drawn with a font. Some have only pictures of their characters.
pub fn has_outlines(content: &[u8], index: u32) -> bool {
    FontRef::try_from_slice_and_index(content, index)
        .is_ok_and(|font| (font.codepoint_ids()).any(|(id, _)| font.outline(id).is_some()))
}

/// A watermark with everything that it needs, for any number of images.
pub struct Watermark {
    config: WatermarkConfig,
    content: Content,
}

enum Content {
    Text(FontArc),
    Logo {
        /// Its colors are premultiplied with its alpha.
        image: LinearImage,
        /// The darkest and the brightest light of each channel.
        range: [[f32; 2]; 3],
    },
}

impl Watermark {
    /// The text of `config`. Without a `font`, it has the font of the app.
    pub fn text(config: WatermarkConfig, font: Option<FontFile>) -> Result<Self, ImageError> {
        let font = match font {
            Some(file) => {
                let mut font = FontVec::try_from_vec_and_index(file.content, file.index)
                    .map_err(|e| ImageError::Text(format!("unusable font: {e}")))?;
                for (axis, value) in &file.axes {
                    font.set_variation(axis, *value);
                }
                FontArc::new(font)
            }
            None => bundled_font()?,
        };
        Ok(Self {
            config,
            content: Content::Text(font),
        })
    }

    pub fn logo(config: WatermarkConfig, mut logo: LinearImage) -> Self {
        let mut range = [[f32::INFINITY, f32::NEG_INFINITY]; 3];
        for pixel in logo.pixels().iter().filter(|pixel| pixel[3] > f16::ZERO) {
            for (range, light) in range.iter_mut().zip(pixel) {
                let light = light.to_f32();
                *range = [range[0].min(light), range[1].max(light)];
            }
        }
        // Otherwise, the invisible color of transparent pixels gets into the edges when it is resized.
        logo.for_each_row(|_, row, _: &mut ()| {
            for pixel in row {
                let [red, green, blue, alpha] = pixel.map(f16::to_f32);
                let light = [red, green, blue].map(|light| f16::from_f32(light * alpha));
                *pixel = [light[0], light[1], light[2], pixel[3]];
            }
        });
        Self {
            config,
            content: Content::Logo { image: logo, range },
        }
    }

    /// Whether the text has characters that its font does not have. They are boxes, or not visible.
    pub fn has_unknown_characters(&self) -> bool {
        let Content::Text(font) = &self.content else {
            return false;
        };
        let font = TextFont::new(font.clone(), 1.0);
        let mut visible = (self.config.text.chars()).filter(|it| !it.is_whitespace());
        visible.any(|it| !it.is_control() && !font.draws(it))
    }

    /// Render the watermark onto the image in place. It is made smaller if it does not fit.
    ///
    /// Returns the offset that it has there, which is shorter than the chosen one if that would lead
    /// out of the image. `None` if nothing is visible.
    pub fn apply(&self, image: &mut LinearImage) -> Option<[f32; 2]> {
        let opacity = self.config.opacity.clamp(0.0, 1.0);
        if opacity <= 0.0 || image.width() == 0 || image.height() == 0 {
            return None;
        }
        match &self.content {
            Content::Text(font) => self.apply_text(image, font, opacity),
            Content::Logo { image: logo, range } => self.apply_logo(image, logo, range, opacity),
        }
    }

    fn apply_text(
        &self,
        image: &mut LinearImage,
        font: &FontArc,
        opacity: f32,
    ) -> Option<[f32; 2]> {
        let [img_w, img_h] = [image.width() as f32, image.height() as f32];
        // Without control characters. Empty lines at the start and end would only move the text.
        let lines = self.config.text.trim().lines();
        let lines: Vec<String> = lines
            .map(|line| line.trim().chars().filter(|c| !c.is_control()).collect())
            .collect();
        let widest = |font: &TextFont| {
            let widths = lines.iter().map(|line| font.width(line));
            widths.fold(0.0, f32::max)
        };
        // Line height in pixels, clamped to a sane range.
        let px = (img_w * self.config.scale)
            .min(img_h.min(img_w) * 0.5)
            .max(MIN_TEXT_HEIGHT);
        let mut font = TextFont::new(font.clone(), px);
        let size = [widest(&font), font.height() * lines.len() as f32];
        if size[0] <= 0.0 {
            return None;
        }
        let fit = fitting_scale(size, [img_w, img_h]);
        if fit < 1.0 {
            font = TextFont::new(font.into_font(), px * fit);
        }
        let size = [widest(&font), font.height() * lines.len() as f32];
        let ([left, top], offset) = self.place(size, [img_w, img_h]);
        let color = self.config.color.linear_rgb();
        let (column, _) = grid_place(self.config.position);
        for (index, line) in lines.iter().enumerate() {
            // Lines end where the watermark does: on the right side at the right.
            let space = size[0] - font.width(line);
            let left = left + space * column as f32 / 2.0;
            let top = top + font.height() * index as f32;
            font.draw(image, line, [left, top], color, opacity);
        }
        Some(offset)
    }

    fn apply_logo(
        &self,
        image: &mut LinearImage,
        logo: &LinearImage,
        range: &[[f32; 2]; 3],
        opacity: f32,
    ) -> Option<[f32; 2]> {
        let image_size = [image.width() as f32, image.height() as f32];
        let [logo_w, logo_h] = [logo.width() as f32, logo.height() as f32];
        if logo_w < 1.0 || logo_h < 1.0 {
            return None;
        }
        let width = image_size[0] * self.config.logo_scale.clamp(0.0, 1.0);
        let size = [width, width * logo_h / logo_w];
        let fit = fitting_scale(size, image_size);
        let size = size.map(|length| (length * fit).round().max(1.0));
        let logo = resize_to(logo, size[0] as u32, size[1] as u32);
        // Whole pixels, so that it stays sharp.
        let (place, offset) = self.place(size, image_size);
        let [left, top] = place.map(|it| it.round() as u32);
        let width = image.width();
        image.for_each_row(|y, row, _: &mut ()| {
            let Some(y) = y.checked_sub(top).filter(|y| *y < logo.height()) else {
                return;
            };
            let covered = &mut row[left.min(width) as usize..];
            for (pixel, logo) in covered.iter_mut().zip(logo.row(y)) {
                let [red, green, blue, alpha] = logo.map(f16::to_f32);
                // Resampling can get a little beyond both ends next to edges.
                let alpha = alpha.clamp(0.0, 1.0);
                if alpha * opacity <= 0.0 {
                    continue;
                }
                let mut light = [red, green, blue];
                for (light, [darkest, brightest]) in light.iter_mut().zip(range) {
                    *light = light.max(darkest * alpha).min(brightest * alpha) * opacity;
                }
                blend(pixel, light, alpha * opacity);
            }
        });
        Some(offset)
    }

    /// The upper left corner of a watermark of this size, and its offset.
    fn place(&self, size: [f32; 2], image: [f32; 2]) -> ([f32; 2], [f32; 2]) {
        let margin = margin(image);
        let (column, row) = grid_place(self.config.position);
        let place = |cell, axis: usize| {
            let space = image[axis] - size[axis];
            let start = match cell {
                0 => margin,
                1 => space / 2.0,
                _ => space - margin,
            };
            let moved = start + self.config.offset[axis] * image[axis];
            let place = moved.min(space).max(0.0);
            (place, (place - start) / image[axis])
        };
        let ((left, x), (top, y)) = (place(column, 0), place(row, 1));
        ([left, top], [x, y])
    }
}

fn margin(image: [f32; 2]) -> f32 {
    (image[0] * MARGIN_FRACTION).min(image[1] * MAX_MARGIN_FRACTION)
}

/// How much smaller something must be to fit between the margins. At most 1.
fn fitting_scale(size: [f32; 2], image: [f32; 2]) -> f32 {
    let margin = margin(image);
    let fit = |axis: usize| (image[axis] - 2.0 * margin).max(1.0) / size[axis];
    fit(0).min(fit(1)).min(1.0)
}

/// Column and row in the grid, from 0 to 2.
fn grid_place(position: WatermarkPosition) -> (u8, u8) {
    match position {
        WatermarkPosition::TopLeft => (0, 0),
        WatermarkPosition::TopCenter => (1, 0),
        WatermarkPosition::TopRight => (2, 0),
        WatermarkPosition::CenterLeft => (0, 1),
        WatermarkPosition::Center => (1, 1),
        WatermarkPosition::CenterRight => (2, 1),
        WatermarkPosition::BottomLeft => (0, 2),
        WatermarkPosition::BottomCenter => (1, 2),
        WatermarkPosition::BottomRight => (2, 2),
    }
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

    fn apply(image: &mut LinearImage, config: &WatermarkConfig) {
        Watermark::text(config.clone(), None).unwrap().apply(image);
    }

    fn font_file(content: &[u8]) -> FontFile {
        FontFile {
            content: content.to_vec(),
            index: 0,
            axes: vec![(*b"wght", 400.0)],
        }
    }

    /// The columns and rows with changed pixels: left, top, right, and bottom.
    fn changed(image: &LinearImage, before: f32) -> [u32; 4] {
        let mut area = [u32::MAX, u32::MAX, 0, 0];
        for y in 0..image.height() {
            for x in 0..image.width() {
                if (image.get(x, y)[1] - before).abs() > 0.02 {
                    area = [
                        area[0].min(x),
                        area[1].min(y),
                        area[2].max(x),
                        area[3].max(y),
                    ];
                }
            }
        }
        area
    }

    /// Two columns of pixels: red, and invisible green.
    fn half_red_logo(width: u32, height: u32) -> LinearImage {
        let pixels = image::RgbaImage::from_fn(width, height, |x, _| {
            image::Rgba(if x < width / 2 {
                [255, 0, 0, 255]
            } else {
                [0, 255, 0, 0]
            })
        });
        pixels.into()
    }

    fn config(text: &str) -> WatermarkConfig {
        WatermarkConfig {
            text: text.into(),
            position: WatermarkPosition::Center,
            scale: 0.2,
            opacity: 1.0,
            color: WatermarkColor::White,
            ..WatermarkConfig::default()
        }
    }

    #[test]
    fn test_empty_text_leaves_image_unchanged() {
        let mut image = gray_image(200, 100, 0.5);
        let before = image.clone();
        apply(&mut image, &WatermarkConfig::default());
        assert_eq!(image, before);
    }

    #[test]
    fn test_zero_opacity_leaves_image_unchanged() {
        let mut image = gray_image(200, 100, 0.5);
        let before = image.clone();
        let mut cfg = config("Hi");
        cfg.opacity = 0.0;
        apply(&mut image, &cfg);
        assert_eq!(image, before);
    }

    #[test]
    fn test_watermark_brightens_dark_image() {
        let mut image = gray_image(400, 200, 0.0);
        apply(&mut image, &config("Hi"));
        // Some pixel must have been brightened by the white text.
        let brightened = image.pixels().iter().any(|p| f16::to_f32(p[0]) > 0.1);
        assert!(brightened, "white watermark on black must brighten pixels");
    }

    #[test]
    fn test_black_watermark_darkens_white_image() {
        let mut image = gray_image(400, 200, 1.0);
        let mut cfg = config("Hi");
        cfg.color = WatermarkColor::Black;
        apply(&mut image, &cfg);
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
        apply(&mut image, &cfg);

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
        apply(&mut full, &cfg);
        cfg.opacity = 0.5;
        apply(&mut half, &cfg);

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

    #[test]
    fn test_logo_has_its_place_size_and_proportions() {
        let logo: LinearImage =
            image::RgbaImage::from_pixel(80, 40, image::Rgba([255, 255, 255, 255])).into();
        let config = WatermarkConfig {
            position: WatermarkPosition::BottomRight,
            logo_scale: 0.25,
            opacity: 1.0,
            ..WatermarkConfig::default()
        };
        let mut image = gray_image(400, 200, 0.0);
        Watermark::logo(config.clone(), logo.clone()).apply(&mut image);
        // 100 × 50 pixels, with a margin of 8.
        assert_eq!(changed(&image, 0.0), [292, 142, 391, 191]);
        assert_eq!(image.get(340, 170), [1.0; 4]);

        let moved = WatermarkConfig {
            offset: [-0.1, 0.5],
            ..config
        };
        let mut image = gray_image(400, 200, 0.0);
        let offset = Watermark::logo(moved, logo).apply(&mut image).unwrap();
        assert!((offset[0] + 0.1).abs() < 1e-4 && (offset[1] - 0.04).abs() < 1e-4);
        // 40 to the left, and down only to the edge.
        assert_eq!(changed(&image, 0.0), [252, 150, 351, 199]);
    }

    #[test]
    fn test_transparent_parts_of_a_logo_stay_invisible() {
        let config = WatermarkConfig {
            position: WatermarkPosition::Center,
            logo_scale: 0.1,
            opacity: 0.5,
            ..WatermarkConfig::default()
        };
        // Reduced, and enlarged.
        for size in [300, 8] {
            let mut image = gray_image(200, 100, 0.2);
            Watermark::logo(config.clone(), half_red_logo(size, size)).apply(&mut image);
            let red = LinearImage::from(image::RgbaImage::from_pixel(
                1,
                1,
                image::Rgba([255, 0, 0, 255]),
            ))
            .get(0, 0);
            let shown = image.get(93, 50);
            for channel in 0..3 {
                let expected = 0.1 + red[channel] * 0.5;
                assert!((shown[channel] - expected).abs() < 0.02, "{shown:?}");
            }
            assert!((image.get(106, 50)[1] - 0.2).abs() < 0.01);
            // Green must not shine through anywhere, also not at the edge.
            let most = (0..200).map(|x| image.get(x, 50)[1]).fold(0.0, f32::max);
            assert!(most < 0.1 + red[1] * 0.5 + 0.11, "{most}");
            assert!(image.pixels().iter().all(|pixel| pixel[3] == f16::ONE));
        }
    }

    #[test]
    fn test_logo_keeps_colors_outside_of_srgb() {
        let color = [1.2, -0.04, -0.02, 1.0].map(f16::from_f32);
        let logo = LinearImage::from_pixels(40, 40, vec![color; 1600]).unwrap();
        let config = WatermarkConfig {
            position: WatermarkPosition::Center,
            opacity: 1.0,
            ..WatermarkConfig::default()
        };
        let mut image = gray_image(200, 100, 0.5);
        Watermark::logo(config, logo).apply(&mut image);
        for (shown, expected) in image.get(100, 50).iter().zip(color) {
            assert!((shown - expected.to_f32()).abs() < 0.01, "{shown}");
        }
    }

    #[test]
    fn test_what_is_too_large_is_made_smaller() {
        let white = image::Rgba([255, 255, 255, 255]);
        let tall = image::RgbaImage::from_pixel(20, 400, white).into();
        let config = WatermarkConfig {
            logo_scale: 1.0,
            opacity: 1.0,
            ..config("A text that is much too long for an image of this size")
        };
        let mut image = gray_image(300, 200, 0.0);
        Watermark::logo(config.clone(), tall).apply(&mut image);
        let [_, top, _, bottom] = changed(&image, 0.0);
        assert!(
            top >= 5 && bottom <= 194 && bottom - top > 150,
            "{top} {bottom}"
        );

        let mut image = gray_image(300, 200, 0.0);
        apply(&mut image, &config);
        let [left, _, right, _] = changed(&image, 0.0);
        assert!(
            left >= 5 && right <= 294 && right - left > 250,
            "{left} {right}"
        );
    }

    #[test]
    fn test_very_wide_images_have_a_visible_watermark() {
        let mut image = gray_image(4000, 160, 0.0);
        apply(
            &mut image,
            &WatermarkConfig {
                scale: 0.03,
                position: WatermarkPosition::BottomRight,
                ..config("Hi")
            },
        );
        let [_, top, _, bottom] = changed(&image, 0.0);
        assert!(bottom - top > 40, "{top} to {bottom}");
    }

    #[test]
    fn test_offset_reaches_all_sides() {
        let logo = half_red_logo(20, 20);
        for (width, height) in [(200, 400), (400, 200)] {
            let mut image = gray_image(width, height, 1.0);
            let config = WatermarkConfig {
                position: WatermarkPosition::BottomRight,
                offset: [-1.0; 2],
                ..config("")
            };
            Watermark::logo(config, logo.clone()).apply(&mut image);
            assert_eq!(changed(&image, 1.0)[..2], [0, 0]);
        }
    }

    #[test]
    fn test_lines_end_at_the_side_of_the_watermark() {
        let config = WatermarkConfig {
            position: WatermarkPosition::BottomRight,
            scale: 0.1,
            ..config("\nHHHHHH\nH\n")
        };
        let mut image = gray_image(400, 200, 0.0);
        apply(&mut image, &config);
        let [_, top, right, bottom] = changed(&image, 0.0);
        let middle = (top + bottom) / 2;
        let lit = |rows: std::ops::Range<u32>| {
            let is_lit = |x: &u32| rows.clone().any(|y| image.get(*x, y)[1] > 0.05);
            let columns: Vec<_> = (0..400).filter(is_lit).collect();
            (columns[0], columns[columns.len() - 1])
        };
        let (first, second) = (lit(top..middle), lit(middle..bottom + 1));
        assert!(first.1.abs_diff(right) < 3 && second.1.abs_diff(right) < 3);
        assert!(second.0 > first.0 + 60, "{first:?} {second:?}");
    }

    #[test]
    fn test_font_of_a_file() {
        let font = include_bytes!("../../../assets/fonts/Roboto-Regular.ttf");
        let watermark = Watermark::text(config("Größe"), Some(font_file(font))).unwrap();
        assert!(!watermark.has_unknown_characters());
        let (mut image, mut bundled) = (gray_image(400, 200, 0.0), gray_image(400, 200, 0.0));
        watermark.apply(&mut image);
        apply(&mut bundled, &config("Größe"));
        assert_eq!(image, bundled);

        let other = Watermark::text(config("東京\n"), None).unwrap();
        assert!(other.has_unknown_characters());
        let damaged = Watermark::text(config("Hi"), Some(font_file(b"no font")));
        assert!(damaged.is_err());
    }
}
