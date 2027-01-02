//! Where photos go on a page. Pure geometry, no I/O.
//!
//! All measurements are in millimeters. The origin is the top-left corner
//! of the paper; x increases to the right, y increases downward. A
//! placement's rotation is in quarter turns clockwise.

use serde::{Deserialize, Serialize};

/// Millimeters per inch, for converting to pixels at a given DPI.
pub const MM_PER_INCH: f64 = 25.4;

/// A paper size in millimeters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PaperSize {
    /// Width in millimeters, before orientation is applied.
    pub width_mm: f64,
    /// Height in millimeters, before orientation is applied.
    pub height_mm: f64,
}

impl PaperSize {
    pub const A4: Self = Self {
        width_mm: 210.0,
        height_mm: 297.0,
    };
    pub const A3: Self = Self {
        width_mm: 297.0,
        height_mm: 420.0,
    };
    pub const LETTER: Self = Self {
        width_mm: 215.9,
        height_mm: 279.4,
    };
    pub const LEGAL: Self = Self {
        width_mm: 215.9,
        height_mm: 355.6,
    };

    /// The built-in paper sizes, for the settings panel.
    pub const BUILT_IN: [(&'static str, Self); 4] = [
        ("A4", Self::A4),
        ("A3", Self::A3),
        ("Letter", Self::LETTER),
        ("Legal", Self::LEGAL),
    ];
}

/// Which way the paper is held.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Orientation {
    #[default]
    Portrait,
    Landscape,
}

/// The complete setup of a page: paper, orientation, and margins.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PageSetup {
    pub paper: PaperSize,
    pub orientation: Orientation,
    /// Margins in millimeters: top, right, bottom, left.
    pub margins_mm: [f64; 4],
}

impl Default for PageSetup {
    fn default() -> Self {
        Self {
            paper: PaperSize::A4,
            orientation: Orientation::Portrait,
            margins_mm: [10.0; 4],
        }
    }
}

impl PageSetup {
    /// The paper dimensions after orientation, in millimeters. The orientation decides which side is
    /// longer, also for paper that is wider than high.
    pub fn page_mm(&self) -> (f64, f64) {
        let PaperSize {
            width_mm,
            height_mm,
        } = self.paper;
        let (short, long) = (width_mm.min(height_mm), width_mm.max(height_mm));
        match self.orientation {
            Orientation::Portrait => (short, long),
            Orientation::Landscape => (long, short),
        }
    }

    /// The printable area: the page minus margins.
    ///
    /// Returns `None` if the margins leave no printable area.
    pub fn printable_mm(&self) -> Option<(f64, f64, f64, f64)> {
        let (page_w, page_h) = self.page_mm();
        let [top, right, bottom, left] = self.margins_mm;
        let width = page_w - left - right;
        let height = page_h - top - bottom;
        (width > 0.0 && height > 0.0).then_some((left, top, width, height))
    }
}

/// Where one photo lands on the page.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placement {
    /// Index into the photos list.
    pub photo_index: usize,
    /// Position and size in millimeters from the top-left: [x, y, width, height].
    pub rect_mm: [f64; 4],
    /// Quarter turns clockwise, from 0 to 3.
    pub rotation: u8,
    /// The place for text below the photo, like `rect_mm`. It is turned like the photo, so for a
    /// turned photo it is at the left.
    pub caption_mm: Option<[f64; 4]>,
}

/// Where a photo sits within its area when it does not fill it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Alignment {
    #[default]
    Center,
    TopLeft,
}

/// What is printed below a photo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CaptionText {
    Title,
    Caption,
    FileName,
}

impl CaptionText {
    pub const ALL: [Self; 3] = [Self::Title, Self::Caption, Self::FileName];
}

/// Text below a photo.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CaptionOptions {
    pub text: CaptionText,
    /// Size of the font in points, of which an inch has 72.
    pub size_pt: f64,
}

impl CaptionOptions {
    /// With the usual size.
    pub fn new(text: CaptionText) -> Self {
        Self {
            text,
            size_pt: 10.0,
        }
    }
}

/// Options for the Single Image layout.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SingleImageOptions {
    /// Whether to rotate the photo 90° when that fits the page better.
    pub rotate_to_fit: bool,
    pub alignment: Alignment,
    /// Text below the photo. Presets of older versions do not have it.
    #[serde(default)]
    pub caption: Option<CaptionOptions>,
}

