//! Writing composed pages to a PDF file.
//!
//! Each rendered page is embedded as a JPEG in the output color space at its
//! physical size and with all of its pixels. The PDF works on every platform
//! without a printer.

use std::path::Path;

use lumenark_core::ExportColor;
use lumenark_image::OutputColor;

use printpdf::{
    ImageCompression, ImageOptimizationOptions, Mm, Op, PdfDocument, PdfPage, PdfSaveOptions,
    RawImage, RawImageData, RawImageFormat, XObjectTransform,
};

use crate::error::ServiceError;
use crate::print::backend::PrintPage;
use crate::print::render::{RenderedPage, page_to_print_page};

/// JPEG quality for page images in the PDF, from 0 to 1. High enough that prints look clean.
const JPEG_QUALITY: f32 = 0.95;

/// A PDF with these pages, which are RGB pixels in the output color space.
pub(super) fn pdf_bytes(pages: Vec<PrintPage>) -> Vec<u8> {
    let mut doc = PdfDocument::new("Lumenark Print");
    let mut pdf_pages = Vec::with_capacity(pages.len());
    for page in pages {
        let image_id = doc.add_image(&RawImage {
            pixels: RawImageData::U8(page.pixels),
            width: page.width as usize,
            height: page.height as usize,
            data_format: RawImageFormat::RGB8,
            tag: Vec::new(),
        });
        // Place the image at its natural size: the DPI turns pixels into
        // points, so the image fills the page exactly.
        let ops = vec![Op::UseXobject {
            id: image_id,
            transform: XObjectTransform {
                dpi: Some(page.dpi as f32),
                ..XObjectTransform::default()
            },
        }];
        pdf_pages.push(PdfPage::new(
            Mm(page.width_mm as f32),
            Mm(page.height_mm as f32),
            ops,
        ));
    }
    // The default would shrink every page to 2 MB, which is about 85 DPI for A4.
    let options = PdfSaveOptions {
        image_optimization: Some(ImageOptimizationOptions {
            quality: Some(JPEG_QUALITY),
            max_image_size: None,
            auto_optimize: Some(false),
            format: Some(ImageCompression::Jpeg),
            ..ImageOptimizationOptions::default()
        }),
        ..PdfSaveOptions::default()
    };
    doc.with_pages(pdf_pages).save(&options, &mut Vec::new())
}

/// Write rendered pages to a PDF file at `path`.
pub fn write_pdf(
    pages: &[RenderedPage],
    color: &ExportColor,
    path: &Path,
) -> Result<(), ServiceError> {
    let pages: Result<Vec<_>, _> = pages
        .iter()
        .map(|page| page_to_print_page(page, color))
        .collect();
    let mut file = pdf_bytes(pages?);
    if matches!(color, ExportColor::Profile(_))
        && let Some(profile) = OutputColor::new(color)?.icc_data()
    {
        file = with_profile(&file, profile).map_err(|e| ServiceError::PrintPdf(e.to_string()))?;
    }
    std::fs::write(path, file)?;
    Ok(())
}

