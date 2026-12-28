//! Rendering composed pages: photos placed on a paper-white raster.
//!
//! Each photo is rendered through the existing pipeline (render, resize,
//! sharpen) in linear light, then composited onto the page. The whole page
//! is color-converted once, when it is encoded for PDF or a printer.

use std::sync::Arc;

use lumenark_core::{EditGraph, ExportColor, OutputSharpening};
use lumenark_image::{LinearImage, Photo, Renderer, sharpen_for_export};

use crate::develop::DenoiseJob;
use crate::error::ServiceError;
use crate::export::enlarge::enlarge_to;
use crate::print::job::PrintProgress;
use crate::print::layout::{LayoutTemplate, MM_PER_INCH, PageSetup, Placement, compute_placements};

/// The network doubles the size at most twice.
const MOST_ENLARGEMENT: u32 = 4;

/// One photo to print, with everything needed to render it.
#[derive(Clone)]
pub struct PrintPhoto {
    pub photo: Arc<Photo>,
    pub graph: EditGraph,
    /// What must happen to the photo first, unless `photo` has no noise already.
    pub denoise: Option<DenoiseJob>,
}

impl PrintPhoto {
    /// Width and height in pixels with the crop, for layout computation.
    pub fn dimensions(&self) -> (u32, u32) {
        self.graph.geometry.output_size(self.photo.size()).into()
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
    /// Whether a network enlarges photos that have fewer pixels than their print, instead of the
    /// usual interpolation. Presets of older versions do not have it.
    #[serde(default)]
    pub enlarges: bool,
}

impl Default for PrintSettings {
    fn default() -> Self {
        Self {
            setup: PageSetup::default(),
            template: LayoutTemplate::default(),
            dpi: 300.0,
            color: ExportColor::default(),
            sharpening: None,
            enlarges: false,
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

/// The size of a placed photo in pixels, before it is turned.
fn photo_px(placement: &Placement, dpi: f64) -> (u32, u32) {
    let [_, _, width, height] = placement.rect_mm;
    let (width, height) = (mm_to_px(width, dpi).max(1), mm_to_px(height, dpi).max(1));
    if placement.rotation % 2 == 1 {
        (height, width)
    } else {
        (width, height)
    }
}

/// Whether a photo of this size has too few pixels to be printed with `wanted`. One pixel is only rounding.
fn is_too_small((width, height): (u32, u32), wanted: (u32, u32)) -> bool {
    wanted.0 > width + 1 || wanted.1 > height + 1
}

/// The largest size in pixels that each photo is printed with. `None` for photos that are on no page.
fn largest_sizes(pages: &[Vec<Placement>], photos: usize, dpi: f64) -> Vec<Option<(u32, u32)>> {
    let mut sizes = vec![None; photos];
    for placement in pages.iter().flatten() {
        if let Some(largest) = sizes.get_mut(placement.photo_index) {
            *largest = (*largest).max(Some(photo_px(placement, dpi)));
        }
    }
    sizes
}

fn pages_of(settings: &PrintSettings, photos: &[PrintPhoto]) -> Vec<Vec<Placement>> {
    let sizes: Vec<_> = photos.iter().map(PrintPhoto::dimensions).collect();
    compute_placements(&settings.template, &settings.setup, &sizes)
}

/// How many of the photos have fewer pixels than their print, so that a network can enlarge them.
pub fn photos_to_enlarge(settings: &PrintSettings, photos: &[PrintPhoto]) -> usize {
    let pages = pages_of(settings, photos);
    let sizes = largest_sizes(&pages, photos.len(), settings.dpi);
    let is_enlarged = |(photo, size): &(&PrintPhoto, Option<(u32, u32)>)| {
        size.is_some_and(|size| is_too_small(photo.dimensions(), size))
    };
    photos.iter().zip(sizes).filter(is_enlarged).count()
}

/// Render all pages at the resolution of the settings for the screen, without the slow networks.
pub fn render_preview(
    settings: &PrintSettings,
    photos: &[PrintPhoto],
    renderer: &Renderer,
) -> Result<Vec<RenderedPage>, ServiceError> {
    render_all(settings, photos, renderer, None)
}

/// Render all pages of a print job. This can take minutes if photos are enlarged or lose their
/// noise.
///
/// Photos are rendered at the pixel size their placement needs, sharpened,
/// and composited onto a paper-white page raster in linear light. Color
/// conversion happens once per page, when the page is encoded.
pub fn render_pages(
    settings: &PrintSettings,
    photos: &[PrintPhoto],
    renderer: &Renderer,
    progress: &PrintProgress,
) -> Result<Vec<RenderedPage>, ServiceError> {
    render_all(settings, photos, renderer, Some(progress))
}

/// Without `progress`, the pages are only a preview.
fn render_all(
    settings: &PrintSettings,
    photos: &[PrintPhoto],
    renderer: &Renderer,
    progress: Option<&PrintProgress>,
) -> Result<Vec<RenderedPage>, ServiceError> {
    let pages = pages_of(settings, photos);
    let sizes = largest_sizes(&pages, photos.len(), settings.dpi);
    if let Some(progress) = progress {
        progress.start(sizes.iter().flatten().count());
    }
    let mut composer = Composer {
        settings,
        photos,
        sizes,
        renderer,
        progress,
        current: None,
    };
    pages.iter().map(|page| composer.page(page)).collect()
}

/// Puts photos on pages.
struct Composer<'a> {
    settings: &'a PrintSettings,
    photos: &'a [PrintPhoto],
    /// The largest size of each photo.
    sizes: Vec<Option<(u32, u32)>>,
    renderer: &'a Renderer,
    /// `None` for a preview.
    progress: Option<&'a PrintProgress>,
    /// The photo that was placed last, by its index. Layouts repeat a photo without others in between.
    current: Option<(usize, LinearImage)>,
}

impl Composer<'_> {
    fn page(&mut self, placements: &[Placement]) -> Result<RenderedPage, ServiceError> {
        let dpi = self.settings.dpi;
        let (width_mm, height_mm) = self.settings.setup.page_mm();
        // Paper white in linear light.
        let white = image::Rgba32FImage::from_pixel(
            mm_to_px(width_mm, dpi),
            mm_to_px(height_mm, dpi),
            image::Rgba([1.0, 1.0, 1.0, 1.0]),
        );
        let mut page = LinearImage::from_rgba32f(white);
        for placement in placements {
            if placement.photo_index >= self.photos.len() {
                continue;
            }
            let tile = self.placed_photo(placement)?;
            let [x, y, _, _] = placement.rect_mm;
            page.copy_tile(&tile, [mm_to_px(x, dpi), mm_to_px(y, dpi)]);
        }
        Ok(RenderedPage {
            image: page,
            width_mm,
            height_mm,
            dpi,
        })
    }

    /// One photo at the pixel size and rotation that its placement needs.
    fn placed_photo(&mut self, placement: &Placement) -> Result<LinearImage, ServiceError> {
        let index = placement.photo_index;
        let photo = match self.current.take() {
            Some((current, photo)) if current == index => photo,
            // The one before is not needed any more, so its memory is free by now.
            _ => self.finished_photo(index)?,
        };
        let (width, height) = photo_px(placement, self.settings.dpi);
        let mut image = resize_exact(&photo, width, height);
        self.current = Some((index, photo));
        if let Some(sharpening) = &self.settings.sharpening {
            sharpen_for_export(&mut image, sharpening);
        }
        // Quarter turns clockwise.
        if placement.rotation > 0 {
            image = rotate_image(&image, placement.rotation);
        }
        Ok(image)
    }

    /// A photo with its edits, and enlarged if the settings ask for it.
    fn finished_photo(&self, index: usize) -> Result<LinearImage, ServiceError> {
        let print_photo = &self.photos[index];
        let Some(progress) = self.progress else {
            return Ok(self
                .renderer
                .render_full(&print_photo.photo, &print_photo.graph)?);
        };
        if progress.is_cancelled() {
            return Err(ServiceError::Cancelled);
        }
        let size = self.sizes[index].filter(|_| self.settings.enlarges);
        let size = size.filter(|size| is_too_small(print_photo.dimensions(), *size));
        // How much of the progress of this photo is the removal of noise.
        let share = if size.is_some() { 0.3 } else { 1.0 };
        let mut photo = Arc::clone(&print_photo.photo);
        let mut first = 0.0;
        if let Some(job) = print_photo.denoise.clone() {
            let on_progress = |done| progress.set_part(done * share);
            photo = job.run_while(self.renderer, &on_progress)?.into_photo();
            first = share;
        }
        let mut image = self.renderer.render_full(&photo, &print_photo.graph)?;
        if let Some((width, height)) = size {
            // The usual interpolation does the rest.
            let (old_width, old_height) = image.dimensions();
            let size = (
                width.min(old_width * MOST_ENLARGEMENT),
                height.min(old_height * MOST_ENLARGEMENT),
            );
            let on_progress = |done| progress.set_part(first + done * (1.0 - first));
            image = enlarge_to(&image, size, &on_progress)?;
        }
        progress.finish_photo();
        Ok(image)
    }
}

/// Resize to exact pixel dimensions, regardless of aspect ratio.
///
/// The layout engine has already computed the placement size to match the
/// photo's aspect ratio, except for rounding differences between mm and pixels.
fn resize_exact(image: &LinearImage, width: u32, height: u32) -> LinearImage {
    if image.dimensions() == (width, height) {
        return image.clone();
    }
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
            denoise: None,
        }];

