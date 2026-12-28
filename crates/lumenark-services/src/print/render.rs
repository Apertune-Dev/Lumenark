//! Rendering composed pages: photos placed on a paper-white raster.
//!
//! Each photo is rendered through the existing pipeline (render, resize,
//! sharpen) in linear light, then composited onto the page. The whole page
//! is color-converted once, when it is encoded for PDF or a printer.

use std::sync::Arc;

use lumenark_core::{EditGraph, ExportColor, OutputSharpening};
use lumenark_image::{LinearImage, Photo, Renderer, sharpen_for_export};

use crate::error::ServiceError;
use crate::print::layout::{LayoutTemplate, MM_PER_INCH, PageSetup, Placement, compute_placements};

/// One photo to print, with everything needed to render it.
#[derive(Clone)]
pub struct PrintPhoto {
    pub photo: Arc<Photo>,
    pub graph: EditGraph,
}

impl PrintPhoto {
    /// Pixel dimensions of the photo, for layout computation.
    pub fn dimensions(&self) -> (u32, u32) {
        let size = self.photo.size();
        (size[0], size[1])
    }
}

/// Settings for a print job.
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PrintSettings {
    pub setup: PageSetup,
    pub template: LayoutTemplate,
    /// Rasterization resolution of the page.
    pub dpi: f64,
    /// The output color space or printer profile.
    pub color: ExportColor,
    /// Print sharpening, applied at the placed pixel size.
    pub sharpening: Option<OutputSharpening>,
}

impl Default for PrintSettings {
    fn default() -> Self {
        Self {
            setup: PageSetup::default(),
            template: LayoutTemplate::default(),
            dpi: 300.0,
            color: ExportColor::default(),
            sharpening: None,
        }
    }
}

/// One rendered page, ready for PDF encoding or printer submission.
pub struct RenderedPage {
    /// The page raster in linear light, with paper white as the background.
    pub image: LinearImage,
    /// Physical width of the page in millimeters.
    pub width_mm: f64,
    /// Physical height of the page in millimeters.
    pub height_mm: f64,
    /// The resolution the page was rasterized at.
    pub dpi: f64,
}

/// Convert a rendered page to 8-bit RGB pixels in the output color space.
///
/// Encodes through PNG (lossless) to apply the color transform, then
/// decodes back to raw pixels. The result is ready for any print backend:
/// the IPP backend embeds it in a PDF, the GDI backend sends it as a DIB.
pub fn page_to_print_page(
    page: &RenderedPage,
    color: &ExportColor,
) -> Result<crate::print::backend::PrintPage, ServiceError> {
    use lumenark_core::ImageFormat;
    use lumenark_image::{BitDepth, EncodeOptions, Metadata, OutputColor, encode_image_to_memory};

    let output_color = OutputColor::new(color)?;
    let options = EncodeOptions {
        color: output_color,
        jpeg_quality: 100,
        is_lossless: true,
        bit_depth: BitDepth::Eight,
        is_hdr: false,
    };
    // PNG is lossless: the decoded pixels are exactly what the color
    // transform produced.
    let png = encode_image_to_memory(&page.image, &Metadata::default(), ImageFormat::Png, options)?;
    let decoded = image::load_from_memory(&png)
        .map_err(|e| ServiceError::PrintPdf(format!("PNG decode: {e}")))?
        .to_rgba8();

    // Drop the alpha channel: print pages are fully opaque.
    let mut pixels = Vec::with_capacity((decoded.width() * decoded.height() * 3) as usize);
    for pixel in decoded.pixels() {
        pixels.extend_from_slice(&pixel.0[..3]);
    }

    Ok(crate::print::backend::PrintPage {
        pixels,
        width: decoded.width(),
        height: decoded.height(),
        width_mm: page.width_mm,
        height_mm: page.height_mm,
        dpi: page.dpi,
    })
}

/// Convert millimeters to pixels at a given DPI.
fn mm_to_px(mm: f64, dpi: f64) -> u32 {
    (mm / MM_PER_INCH * dpi).round() as u32
}