impl Default for SingleImageOptions {
    fn default() -> Self {
        Self {
            rotate_to_fit: true,
            alignment: Alignment::Center,
            caption: None,
        }
    }
}

/// Options for the Contact Sheet layout.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct ContactSheetOptions {
    pub rows: u32,
    pub columns: u32,
    /// Gap between cells in millimeters.
    pub spacing_mm: f64,
    /// Whether a single photo repeats in every cell.
    pub repeat_single: bool,
}

impl Default for ContactSheetOptions {
    fn default() -> Self {
        Self {
            rows: 3,
            columns: 3,
            spacing_mm: 5.0,
            repeat_single: false,
        }
    }
}

/// A standard photo print size in millimeters.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PhotoSize {
    pub width_mm: f64,
    pub height_mm: f64,
}

impl PhotoSize {
    /// Standard photo sizes offered for picture packages.
    pub const STANDARD: [(&'static str, Self); 6] = [
        (
            "10×15 cm",
            Self {
                width_mm: 100.0,
                height_mm: 150.0,
            },
        ),
        (
            "13×18 cm",
            Self {
                width_mm: 130.0,
                height_mm: 180.0,
            },
        ),
        (
            "15×20 cm",
            Self {
                width_mm: 150.0,
                height_mm: 200.0,
            },
        ),
        (
            "20×25 cm",
            Self {
                width_mm: 200.0,
                height_mm: 250.0,
            },
        ),
        (
            "20×30 cm",
            Self {
                width_mm: 200.0,
                height_mm: 300.0,
            },
        ),
        (
            "30×40 cm",
            Self {
                width_mm: 300.0,
                height_mm: 400.0,
            },
        ),
    ];
}

/// Options for the Picture Package layout.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PicturePackageOptions {
    /// The cell sizes to arrange on the page, with how many of each.
    pub cells: Vec<(PhotoSize, u32)>,
    /// Gap between cells in millimeters.
    pub spacing_mm: f64,
}

impl Default for PicturePackageOptions {
    fn default() -> Self {
        Self {
            cells: vec![
                (
                    PhotoSize {
                        width_mm: 100.0,
                        height_mm: 150.0,
                    },
                    1,
                ),
                (
                    PhotoSize {
                        width_mm: 50.0,
                        height_mm: 75.0,
                    },
                    2,
                ),
            ],
            spacing_mm: 5.0,
        }
    }
}

/// A layout template with its options.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LayoutTemplate {
    SingleImage(SingleImageOptions),
    ContactSheet(ContactSheetOptions),
    PicturePackage(PicturePackageOptions),
}

impl Default for LayoutTemplate {
    fn default() -> Self {
        Self::SingleImage(SingleImageOptions::default())
    }
}

/// Compute the placements for each page.
///
/// `photo_aspects` holds the (width, height) in pixels of each photo; only
/// the aspect ratio matters. `caption_height` returns how much room in millimeters the text below
/// a photo needs, from its index, and the width and height that it can have at most. Returns one
/// list of placements per page.
pub fn compute_placements(
    template: &LayoutTemplate,
    setup: &PageSetup,
    photo_aspects: &[(u32, u32)],
    caption_height: &dyn Fn(usize, [f64; 2]) -> f64,
) -> Vec<Vec<Placement>> {
    let Some((area_x, area_y, area_w, area_h)) = setup.printable_mm() else {
        return Vec::new();
    };
    match template {
        LayoutTemplate::SingleImage(options) => photo_aspects
            .iter()
            .enumerate()
            .map(|(index, &(w, h))| {
                let area = [area_x, area_y, area_w, area_h];
                let height = |most: [f64; 2]| caption_height(index, most);
                vec![single_image_placement(index, (w, h), options, area, height)]
            })
            .collect(),
        LayoutTemplate::ContactSheet(options) => {
            contact_sheet_placements(options, photo_aspects, area_x, area_y, area_w, area_h)
        }
        LayoutTemplate::PicturePackage(options) => {
            picture_package_placements(options, photo_aspects, area_x, area_y, area_w, area_h)
        }
    }
}

/// Scale a photo of `photo_w` × `photo_h` to fit within `area_w` × `area_h`,
/// keeping its aspect ratio. Returns the scaled (width, height).
fn scale_to_fit(photo_w: f64, photo_h: f64, area_w: f64, area_h: f64) -> (f64, f64) {
    if photo_w <= 0.0 || photo_h <= 0.0 {
        return (0.0, 0.0);
    }
    let scale = (area_w / photo_w).min(area_h / photo_h);
    (photo_w * scale, photo_h * scale)
}