/// Store the ICC profile of the pictures, so that other programs show and print the right colors.
/// `printpdf` cannot do this. Printers do not get it, because the numbers are already theirs.
fn with_profile(file: &[u8], profile: Vec<u8>) -> Result<Vec<u8>, lopdf::Error> {
    let mut document = lopdf::Document::load_mem(file)?;
    let profile = lopdf::Stream::new(lopdf::dictionary! { "N" => 3 }, profile);
    let profile = document.add_object(profile);
    for object in document.objects.values_mut() {
        if let Ok(stream) = object.as_stream_mut()
            && stream
                .dict
                .get(b"Subtype")
                .and_then(lopdf::Object::as_name)
                .ok()
                == Some(b"Image")
        {
            let color = vec!["ICCBased".into(), profile.into()];
            stream.dict.set("ColorSpace", color);
        }
    }
    let mut result = Vec::new();
    document.save_to(&mut result)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::{ColorSpace, PrinterProfile, RenderingIntent};
    use lumenark_image::LinearImage;

    fn test_page(width_mm: f64, height_mm: f64, dpi: f64) -> RenderedPage {
        let w_px = (width_mm / 25.4 * dpi) as u32;
        let h_px = (height_mm / 25.4 * dpi) as u32;
        let rgba = image::Rgba32FImage::from_pixel(w_px, h_px, image::Rgba([1.0, 1.0, 1.0, 1.0]));
        RenderedPage {
            image: LinearImage::from_rgba32f(rgba),
            width_mm,
            height_mm,
            dpi,
        }
    }

    #[test]
    fn test_write_pdf_single_page() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.pdf");
        let pages = vec![test_page(210.0, 297.0, 72.0)];
        let color = ExportColor::Standard(ColorSpace::Srgb);

        write_pdf(&pages, &color, &path).unwrap();

        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF"), "is a PDF file");
        assert!(bytes.len() > 500, "has content: {} bytes", bytes.len());
    }

    #[test]
    fn test_write_pdf_multiple_pages() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.pdf");
        let pages = vec![
            test_page(210.0, 297.0, 72.0),
            test_page(210.0, 297.0, 72.0),
            test_page(297.0, 210.0, 72.0),
        ];
        let color = ExportColor::Standard(ColorSpace::Srgb);

        write_pdf(&pages, &color, &path).unwrap();

        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        // Three JPEG images at 72 DPI A4 should produce a reasonably sized file.
        // Each page is 595×842 pixels of white, compressing to a small JPEG.
        assert!(bytes.len() > 1000, "has content: {} bytes", bytes.len());
        // The PDF trailer contains the page count.
        let content = String::from_utf8_lossy(&bytes);
        assert!(content.contains("/Count 3"), "has 3 pages in the page tree");
    }

    #[test]
    fn test_write_pdf_empty() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.pdf");
        let color = ExportColor::Standard(ColorSpace::Srgb);

        // Empty page list should still produce a valid (empty) PDF.
        write_pdf(&[], &color, &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF"));
    }

    /// The library for PDF files shrinks pictures if nobody stops it.
    #[test]
    fn test_pages_keep_all_pixels() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("test.pdf");
        let color = ExportColor::Standard(ColorSpace::Srgb);
        write_pdf(&[test_page(210.0, 297.0, 150.0)], &color, &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        let content = String::from_utf8_lossy(&bytes);
        assert!(content.contains("/Width 1240"), "all columns");
        assert!(content.contains("/Height 1753"), "all rows");
    }

    #[test]
    fn test_pages_have_the_size_of_the_paper() {
        let pages = [test_page(210.0, 297.0, 30.0), test_page(150.0, 100.0, 30.0)];
        let color = ExportColor::Standard(ColorSpace::Srgb);
        let pages = pages.iter().map(|page| page_to_print_page(page, &color));
        let pdf = pdf_bytes(pages.map(Result::unwrap).collect());
        let content = String::from_utf8_lossy(&pdf);
        let boxes = content.split("/MediaBox").skip(1).map(|rest| {
            let numbers = rest.trim_start().strip_prefix('[').unwrap();
            let numbers = numbers.split(']').next().unwrap().split_whitespace();
            numbers.map(|it| it.parse().unwrap()).collect::<Vec<f64>>()
        });
        let boxes: Vec<_> = boxes.collect();
        assert_eq!(boxes.len(), 2);
        // In points, of which an inch has 72.
        for (found, [width, height]) in boxes.iter().zip([[595.3, 841.9], [425.2, 283.5]]) {
            assert!((found[2] - width).abs() < 0.1, "{found:?}");
            assert!((found[3] - height).abs() < 0.1, "{found:?}");
        }
    }

    #[test]
    fn test_files_contain_the_profile_of_their_colors() {
        let folder = tempfile::tempdir().unwrap();
        let space = ExportColor::Standard(ColorSpace::AdobeRgb);
        let icc = OutputColor::new(&space).unwrap().icc_data().unwrap();
        let profile = folder.path().join("Paper.icc");
        std::fs::write(&profile, &icc).unwrap();
        let color = ExportColor::Profile(PrinterProfile {
            path: profile,
            intent: RenderingIntent::Perceptual,
            black_point_compensation: true,
        });
        let path = folder.path().join("test.pdf");
        write_pdf(&[test_page(210.0, 297.0, 30.0)], &color, &path).unwrap();

        let document = lopdf::Document::load(&path).unwrap();
        let streams = document
            .objects
            .values()
            .filter_map(|it| it.as_stream().ok());
        let is_image = |it: &&lopdf::Stream| it.dict.get(b"Width").is_ok();
        let images: Vec<_> = streams.filter(is_image).collect();
        assert_eq!(images.len(), 1);
        let space = images[0]
            .dict
            .get(b"ColorSpace")
            .unwrap()
            .as_array()
            .unwrap();
        assert_eq!(space[0].as_name().unwrap(), b"ICCBased");
        let (_, stored) = document.dereference(&space[1]).unwrap();
        assert!(stored.as_stream().unwrap().content == icc);
    }
}