/// Render all pages of a print job.
///
/// Photos are rendered at the pixel size their placement needs, sharpened,
/// and composited onto a paper-white page raster in linear light. Color
/// conversion happens once per page, when the page is encoded.
pub fn render_pages(
    settings: &PrintSettings,
    photos: &[PrintPhoto],
    renderer: &Renderer,
) -> Result<Vec<RenderedPage>, ServiceError> {
    let aspects: Vec<(u32, u32)> = photos.iter().map(|p| p.dimensions()).collect();
    let pages = compute_placements(&settings.template, &settings.setup, &aspects);
    let (page_w_mm, page_h_mm) = settings.setup.page_mm();
    let page_w_px = mm_to_px(page_w_mm, settings.dpi);
    let page_h_px = mm_to_px(page_h_mm, settings.dpi);

    let mut rendered = Vec::with_capacity(pages.len());
    for placements in &pages {
        let page = render_page(
            placements, photos, renderer, settings, page_w_px, page_h_px, page_w_mm, page_h_mm,
        )?;
        rendered.push(page);
    }
    Ok(rendered)
}

#[allow(clippy::too_many_arguments)]
fn render_page(
    placements: &[Placement],
    photos: &[PrintPhoto],
    renderer: &Renderer,
    settings: &PrintSettings,
    page_w_px: u32,
    page_h_px: u32,
    page_w_mm: f64,
    page_h_mm: f64,
) -> Result<RenderedPage, ServiceError> {
    // Paper white in linear light.
    let white =
        image::Rgba32FImage::from_pixel(page_w_px, page_h_px, image::Rgba([1.0, 1.0, 1.0, 1.0]));
    let mut page = LinearImage::from_rgba32f(white);

    for placement in placements {
        let Some(print_photo) = photos.get(placement.photo_index) else {
            continue;
        };
        let tile = render_placement(print_photo, placement, renderer, settings)?;
        let x = mm_to_px(placement.rect_mm[0], settings.dpi);
        let y = mm_to_px(placement.rect_mm[1], settings.dpi);
        page.copy_tile(&tile, [x, y]);
    }

    Ok(RenderedPage {
        image: page,
        width_mm: page_w_mm,
        height_mm: page_h_mm,
        dpi: settings.dpi,
    })
}

/// Render one photo at the pixel size its placement needs.
fn render_placement(
    print_photo: &PrintPhoto,
    placement: &Placement,
    renderer: &Renderer,
    settings: &PrintSettings,
) -> Result<LinearImage, ServiceError> {
    let target_w = mm_to_px(placement.rect_mm[2], settings.dpi).max(1);
    let target_h = mm_to_px(placement.rect_mm[3], settings.dpi).max(1);

    // Render at full resolution, then resize to the placement size.
    let mut image = renderer.render_full(&print_photo.photo, &print_photo.graph)?;

    // Resize to the exact target dimensions.
    let (src_w, src_h) = (image.width(), image.height());
    if src_w != target_w || src_h != target_h {
        image = resize_exact(&image, target_w, target_h);
    }

    if let Some(sharpening) = &settings.sharpening {
        sharpen_for_export(&mut image, sharpening);
    }

    // Apply the placement rotation (quarter turns clockwise).
    if placement.rotation > 0 {
        image = rotate_image(&image, placement.rotation);
    }

    Ok(image)
}

/// Resize to exact pixel dimensions, regardless of aspect ratio.
///
/// The layout engine has already computed the placement size to match the
/// photo's aspect ratio, so this should be a no-op in the common case. It
/// exists for rounding differences between mm and pixels.
fn resize_exact(image: &LinearImage, width: u32, height: u32) -> LinearImage {
    let rgba = image.to_rgba32f();
    let resized =
        image::imageops::resize(&rgba, width, height, image::imageops::FilterType::Lanczos3);
    LinearImage::from_rgba32f(resized)
}