        let settings = PrintSettings {
            dpi: 25.4, // 1 px per mm for easy math.
            ..PrintSettings::default()
        };

        let pages = render_preview(&settings, &photos, &renderer).unwrap();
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

    /// A photo with a dark left and a light right half.
    fn halves(width: u32, height: u32) -> PrintPhoto {
        let rgba = image::Rgba32FImage::from_fn(width, height, |x, _| {
            let light = if x < width / 2 { 0.1 } else { 0.6 };
            image::Rgba([light, light, light, 1.0])
        });
        PrintPhoto {
            photo: Arc::new(Photo::new(LinearImage::from_rgba32f(rgba), None)),
            graph: EditGraph::new(lumenark_core::ImageId::new()),
            denoise: None,
        }
    }

    /// One pixel for each millimeter of a page of 100 × 200 mm without margins.
    fn small_page() -> PrintSettings {
        PrintSettings {
            setup: PageSetup {
                paper: crate::print::PaperSize {
                    width_mm: 100.0,
                    height_mm: 200.0,
                },
                margins_mm: [0.0; 4],
                ..PageSetup::default()
            },
            dpi: MM_PER_INCH,
            ..PrintSettings::default()
        }
    }

    #[test]
    fn test_photos_that_are_turned_keep_their_shape() {
        let pages = render_preview(&small_page(), &[halves(80, 40)], &Renderer::cpu()).unwrap();
        // It fills the page. Its left side is at the top.
        for (x, y, light) in [(5, 5, 0.1), (95, 90, 0.1), (5, 110, 0.6), (95, 195, 0.6)] {
            let pixel = pages[0].image.get(x, y);
            assert!((pixel[0] - light).abs() < 0.02, "{x} {y} {pixel:?}");
        }
    }