/// Where the top-left corner of a scaled photo goes within its area.
fn align_origin(
    alignment: Alignment,
    area_x: f64,
    area_y: f64,
    area_w: f64,
    area_h: f64,
    photo_w: f64,
    photo_h: f64,
) -> (f64, f64) {
    match alignment {
        Alignment::Center => (
            area_x + (area_w - photo_w) / 2.0,
            area_y + (area_h - photo_h) / 2.0,
        ),
        Alignment::TopLeft => (area_x, area_y),
    }
}

/// How much of the printable area text below a photo can have at most.
const MOST_CAPTION: f64 = 1.0 / 3.0;

/// One photo on one page, scaled to fit the printable area together with the text below it.
fn single_image_placement(
    photo_index: usize,
    (photo_w, photo_h): (u32, u32),
    options: &SingleImageOptions,
    [area_x, area_y, area_w, area_h]: [f64; 4],
    caption_height: impl Fn([f64; 2]) -> f64,
) -> Placement {
    // The size of the photo and the height of its text in an area in which the photo is upright.
    let fit = |width: f64, height: f64| {
        let most = height * MOST_CAPTION;
        let caption = caption_height([width, most]).clamp(0.0, most);
        let (w, h) = scale_to_fit(photo_w as f64, photo_h as f64, width, height - caption);
        (w, h, caption)
    };
    // Try both orientations and pick the one that gives the larger result.
    let normal = fit(area_w, area_h);
    let turned = fit(area_h, area_w);
    let is_turned = options.rotate_to_fit && turned.0 * turned.1 > normal.0 * normal.1;
    if !is_turned {
        let (w, h, caption) = normal;
        let (_, y) = align_origin(
            options.alignment,
            area_x,
            area_y,
            area_w,
            area_h,
            w,
            h + caption,
        );
        let (x, _) = align_origin(options.alignment, area_x, area_y, area_w, area_h, w, h);
        return Placement {
            photo_index,
            rect_mm: [x, y, w, h],
            rotation: 0,
            caption_mm: (caption > 0.0).then_some([area_x, y + h, area_w, caption]),
        };
    }
    // The bottom of the photo is at the left, and the text as well.
    let (long, short, caption) = turned;
    let (x, y) = align_origin(
        options.alignment,
        area_x,
        area_y,
        area_w,
        area_h,
        short + caption,
        long,
    );
    Placement {
        photo_index,
        rect_mm: [x + caption, y, short, long],
        rotation: 1,
        caption_mm: (caption > 0.0).then_some([x, area_y, caption, area_h]),
    }
}

/// A grid of photos, flowing across pages when there are more photos than cells.
fn contact_sheet_placements(
    options: &ContactSheetOptions,
    photo_aspects: &[(u32, u32)],
    area_x: f64,
    area_y: f64,
    area_w: f64,
    area_h: f64,
) -> Vec<Vec<Placement>> {
    let cells_per_page = (options.rows * options.columns) as usize;
    if cells_per_page == 0 || photo_aspects.is_empty() {
        return Vec::new();
    }
    let gap = options.spacing_mm;
    let cell_w =
        (area_w - gap * (options.columns.saturating_sub(1)) as f64) / options.columns as f64;
    let cell_h = (area_h - gap * (options.rows.saturating_sub(1)) as f64) / options.rows as f64;
    if cell_w <= 0.0 || cell_h <= 0.0 {
        return Vec::new();
    }

    // When repeating a single photo, every cell shows photo 0.
    let effective: Vec<(usize, u32, u32)> = if options.repeat_single && photo_aspects.len() == 1 {
        (0..cells_per_page)
            .map(|_| (0, photo_aspects[0].0, photo_aspects[0].1))
            .collect()
    } else {
        photo_aspects
            .iter()
            .enumerate()
            .map(|(i, &(w, h))| (i, w, h))
            .collect()
    };

    effective
        .chunks(cells_per_page)
        .map(|chunk| {
            chunk
                .iter()
                .enumerate()
                .map(|(cell, &(photo_index, pw, ph))| {
                    let row = cell as u32 / options.columns;
                    let col = cell as u32 % options.columns;
                    let cell_x = area_x + col as f64 * (cell_w + gap);
                    let cell_y = area_y + row as f64 * (cell_h + gap);
                    let (w, h) = scale_to_fit(pw as f64, ph as f64, cell_w, cell_h);
                    let (x, y) =
                        align_origin(Alignment::Center, cell_x, cell_y, cell_w, cell_h, w, h);
                    Placement {
                        photo_index,
                        rect_mm: [x, y, w, h],
                        rotation: 0,
                        caption_mm: None,
                    }
                })
                .collect()
        })
        .collect()
}

