//! Rendering composed pages: photos placed on a paper-white raster.
//!
//! Each photo is rendered through the existing pipeline (render, resize,
//! sharpen) in linear light, then composited onto the page. The whole page
//! is color-converted once, when it is encoded for PDF or a printer.

use std::sync::Arc;

use lumenark_core::{EditGraph, ExportColor, ImageRef, OutputSharpening};
use lumenark_image::{
    LinearImage, Photo, Renderer, TextBlock, has_unknown_characters, sharpen_for_export,
};

use crate::develop::PhotoNetworks;
use crate::error::ServiceError;
use crate::export::enlarge::{check_network, enlarge_to, largest_possible};
use crate::print::job::PrintProgress;
use crate::print::layout::{
    Alignment, CaptionOptions, CaptionText, LayoutTemplate, MM_PER_INCH, PageSetup, Placement,
    SingleImageOptions, compute_placements,
};

/// The network doubles the size at most twice.
const MOST_ENLARGEMENT: u32 = 4;

/// Between a photo and the text below it, in millimeters.
const CAPTION_GAP_MM: f64 = 1.5;

/// The texts of a photo that can be printed below it. Empty if it has none.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PrintTexts {
    pub title: String,
    pub caption: String,
    pub file_name: String,
}

impl PrintTexts {
    pub fn of(image: &ImageRef) -> Self {
        let text = |text: &Option<String>| text.clone().unwrap_or_default();
        Self {
            title: text(&image.description.title),
            caption: text(&image.description.caption),
            file_name: image.filename.clone(),
        }
    }

    fn get(&self, text: CaptionText) -> &str {
        match text {
            CaptionText::Title => &self.title,
            CaptionText::Caption => &self.caption,
            CaptionText::FileName => &self.file_name,
        }
    }
}

