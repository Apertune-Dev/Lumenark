//! Text in exported and printed pictures, in linear light.
//!
//! Glyphs are rasterized with `ab_glyph` using the bundled Roboto Regular font (Apache-2.0,
//! (c) Google; see `assets/fonts/LICENSE-Roboto.txt`), so text looks the same on every platform. It
//! has the Latin, Greek, and Cyrillic scripts.

use ab_glyph::{Font, FontArc, GlyphId, PxScale, PxScaleFont, ScaleFont, point};
use half::f16;

use crate::error::ImageError;
use crate::linear_image::{LinearImage, Pixel};

/// Bundled font, embedded so the binary is self-contained.
static FONT_BYTES: &[u8] = include_bytes!("../../../assets/fonts/Roboto-Regular.ttf");

/// The height of a line, compared with the size of the font.
const LINE_HEIGHT: f32 = 1.3;

/// The bundled font, without a size.
pub(crate) fn bundled_font() -> Result<FontArc, ImageError> {
    FontArc::try_from_slice(FONT_BYTES)
        .map_err(|e| ImageError::Text(format!("invalid bundled font: {e}")))
}

/// A font in one size.
pub(crate) struct TextFont(PxScaleFont<FontArc>);

impl TextFont {
    /// `height` is from the highest to the lowest point of letters, in pixels.
    pub fn new(font: FontArc, height: f32) -> Self {
        Self(font.into_scaled(PxScale::from(height)))
    }

    /// The bundled font.
    fn with_height(height: f32) -> Result<Self, ImageError> {
        Ok(Self::new(bundled_font()?, height))
    }

    /// `size` is that of the font as in other applications, in any unit. All results have this unit.
    fn with_size(size: f32) -> Result<Self, ImageError> {
        let Self(scaled) = Self::with_height(1.0)?;
        let font = scaled.font;
        let units = font.units_per_em().unwrap_or(1000.0);
        let height = size * font.height_unscaled() / units;
        Ok(Self(font.into_scaled(PxScale::from(height))))
    }

    pub fn into_font(self) -> FontArc {
        self.0.font
    }

    pub fn height(&self) -> f32 {
        self.0.height()
    }

    pub fn has(&self, character: char) -> bool {
        self.0.glyph_id(character) != GlyphId(0)
    }

    /// Whether it is also possible to draw the character.
    pub fn draws(&self, character: char) -> bool {
        let id = self.0.glyph_id(character);
        id != GlyphId(0) && self.0.font.outline(id).is_some()
    }

    /// The glyphs of a line, with their distance from its start, and the width of the line.
    fn glyphs(&self, text: &str) -> (Vec<(GlyphId, f32)>, f32) {
        let mut width = 0.0;
        let mut glyphs: Vec<(GlyphId, f32)> = Vec::new();
        for character in text.chars() {
            let id = self.0.glyph_id(character);
            if let Some((previous, _)) = glyphs.last() {
                width += self.0.kern(*previous, id);
            }
            glyphs.push((id, width));
            width += self.0.h_advance(id);
        }
        (glyphs, width)
    }

    pub fn width(&self, text: &str) -> f32 {
        self.glyphs(text).1
    }

    /// Blend a line over the image. `left` and `top` are the corner of the line.
    pub fn draw(
        &self,
        image: &mut LinearImage,
        text: &str,
        [left, top]: [f32; 2],
        color: [f32; 3],
        opacity: f32,
    ) {
        let (width, height) = (image.width() as i32, image.height() as i32);
        let pixels = image.pixels_mut();
        let baseline = top + self.0.ascent();
        for (id, distance) in self.glyphs(text).0 {
            let glyph = id.with_scale_and_position(self.0.scale, point(left + distance, baseline));
            let Some(outlined) = self.0.outline_glyph(glyph) else {
                continue;
            };
            let bounds = outlined.px_bounds();
            outlined.draw(|x, y, coverage| {
                let x = bounds.min.x as i32 + x as i32;
                let y = bounds.min.y as i32 + y as i32;
                let alpha = coverage.min(1.0) * opacity;
                if !(0..width).contains(&x) || !(0..height).contains(&y) || alpha <= 0.0 {
                    return;
                }
                let pixel = &mut pixels[y as usize * width as usize + x as usize];
                blend(pixel, color.map(|light| light * alpha), alpha);
            });
        }
    }
}

/// Put light over a pixel. `light` is premultiplied with `alpha`, which is above 0, and the pixel is
/// not.
pub(crate) fn blend(pixel: &mut Pixel, light: [f32; 3], alpha: f32) {
    let below = pixel.map(f16::to_f32);
    let result = alpha + below[3] * (1.0 - alpha);
    for channel in 0..3 {
        let light = light[channel] + below[channel] * below[3] * (1.0 - alpha);
        pixel[channel] = f16::from_f32(light / result);
    }
    pixel[3] = f16::from_f32(result);
}

/// Text in several lines that fits into a width.
#[derive(Debug, Clone, PartialEq)]
pub struct TextBlock {
    lines: Vec<String>,
    /// The size of the font in the unit of the width.
    size: f32,
}