/// Rotate an image by quarter turns clockwise.
fn rotate_image(image: &LinearImage, quarter_turns: u8) -> LinearImage {
    let rgba = image.to_rgba32f();
    let rotated = match quarter_turns % 4 {
        1 => image::imageops::rotate90(&rgba),
        2 => image::imageops::rotate180(&rgba),
        3 => image::imageops::rotate270(&rgba),
        _ => rgba,
    };
    LinearImage::from_rgba32f(rotated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mm_to_px() {
        assert_eq!(mm_to_px(25.4, 300.0), 300);
        assert_eq!(mm_to_px(210.0, 300.0), 2480);
        assert_eq!(mm_to_px(297.0, 300.0), 3508);
        assert_eq!(mm_to_px(0.0, 300.0), 0);
    }

    #[test]
    fn test_rotate_image() {
        // 2×1 image: red at (0,0), green at (1,0).
        let rgba = image::Rgba32FImage::from_fn(2, 1, |x, _| {
            if x == 0 {
                image::Rgba([1.0, 0.0, 0.0, 1.0])
            } else {
                image::Rgba([0.0, 1.0, 0.0, 1.0])
            }
        });
        let image = LinearImage::from_rgba32f(rgba);

        // 90° clockwise: the left edge goes to the top.
        // [R, G] → 1×2 with R at top, G below.
        let rotated = rotate_image(&image, 1);
        assert_eq!((rotated.width(), rotated.height()), (1, 2));
        assert_eq!(rotated.get(0, 0), [1.0, 0.0, 0.0, 1.0], "top is red");
        assert_eq!(rotated.get(0, 1), [0.0, 1.0, 0.0, 1.0], "bottom is green");

        // 180°: 2×1, green then red.
        let rotated = rotate_image(&image, 2);
        assert_eq!((rotated.width(), rotated.height()), (2, 1));
        assert_eq!(rotated.get(0, 0), [0.0, 1.0, 0.0, 1.0]);
        assert_eq!(rotated.get(1, 0), [1.0, 0.0, 0.0, 1.0]);

        // 4 quarter turns = identity.
        let rotated = rotate_image(&image, 4);
        assert_eq!((rotated.width(), rotated.height()), (2, 1));
        assert_eq!(rotated.get(0, 0), [1.0, 0.0, 0.0, 1.0]);
    }

    #[test]
    fn test_resize_exact() {
        let rgba = image::Rgba32FImage::from_pixel(100, 80, image::Rgba([0.5, 0.5, 0.5, 1.0]));
        let image = LinearImage::from_rgba32f(rgba);
        let resized = resize_exact(&image, 50, 40);
        assert_eq!((resized.width(), resized.height()), (50, 40));
        // Uniform color stays uniform.
        let pixel = resized.get(25, 20);
        assert!((pixel[0] - 0.5).abs() < 0.01);
    }

    #[test]
    fn test_render_page_composites_photo_on_white() {
        let renderer = Renderer::cpu();
        // A small red photo.
        let rgba = image::Rgba32FImage::from_pixel(40, 30, image::Rgba([1.0, 0.0, 0.0, 1.0]));
        let photo = Photo::new(LinearImage::from_rgba32f(rgba), None);
        let photos = vec![PrintPhoto {
            photo: Arc::new(photo),
            graph: EditGraph::new(lumenark_core::ImageId::new()),
        }];

        let settings = PrintSettings {
            dpi: 25.4, // 1 px per mm for easy math.
            ..PrintSettings::default()
        };

        let pages = render_pages(&settings, &photos, &renderer).unwrap();
        assert_eq!(pages.len(), 1);
        let page = &pages[0];

        // A4 at 25.4 DPI = 210×297 pixels.
        assert_eq!(page.image.width(), 210);
        assert_eq!(page.image.height(), 297);

        // The photo is placed somewhere; the corners of the page are white.
        let corner = page.image.get(0, 0);
        assert_eq!(corner, [1.0, 1.0, 1.0, 1.0], "corner is paper white");

        // The center should have the photo (red).
        let center = page.image.get(105, 148);
        assert!(center[0] > 0.9, "center has red photo: {center:?}");
    }
}