    #[test]
    fn test_cropped_photos_keep_their_shape() {
        let mut photo = halves(80, 80);
        photo.graph.geometry.size = [0.5, 1.0];
        assert_eq!(photo.dimensions(), (40, 80));
        let pages = render_preview(&small_page(), &[photo], &Renderer::cpu()).unwrap();
        // The whole page, although the photo without its crop is a square.
        for (x, y) in [(2, 2), (97, 197)] {
            assert!(pages[0].image.get(x, y)[0] < 0.7, "{x} {y}");
        }
    }

    #[test]
    fn test_only_small_photos_are_enlarged() {
        let mut settings = small_page();
        let photos = [halves(50, 100), halves(100, 200), halves(99, 199)];
        assert_eq!(photos_to_enlarge(&settings, &photos), 1);
        settings.dpi *= 2.0;
        assert_eq!(photos_to_enlarge(&settings, &photos), 3);
    }

    #[test]
    fn test_enlarged_photos_have_sharper_edges() {
        let mut settings = small_page();
        let photos = [halves(25, 50)];
        // How much the middle of the edge changes from one pixel to the next.
        let steepest = |settings: &PrintSettings| {
            let progress = PrintProgress::default();
            let pages = render_pages(settings, &photos, &Renderer::cpu(), &progress).unwrap();
            assert_eq!(progress.photos(), (1, 1));
            let light = |x| pages[0].image.get(x, 100)[0];
            (30..70)
                .map(|x| light(x + 1) - light(x))
                .fold(0.0, f32::max)
        };
        let without = steepest(&settings);
        settings.enlarges = true;
        let with = steepest(&settings);
        assert!(with > without * 1.2, "{with} {without}");
    }

    #[test]
    fn test_repeated_photos_are_enlarged_once() {
        let settings = PrintSettings {
            template: LayoutTemplate::PicturePackage(Default::default()),
            enlarges: true,
            ..small_page()
        };
        let progress = PrintProgress::default();
        let pages =
            render_pages(&settings, &[halves(20, 30)], &Renderer::cpu(), &progress).unwrap();
        assert!(!pages.is_empty());
        assert_eq!(progress.photos(), (1, 1));
    }

    #[test]
    fn test_stopping() {
        let progress = PrintProgress::default();
        progress.cancel();
        let photos = [halves(20, 40)];
        let result = render_pages(&small_page(), &photos, &Renderer::cpu(), &progress);
        assert!(matches!(result, Err(ServiceError::Cancelled)));
    }
}