/// One photo to print, with everything needed to render it.
#[derive(Clone)]
pub struct PrintPhoto {
    pub photo: Arc<Photo>,
    pub graph: EditGraph,
    /// What must happen to the photo first, unless `photo` shows it already.
    pub networks: Option<PhotoNetworks>,
    pub texts: PrintTexts,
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
/// The result is ready for any print backend: the IPP backend embeds it in a PDF, the GDI backend
/// sends it as a DIB.
pub fn page_to_print_page(
    page: &RenderedPage,
    color: &ExportColor,
) -> Result<crate::print::backend::PrintPage, ServiceError> {
    let color = lumenark_image::OutputColor::new(color)?;
    Ok(crate::print::backend::PrintPage {
        pixels: lumenark_image::encode_rgb_pixels(&page.image, &color)?,
        width: page.image.width(),
        height: page.image.height(),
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

/// The text below photos, if the layout has it.
fn caption_options(settings: &PrintSettings) -> Option<(CaptionOptions, Alignment)> {
    match settings.template {
        LayoutTemplate::SingleImage(SingleImageOptions {
            caption: Some(caption),
            alignment,
            ..
        }) => Some((caption, alignment)),
        _ => None,
    }
}

/// The text below a photo in lines that fit into this width and height. All sizes are in millimeters.
fn caption_block(
    photo: &PrintPhoto,
    options: CaptionOptions,
    [width, height]: [f64; 2],
) -> Result<TextBlock, ServiceError> {
    let size = (options.size_pt / 72.0 * MM_PER_INCH) as f32;
    let line_height = f64::from(TextBlock::line_height(size));
    // A height that was made for some lines must be enough for them in spite of rounding.
    let lines = ((height - CAPTION_GAP_MM) / line_height + 0.01).max(0.0) as usize;
    let text = photo.texts.get(options.text);
    Ok(TextBlock::new(text, size, width as f32, lines)?)
}

/// Where the photos and the texts below them go, for each page.
pub fn print_placements(settings: &PrintSettings, photos: &[PrintPhoto]) -> Vec<Vec<Placement>> {
    let sizes: Vec<_> = photos.iter().map(PrintPhoto::dimensions).collect();
    let options = caption_options(settings);
    let caption_height = |index: usize, most: [f64; 2]| {
        let (Some((options, _)), Some(photo)) = (options, photos.get(index)) else {
            return 0.0;
        };
        match caption_block(photo, options, most) {
            Ok(block) if !block.is_empty() => CAPTION_GAP_MM + f64::from(block.height()),
            _ => 0.0,
        }
    };
    compute_placements(&settings.template, &settings.setup, &sizes, &caption_height)
}

/// What the user should know about the texts below photos before printing.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CaptionCheck {
    /// How many photos do not have the chosen text.
    pub without_text: usize,
    /// How many have characters that the font does not have, so that they are left out.
    pub with_unknown_characters: usize,
    /// How many have a text of which not even one line fits on the page.
    pub without_room: usize,
}

/// Check the texts below photos. Nothing is wrong if the layout has none.
pub fn check_captions(settings: &PrintSettings, photos: &[PrintPhoto]) -> CaptionCheck {
    let Some((options, _)) = caption_options(settings) else {
        return CaptionCheck::default();
    };
    let count = |is_counted: fn(&str) -> bool| {
        let texts = photos.iter().map(|photo| photo.texts.get(options.text));
        texts.filter(|text| is_counted(text)).count()
    };
    let placements = print_placements(settings, photos);
    let is_left_out = |placement: &&Placement| {
        let photo = photos.get(placement.photo_index);
        let size = [f64::MAX, f64::from(u16::MAX)];
        let block = photo.and_then(|photo| caption_block(photo, options, size).ok());
        placement.caption_mm.is_none() && block.is_some_and(|block| !block.is_empty())
    };
    CaptionCheck {
        without_room: placements.iter().flatten().filter(is_left_out).count(),
        without_text: count(|text| text.trim().is_empty()),
        with_unknown_characters: count(has_unknown_characters),
    }
}

/// How many of the photos have fewer pixels than their print, so that a network can enlarge them.
pub fn photos_to_enlarge(settings: &PrintSettings, photos: &[PrintPhoto]) -> usize {
    let pages = print_placements(settings, photos);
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
    let pages = print_placements(settings, photos);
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
            // The photo goes over it if they touch because of rounding.
            if let Some((caption, position)) = self.placed_caption(placement)? {
                page.copy_tile(&caption, position);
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

    /// The text below a photo, and where its corner is in pixels.
    fn placed_caption(
        &self,
        placement: &Placement,
    ) -> Result<Option<(LinearImage, [u32; 2])>, ServiceError> {
        let Some((options, alignment)) = caption_options(self.settings) else {
            return Ok(None);
        };
        let Some([x, y, width, height]) = placement.caption_mm else {
            return Ok(None);
        };
        // The size before it is turned.
        let [width, height] = match placement.rotation % 2 {
            1 => [height, width],
            _ => [width, height],
        };
        let dpi = self.settings.dpi;
        let photo = &self.photos[placement.photo_index];
        let image = caption_block(photo, options, [width, height])?.draw(
            [mm_to_px(width, dpi).max(1), mm_to_px(height, dpi).max(1)],
            CAPTION_GAP_MM as f32,
            (dpi / MM_PER_INCH) as f32,
            alignment == Alignment::Center,
        )?;
        let image = rotate_image(&image, placement.rotation);
        Ok(Some((image, [mm_to_px(x, dpi), mm_to_px(y, dpi)])))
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
        // The edits of a photo can ask for it as well.
        let enlargement = print_photo.graph.enlargement;
        let times = if self.settings.enlarges {
            Some(MOST_ENLARGEMENT)
        } else {
            enlargement.map(|enlargement| enlargement.times)
        };
        let size = self.sizes[index].filter(|_| times.is_some());
        let size = size.filter(|size| is_too_small(print_photo.dimensions(), *size));
        // How much of the progress of this photo comes before its edits.
        let share = if size.is_some() { 0.3 } else { 1.0 };
        let mut photo = Arc::clone(&print_photo.photo);
        let mut first = 0.0;
        if let Some(networks) = print_photo.networks.clone() {
            let on_progress = |done| progress.set_part(done * share);
            photo = networks.run_while(self.renderer, &on_progress)?;
            first = share;
        }
        let mut image = self.renderer.render_full(&photo, &print_photo.graph)?;
        if let Some(((width, height), times)) = size.zip(times) {
            if let Some(enlargement) = enlargement {
                check_network(enlargement)?;
            }
            let is_asked = self.settings.enlarges;
            // The usual interpolation does the rest.
            if let Some(size) = network_size(image.dimensions(), (width, height), times, is_asked) {
                let on_progress = |done| progress.set_part(first + done * (1.0 - first));
                image = enlarge_to(&image, size, &on_progress)?.0;
            }
        }
        progress.finish_photo();
        Ok(image)
    }
}

/// The size that the network gives a photo which needs `wanted` pixels on the page. `None` if it cannot add any.
fn network_size(
    old: (u32, u32),
    wanted: (u32, u32),
    times: u32,
    is_asked: bool,
) -> Option<(u32, u32)> {
    let size = (wanted.0.min(old.0 * times), wanted.1.min(old.1 * times));
    if is_asked {
        return Some(size);
    }
    // Nobody asked for it on this page, so a very large one is printed all the same.
    Some(largest_possible(size)).filter(|size| is_too_small(old, *size))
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
            networks: None,
            texts: PrintTexts::default(),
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
            networks: None,
            texts: PrintTexts::default(),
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
        let mut photos = [halves(25, 50)];
        // How much the middle of the edge changes from one pixel to the next.
        let steepest = |settings: &PrintSettings, photos: &[PrintPhoto]| {
            let progress = PrintProgress::default();
            let pages = render_pages(settings, photos, &Renderer::cpu(), &progress).unwrap();
            assert_eq!(progress.photos(), (1, 1));
            let light = |x| pages[0].image.get(x, 100)[0];
            (30..70)
                .map(|x| light(x + 1) - light(x))
                .fold(0.0, f32::max)
        };
        let without = steepest(&settings, &photos);
        settings.enlarges = true;
        let with = steepest(&settings, &photos);
        assert!(with > without * 1.2, "{with} {without}");
        // The edits can ask for it as well.
        settings.enlarges = false;
        photos[0].graph.enlargement = Some(lumenark_core::Enlargement {
            times: 4,
            ..Default::default()
        });
        assert_eq!(steepest(&settings, &photos), with);
    }

    #[test]
    fn test_very_large_prints_need_no_other_setting() {
        let (photo, page) = ((5504, 8256), (19_866, 29_799));
        assert_eq!(
            network_size(photo, (6000, 9000), 4, false),
            Some((6000, 9000))
        );
        assert_eq!(network_size(photo, page, 2, false), Some((11_008, 16_512)));
        let (width, height) = network_size(photo, page, 4, false).unwrap();
        assert!(width > 16_000 && u64::from(width) * u64::from(height) <= 400_000_000);
        // The print fails with a message if its own setting asks for too much.
        assert_eq!(network_size(photo, page, 4, true), Some(page));
        // The photo has as many pixels as the network may give it.
        assert_eq!(
            network_size((20_000, 20_000), (30_000, 30_000), 4, false),
            None
        );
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

    /// A photo in one color, so that only text is black.
    fn grey(width: u32, height: u32) -> PrintPhoto {
        let rgba =
            image::Rgba32FImage::from_pixel(width, height, image::Rgba([0.5, 0.5, 0.5, 1.0]));
        PrintPhoto {
            photo: Arc::new(Photo::new(LinearImage::from_rgba32f(rgba), None)),
            ..halves(1, 1)
        }
    }

    /// 100 DPI on a page of 100 × 200 mm, with one photo that is upright without a turn.
    fn page_with_title(photo: PrintPhoto, title: &str) -> RenderedPage {
        let mut settings = small_page();
        settings.dpi = 100.0;
        settings.template = LayoutTemplate::SingleImage(SingleImageOptions {
            caption: Some(CaptionOptions::new(CaptionText::Title)),
            ..SingleImageOptions::default()
        });
        let mut photo = photo;
        photo.texts.title = title.to_string();
        let mut pages = render_preview(&settings, &[photo], &Renderer::cpu()).unwrap();
        pages.remove(0)
    }

    /// The columns and rows with black pixels.
    fn black_area(page: &RenderedPage) -> Option<[u32; 4]> {
        let mut area: Option<[u32; 4]> = None;
        for y in 0..page.image.height() {
            for x in 0..page.image.width() {
                if page.image.get(x, y)[0] < 0.05 {
                    let [left, top, right, bottom] = area.unwrap_or([x, y, x, y]);
                    area = Some([left.min(x), top, right.max(x), bottom.max(y)]);
                }
            }
        }
        area
    }

    #[test]
    fn test_title_is_printed_below_the_photo() {
        let page = page_with_title(grey(60, 80), "Boat");
        let [left, top, right, bottom] = black_area(&page).unwrap();
        // The photo ends at about 166 of 200 mm.
        let (width, height) = page.image.dimensions();
        assert!(
            top > height * 80 / 100 && bottom < height * 9 / 10,
            "{top} {bottom}"
        );
        // In the middle, and wider than high.
        assert!(left.abs_diff(width - right) < 6, "{left} {right}");
        assert!(right - left > bottom - top);
        // The pixel above the text is the photo, so it was not covered.
        assert!(page.image.get(5, height * 75 / 100)[0] < 0.7);
    }

    #[test]
    fn test_title_of_a_turned_photo_is_read_like_the_photo() {
        let page = page_with_title(grey(80, 40), "Boat");
        let [left, top, right, bottom] = black_area(&page).unwrap();
        // At the left edge, which is below the photo when the page is turned.
        assert!(right < 30, "{right}");
        assert!(bottom - top > right - left);
        assert!(
            top.abs_diff(page.image.height() - bottom) < 6,
            "{top} {bottom}"
        );
    }

    #[test]
    fn test_photos_without_a_title_have_the_whole_page() {
        let page = page_with_title(grey(40, 80), " ");
        assert_eq!(black_area(&page), None);
        let (width, height) = page.image.dimensions();
        assert!(page.image.get(width - 2, height - 2)[0] < 0.7);
    }

    #[test]
    fn test_captions_that_need_attention_are_counted() {
        let mut settings = small_page();
        let mut photos = vec![halves(4, 4); 3];
        photos[0].texts.title = "Boat".to_string();
        photos[1].texts.title = "東京".to_string();
        assert_eq!(check_captions(&settings, &photos), CaptionCheck::default());
        settings.template = LayoutTemplate::SingleImage(SingleImageOptions {
            caption: Some(CaptionOptions::new(CaptionText::Title)),
            ..SingleImageOptions::default()
        });
        let check = check_captions(&settings, &photos);
        assert_eq!((check.without_text, check.with_unknown_characters), (1, 1));
    }

    #[test]
    fn test_pages_get_the_colors_of_the_profile() {
        use image::ImageDecoder;
        use lumenark_core::{ColorSpace, ImageFormat, PrinterProfile, RenderingIntent};
        use lumenark_image::{BitDepth, EncodeOptions, Metadata, OutputColor};

        // The profile of a color space that is larger than sRGB, as a file of the user.
        let space = ExportColor::Standard(ColorSpace::AdobeRgb);
        let options = EncodeOptions {
            color: OutputColor::new(&space).unwrap(),
            jpeg_quality: 100,
            is_lossless: true,
            bit_depth: BitDepth::Eight,
            is_hdr: false,
        };
        let image = LinearImage::new(1, 1);
        let format = ImageFormat::Png;
        let png =
            lumenark_image::encode_image_to_memory(&image, &Metadata::default(), format, options);
        let png = std::io::Cursor::new(png.unwrap());
        let mut decoder = image::codecs::png::PngDecoder::new(png).unwrap();
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("Paper.icc");
        std::fs::write(&path, decoder.icc_profile().unwrap().unwrap()).unwrap();

        let green = image::Rgba32FImage::from_pixel(4, 4, image::Rgba([0.0, 0.5, 0.0, 1.0]));
        let page = RenderedPage {
            image: LinearImage::from_rgba32f(green),
            width_mm: 4.0,
            height_mm: 4.0,
            dpi: MM_PER_INCH,
        };
        let pixel = |color: &ExportColor| {
            let page = page_to_print_page(&page, color).unwrap();
            [page.pixels[0], page.pixels[1], page.pixels[2]]
        };
        let profile = ExportColor::Profile(PrinterProfile {
            path,
            intent: RenderingIntent::RelativeColorimetric,
            black_point_compensation: true,
        });
        let [printed, expected] = [pixel(&profile), pixel(&space)];
        let is_near = |(a, b): (&u8, &u8)| a.abs_diff(*b) <= 1;
        assert!(
            printed.iter().zip(&expected).all(is_near),
            "{printed:?} {expected:?}"
        );
        assert!(printed[0].abs_diff(pixel(&ExportColor::default())[0]) > 20);
    }

    #[test]
    fn test_captions_without_room() {
        let mut settings = small_page();
        let caption = CaptionOptions {
            text: CaptionText::Title,
            size_pt: 48.0,
        };
        settings.template = LayoutTemplate::SingleImage(SingleImageOptions {
            caption: Some(caption),
            ..SingleImageOptions::default()
        });
        let mut photo = grey(40, 60);
        photo.texts.title = "Boat".to_string();
        let photos = [photo, grey(40, 60)];
        assert_eq!(check_captions(&settings, &photos).without_room, 0);
        // A third of the height is too little for one line.
        settings.setup.paper.width_mm = 40.0;
        settings.setup.paper.height_mm = 50.0;
        assert_eq!(check_captions(&settings, &photos).without_room, 1);
        // Only a tenth of a millimeter is between the margins.
        settings.setup.paper.width_mm = 40.1;
        settings.setup.paper.height_mm = 200.0;
        settings.setup.margins_mm = [0.0, 20.0, 0.0, 20.0];
        settings.dpi = 72.0;
        assert!(render_preview(&settings, &photos, &Renderer::cpu()).is_ok());
    }
}