impl TextBlock {
    /// Break text into at most `max_lines`, and end it with "…" if it is longer. Leaves out characters
    /// that the font does not have. `size` and `width` have the same unit, which can be any.
    pub fn new(text: &str, size: f32, width: f32, max_lines: usize) -> Result<Self, ImageError> {
        let font = TextFont::with_size(size)?;
        let mut lines = Vec::new();
        for paragraph in text.lines() {
            // Spaces at the end and several of them in a row do not help below a photo.
            let words = paragraph.split_whitespace().map(|word| {
                let known = word.chars().filter(|character| font.has(*character));
                known.collect::<String>()
            });
            let mut line = String::new();
            for word in words.filter(|word| !word.is_empty()) {
                let longer = match line.is_empty() {
                    true => word.clone(),
                    false => format!("{line} {word}"),
                };
                if font.width(&longer) <= width {
                    line = longer;
                    continue;
                }
                if !line.is_empty() {
                    lines.push(std::mem::take(&mut line));
                }
                // A word that is too long for a line alone is broken anywhere.
                for character in word.chars() {
                    line.push(character);
                    if font.width(&line) > width && line.chars().count() > 1 {
                        line.pop();
                        lines.push(std::mem::replace(&mut line, character.to_string()));
                    }
                }
            }
            if !line.is_empty() {
                lines.push(line);
            }
        }
        if lines.len() > max_lines {
            lines.truncate(max_lines);
            if let Some(last) = lines.last_mut() {
                while !last.is_empty() && font.width(&format!("{last}…")) > width {
                    last.pop();
                }
                last.truncate(last.trim_end().len());
                last.push('…');
            }
        }
        Ok(Self { lines, size })
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    /// The height of one line for a size of the font.
    pub fn line_height(size: f32) -> f32 {
        size * LINE_HEIGHT
    }

    /// The height of all lines.
    pub fn height(&self) -> f32 {
        self.lines.len() as f32 * Self::line_height(self.size)
    }

    /// Black text on white, `top` below the upper edge. `scale` is how many pixels the unit of the text
    /// and of `top` has.
    pub fn draw(
        &self,
        [width, height]: [u32; 2],
        top: f32,
        scale: f32,
        is_centered: bool,
    ) -> Result<LinearImage, ImageError> {
        let white = image::Rgba32FImage::from_pixel(width, height, image::Rgba([1.0; 4]));
        let mut result = LinearImage::from_rgba32f(white);
        let font = TextFont::with_size(self.size * scale)?;
        let line_height = Self::line_height(self.size * scale);
        for (index, line) in self.lines.iter().enumerate() {
            let left = match is_centered {
                true => ((width as f32 - font.width(line)) / 2.0).max(0.0),
                false => 0.0,
            };
            let y = top * scale + index as f32 * line_height + (line_height - font.height()) / 2.0;
            font.draw(&mut result, line, [left, y], [0.0; 3], 1.0);
        }
        Ok(result)
    }
}

/// Whether a text has characters that [`TextBlock`] leaves out, for example Chinese ones.
pub fn has_unknown_characters(text: &str) -> bool {
    let is_unknown = |font: TextFont| {
        let mut visible = text.chars().filter(|it| !it.is_whitespace());
        visible.any(|character| !font.has(character))
    };
    TextFont::with_height(1.0).is_ok_and(is_unknown)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(text: &str, width: f32, max_lines: usize) -> Vec<String> {
        TextBlock::new(text, 10.0, width, max_lines).unwrap().lines
    }

    #[test]
    fn test_long_text_is_broken_between_words() {
        let text = "A wooden boat on the lake at dawn";
        assert_eq!(lines(text, 1000.0, 5), [text]);
        let broken = lines(text, 60.0, 9);
        assert!(broken.len() > 1, "{broken:?}");
        assert_eq!(broken.join(" "), text);
        let font = TextFont::with_size(10.0).unwrap();
        assert!(broken.iter().all(|line| font.width(line) <= 60.0));
    }

    #[test]
    fn test_too_much_text_ends_with_dots() {
        let broken = lines("A wooden boat on the lake at dawn", 60.0, 2);
        assert_eq!(broken.len(), 2);
        assert!(broken[1].ends_with('…'), "{broken:?}");
        let font = TextFont::with_size(10.0).unwrap();
        assert!(font.width(&broken[1]) <= 60.0);
    }

    #[test]
    fn test_paragraphs_and_long_words() {
        assert_eq!(
            lines("One\n\n  Two  three ", 1000.0, 5),
            ["One", "Two three"]
        );
        let broken = lines("DSC_0123456789_0123456789.NEF", 50.0, 9);
        assert!(broken.len() > 1);
        assert_eq!(broken.concat(), "DSC_0123456789_0123456789.NEF");
        assert!(lines(" \n ", 50.0, 9).is_empty());
        assert!(lines("Boat", 50.0, 0).is_empty());
    }

    #[test]
    fn test_characters_without_a_glyph_are_left_out() {
        assert!(!has_unknown_characters(
            "Größe, Łódź, Αθήνα, Київ – “2027”\n…"
        ));
        assert!(has_unknown_characters("東京 Tokyo"));
        assert_eq!(lines("東京 Tokyo", 1000.0, 2), ["Tokyo"]);
        assert!(lines("東京", 1000.0, 2).is_empty());
    }

    #[test]
    fn test_drawn_text_is_black_on_white() {
        let block = TextBlock::new("Boat", 10.0, 100.0, 1).unwrap();
        // The left and right edge of the dark pixels.
        let edges = |is_centered| {
            let image = block.draw([200, 30], 1.0, 2.0, is_centered).unwrap();
            assert_eq!(image.get(0, 0), [1.0; 4]);
            let is_dark = |x: &u32| (0..30).any(|y| image.get(*x, y)[0] < 0.2);
            let dark: Vec<_> = (0..200).filter(is_dark).collect();
            (dark[0], dark[dark.len() - 1])
        };
        assert!(edges(false).0 < 6);
        let (left, right) = edges(true);
        assert!(left.abs_diff(200 - right) < 6, "{left} {right}");
    }
}