/// One photo repeated in several sizes, arranged in rows on the page.
fn picture_package_placements(
    options: &PicturePackageOptions,
    photo_aspects: &[(u32, u32)],
    area_x: f64,
    area_y: f64,
    area_w: f64,
    area_h: f64,
) -> Vec<Vec<Placement>> {
    let Some(&(first_w, first_h)) = photo_aspects.first() else {
        return Vec::new();
    };
    let gap = options.spacing_mm;
    let aspect = first_w as f64 / first_h as f64;

    // Expand the cells: each (size, count) becomes `count` individual cells.
    // Each cell's dimensions are adjusted to the photo's aspect ratio, then
    // scaled down if they exceed the printable area.
    let mut cells: Vec<(f64, f64)> = Vec::new();
    for (size, count) in &options.cells {
        for _ in 0..*count {
            // Fit the standard size to the photo's aspect ratio.
            let (mut w, mut h) = if aspect >= 1.0 {
                // Landscape photo: width is the long side.
                let w = size.width_mm.max(size.height_mm);
                (w, w / aspect)
            } else {
                // Portrait photo: height is the long side.
                let h = size.width_mm.max(size.height_mm);
                (h * aspect, h)
            };
            // Scale down if the cell exceeds the printable area.
            if w > area_w || h > area_h {
                let scale = (area_w / w).min(area_h / h);
                w *= scale;
                h *= scale;
            }
            cells.push((w, h));
        }
    }

    // Sort largest first for a natural arrangement.
    cells.sort_by(|a, b| {
        (b.0 * b.1)
            .partial_cmp(&(a.0 * a.1))
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    // Arrange in rows: fill each row left to right, then start a new row.
    let mut pages = Vec::new();
    let mut current_page = Vec::new();
    let mut row_y = area_y;
    let mut row_height: f64 = 0.0;
    let mut cursor_x = area_x;

    for &(cell_w, cell_h) in &cells {
        // Wrap to a new row if this cell does not fit.
        if cursor_x + cell_w > area_x + area_w && cursor_x > area_x {
            cursor_x = area_x;
            row_y += row_height + gap;
            row_height = 0.0;
        }
        // Wrap to a new page if this row does not fit.
        if row_y + cell_h > area_y + area_h && !current_page.is_empty() {
            pages.push(std::mem::take(&mut current_page));
            row_y = area_y;
            row_height = 0.0;
            cursor_x = area_x;
        }
        current_page.push(Placement {
            photo_index: 0,
            rect_mm: [cursor_x, row_y, cell_w, cell_h],
            rotation: 0,
            caption_mm: None,
        });
        cursor_x += cell_w + gap;
        row_height = row_height.max(cell_h);
    }
    if !current_page.is_empty() {
        pages.push(current_page);
    }
    pages
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Without text below the photos.
    fn compute_placements(
        template: &LayoutTemplate,
        setup: &PageSetup,
        photo_aspects: &[(u32, u32)],
    ) -> Vec<Vec<Placement>> {
        super::compute_placements(template, setup, photo_aspects, &|_, _| 0.0)
    }

    const LANDSCAPE: (u32, u32) = (6000, 4000); // 3:2 landscape
    const PORTRAIT: (u32, u32) = (4000, 6000); // 2:3 portrait
    const SQUARE: (u32, u32) = (4000, 4000);

    fn a4_portrait() -> PageSetup {
        PageSetup::default()
    }

    #[test]
    fn test_page_and_printable_area() {
        let setup = a4_portrait();
        assert_eq!(setup.page_mm(), (210.0, 297.0));
        let (x, y, w, h) = setup.printable_mm().unwrap();
        assert_eq!((x, y), (10.0, 10.0));
        assert_eq!((w, h), (190.0, 277.0));

        let landscape = PageSetup {
            orientation: Orientation::Landscape,
            ..setup
        };
        assert_eq!(landscape.page_mm(), (297.0, 210.0));
        let (_, _, w, h) = landscape.printable_mm().unwrap();
        assert_eq!((w, h), (277.0, 190.0));

        // Somebody entered the longer side as the width.
        let mut wide = landscape;
        wide.paper = PaperSize {
            width_mm: 200.0,
            height_mm: 150.0,
        };
        assert_eq!(wide.page_mm(), (200.0, 150.0));
        wide.orientation = Orientation::Portrait;
        assert_eq!(wide.page_mm(), (150.0, 200.0));
    }

    #[test]
    fn test_margins_too_large_leave_no_area() {
        let setup = PageSetup {
            margins_mm: [200.0; 4],
            ..PageSetup::default()
        };
        assert_eq!(setup.printable_mm(), None);
        assert!(compute_placements(&LayoutTemplate::default(), &setup, &[LANDSCAPE]).is_empty());
    }

    #[test]
    fn test_single_image_landscape_on_portrait() {
        let setup = a4_portrait();
        let template = LayoutTemplate::SingleImage(SingleImageOptions {
            rotate_to_fit: false,
            alignment: Alignment::Center,
            caption: None,
        });
        let pages = compute_placements(&template, &setup, &[LANDSCAPE]);
        assert_eq!(pages.len(), 1);
        let p = pages[0][0];
        // 3:2 landscape in a 190×277 area: width-limited.
        // 190 / 3 * 2 = 126.67 height.
        assert!(
            (p.rect_mm[2] - 190.0).abs() < 0.01,
            "width: {}",
            p.rect_mm[2]
        );
        assert!(
            (p.rect_mm[3] - 126.67).abs() < 0.1,
            "height: {}",
            p.rect_mm[3]
        );
        // Centered vertically.
        assert!((p.rect_mm[0] - 10.0).abs() < 0.01);
        assert!(p.rect_mm[1] > 10.0, "should be centered vertically");
        assert_eq!(p.rotation, 0);
    }

    #[test]
    fn test_single_image_rotate_to_fit() {
        let setup = a4_portrait();
        let template = LayoutTemplate::SingleImage(SingleImageOptions {
            rotate_to_fit: true,
            alignment: Alignment::Center,
            caption: None,
        });
        // A landscape photo on a portrait page: rotating gives a larger result
        // because the page is taller than wide.
        let pages = compute_placements(&template, &setup, &[LANDSCAPE]);
        let p = pages[0][0];
        // Without rotation: 190 × 126.67 (width-limited).
        // With rotation: the photo becomes 2:3 portrait, fits 190×277 better.
        // Rotated: 2:3 in 190×277 → height-limited: 277 * 2/3 = 184.67 wide, 277 tall.
        // Area: 190*126.67 = 24067 vs 184.67*277 = 51153. Rotation wins.
        assert_eq!(p.rotation, 1, "should rotate to fit better");
        assert!(p.rect_mm[3] > 200.0, "rotated height: {}", p.rect_mm[3]);
    }

    #[test]
    fn test_single_image_no_rotate_when_portrait_matches() {
        let setup = a4_portrait();
        let template = LayoutTemplate::SingleImage(SingleImageOptions {
            rotate_to_fit: true,
            alignment: Alignment::Center,
            caption: None,
        });
        // A portrait photo on a portrait page: no rotation needed.
        let pages = compute_placements(&template, &setup, &[PORTRAIT]);
        let p = pages[0][0];
        assert_eq!(p.rotation, 0);
    }

    #[test]
    fn test_single_image_top_left_alignment() {
        let setup = a4_portrait();
        let template = LayoutTemplate::SingleImage(SingleImageOptions {
            rotate_to_fit: false,
            alignment: Alignment::TopLeft,
            caption: None,
        });
        let pages = compute_placements(&template, &setup, &[LANDSCAPE]);
        let p = pages[0][0];
        assert_eq!(p.rect_mm[0], 10.0);
        assert_eq!(p.rect_mm[1], 10.0);
    }

    #[test]
    fn test_single_image_multiple_photos_one_page_each() {
        let setup = a4_portrait();
        let pages = compute_placements(
            &LayoutTemplate::default(),
            &setup,
            &[LANDSCAPE, PORTRAIT, SQUARE],
        );
        assert_eq!(pages.len(), 3);
        assert_eq!(pages[0][0].photo_index, 0);
        assert_eq!(pages[1][0].photo_index, 1);
        assert_eq!(pages[2][0].photo_index, 2);
    }

    #[test]
    fn test_contact_sheet_basic() {
        let setup = a4_portrait();
        let template = LayoutTemplate::ContactSheet(ContactSheetOptions {
            rows: 2,
            columns: 2,
            spacing_mm: 5.0,
            repeat_single: false,
        });
        let photos = [LANDSCAPE, LANDSCAPE, LANDSCAPE, LANDSCAPE];
        let pages = compute_placements(&template, &setup, &photos);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].len(), 4);
        // Cells flow left to right, top to bottom.
        let p0 = pages[0][0];
        let p1 = pages[0][1];
        let p2 = pages[0][2];
        assert!(p0.rect_mm[0] < p1.rect_mm[0], "second cell is to the right");
        assert!(p0.rect_mm[1] < p2.rect_mm[1], "third cell is below");
        assert_eq!(p0.photo_index, 0);
        assert_eq!(p1.photo_index, 1);
    }

    #[test]
    fn test_contact_sheet_multiple_pages() {
        let setup = a4_portrait();
        let template = LayoutTemplate::ContactSheet(ContactSheetOptions {
            rows: 2,
            columns: 2,
            spacing_mm: 5.0,
            repeat_single: false,
        });
        // 5 photos in a 2×2 grid = 2 pages (4 + 1).
        let photos = [LANDSCAPE; 5];
        let pages = compute_placements(&template, &setup, &photos);
        assert_eq!(pages.len(), 2);
        assert_eq!(pages[0].len(), 4);
        assert_eq!(pages[1].len(), 1);
        assert_eq!(pages[1][0].photo_index, 4);
    }

    #[test]
    fn test_contact_sheet_repeat_single() {
        let setup = a4_portrait();
        let template = LayoutTemplate::ContactSheet(ContactSheetOptions {
            rows: 2,
            columns: 2,
            spacing_mm: 5.0,
            repeat_single: true,
        });
        let pages = compute_placements(&template, &setup, &[PORTRAIT]);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].len(), 4);
        for p in &pages[0] {
            assert_eq!(p.photo_index, 0, "every cell shows the same photo");
        }
    }

    #[test]
    fn test_contact_sheet_zero_cells() {
        let setup = a4_portrait();
        let template = LayoutTemplate::ContactSheet(ContactSheetOptions {
            rows: 0,
            columns: 0,
            spacing_mm: 0.0,
            repeat_single: false,
        });
        assert!(compute_placements(&template, &setup, &[LANDSCAPE]).is_empty());
    }

    #[test]
    fn test_picture_package_basic() {
        let setup = a4_portrait();
        let template = LayoutTemplate::PicturePackage(PicturePackageOptions::default());
        let pages = compute_placements(&template, &setup, &[PORTRAIT]);
        assert_eq!(pages.len(), 1, "default package fits on one A4 page");
        // 1 large + 2 small = 3 placements, all of photo 0.
        assert_eq!(pages[0].len(), 3);
        for p in &pages[0] {
            assert_eq!(p.photo_index, 0);
        }
        // All placements are within the printable area.
        let (_, _, area_w, area_h) = setup.printable_mm().unwrap();
        for p in &pages[0] {
            assert!(p.rect_mm[0] >= 10.0 - 0.01);
            assert!(p.rect_mm[1] >= 10.0 - 0.01);
            assert!(p.rect_mm[0] + p.rect_mm[2] <= 10.0 + area_w + 0.01);
            assert!(p.rect_mm[1] + p.rect_mm[3] <= 10.0 + area_h + 0.01);
        }
    }

    #[test]
    fn test_picture_package_oversized_cells_are_scaled_down() {
        let setup = a4_portrait();
        // A cell much larger than the printable area.
        let template = LayoutTemplate::PicturePackage(PicturePackageOptions {
            cells: vec![(
                PhotoSize {
                    width_mm: 500.0,
                    height_mm: 500.0,
                },
                1,
            )],
            spacing_mm: 5.0,
        });
        let pages = compute_placements(&template, &setup, &[PORTRAIT]);
        assert_eq!(pages.len(), 1);
        assert_eq!(pages[0].len(), 1);
        let p = pages[0][0];
        let (_, _, area_w, area_h) = setup.printable_mm().unwrap();
        assert!(p.rect_mm[2] <= area_w + 0.01, "width {} fits", p.rect_mm[2]);
        assert!(
            p.rect_mm[3] <= area_h + 0.01,
            "height {} fits",
            p.rect_mm[3]
        );
    }

    #[test]
    fn test_picture_package_empty_photos() {
        let setup = a4_portrait();
        assert!(
            compute_placements(
                &LayoutTemplate::PicturePackage(PicturePackageOptions::default()),
                &setup,
                &[]
            )
            .is_empty()
        );
    }

    #[test]
    fn test_empty_photos_produces_no_pages() {
        let setup = a4_portrait();
        assert!(compute_placements(&LayoutTemplate::default(), &setup, &[]).is_empty());
        assert!(
            compute_placements(
                &LayoutTemplate::ContactSheet(ContactSheetOptions::default()),
                &setup,
                &[]
            )
            .is_empty()
        );
    }

    #[test]
    fn test_scale_to_fit_edge_cases() {
        assert_eq!(scale_to_fit(0.0, 100.0, 50.0, 50.0), (0.0, 0.0));
        assert_eq!(scale_to_fit(100.0, 0.0, 50.0, 50.0), (0.0, 0.0));
        // Exactly fits.
        let (w, h) = scale_to_fit(100.0, 100.0, 100.0, 100.0);
        assert_eq!((w, h), (100.0, 100.0));
        // Larger photo scales down.
        let (w, h) = scale_to_fit(200.0, 100.0, 100.0, 100.0);
        assert_eq!((w, h), (100.0, 50.0));
    }

    /// One photo on A4 with 20 mm of text, so the printable area is 190 × 277 mm at (10, 10).
    fn with_caption(photo: (u32, u32), rotate_to_fit: bool, alignment: Alignment) -> Placement {
        let template = LayoutTemplate::SingleImage(SingleImageOptions {
            rotate_to_fit,
            alignment,
            caption: Some(CaptionOptions::new(CaptionText::Title)),
        });
        let pages = super::compute_placements(&template, &a4_portrait(), &[photo], &|_, _| 20.0);
        pages[0][0]
    }

    fn assert_near(actual: [f64; 4], expected: [f64; 4]) {
        let is_near = actual
            .iter()
            .zip(expected)
            .all(|(a, b)| (a - b).abs() < 0.01);
        assert!(is_near, "{actual:?} is not {expected:?}");
    }

    #[test]
    fn test_caption_is_directly_below_the_photo() {
        let placement = with_caption(LANDSCAPE, false, Alignment::Center);
        // 190 × 126.67 mm and 20 mm of text, together in the middle of the page.
        let top = 10.0 + (277.0 - 146.667) / 2.0;
        assert_near(placement.rect_mm, [10.0, top, 190.0, 126.667]);
        let caption = placement.caption_mm.unwrap();
        assert_near(caption, [10.0, top + 126.667, 190.0, 20.0]);
    }

    #[test]
    fn test_photo_leaves_room_for_the_caption() {
        // Without text, this photo has the full height.
        let placement = with_caption((1000, 4000), true, Alignment::Center);
        assert_near(placement.rect_mm, [72.875, 10.0, 64.25, 257.0]);
        assert_near(placement.caption_mm.unwrap(), [10.0, 267.0, 190.0, 20.0]);
    }

    #[test]
    fn test_caption_of_a_turned_photo_is_turned_as_well() {
        // Turned clockwise, the lower edge of the photo is at the left.
        let placement = with_caption(LANDSCAPE, true, Alignment::Center);
        assert_eq!(placement.rotation, 1);
        assert_near(placement.rect_mm, [30.0, 21.0, 170.0, 255.0]);
        assert_near(placement.caption_mm.unwrap(), [10.0, 10.0, 20.0, 277.0]);
        let placement = with_caption(LANDSCAPE, true, Alignment::TopLeft);
        assert_near(placement.rect_mm, [30.0, 10.0, 170.0, 255.0]);
        assert_near(placement.caption_mm.unwrap(), [10.0, 10.0, 20.0, 277.0]);
    }

    #[test]
    fn test_long_captions_leave_most_of_the_page_to_the_photo() {
        let template = LayoutTemplate::default();
        let setup = a4_portrait();
        let pages =
            super::compute_placements(&template, &setup, &[PORTRAIT], &|_, [_, most]| most * 5.0);
        assert!((pages[0][0].caption_mm.unwrap()[3] - 277.0 / 3.0).abs() < 0.01);
    }
}
