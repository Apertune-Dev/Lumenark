//! Writing composed pages to a PDF file.
//!
//! Each rendered page is encoded as a JPEG in the output color space and
//! embedded at its physical size. The PDF works on every platform without
//! a printer.

use std::path::Path;

use lumenark_core::ImageFormat;
use lumenark_image::{EncodeOptions, Metadata, OutputColor, encode_image_to_memory};
use printpdf::{Mm, Op, PdfDocument, PdfPage, PdfSaveOptions, RawImage, XObjectTransform};

use crate::error::ServiceError;
use crate::print::render::RenderedPage;

/// JPEG quality for page images in the PDF. High enough that prints look
/// clean; the page is rasterized at the print DPI already.
const PDF_JPEG_QUALITY: u8 = 92;

/// Render pages into PDF bytes.
///
/// Each page is embedded as a JPEG at its physical size. The `color` is the
/// output color space or printer profile the pages are encoded in.
pub fn pdf_bytes(
    pages: &[RenderedPage],
    color: &lumenark_core::ExportColor,
) -> Result<Vec<u8>, ServiceError> {
    let output_color = OutputColor::new(color)?;
    let mut doc = PdfDocument::new("Lumenark Print");
    let mut pdf_pages = Vec::with_capacity(pages.len());

    for page in pages {
        // Encode the page raster as a JPEG in the output color space.
        let options = EncodeOptions {
            color: output_color.clone(),
            jpeg_quality: PDF_JPEG_QUALITY,
            is_lossless: false,
            bit_depth: lumenark_image::BitDepth::Eight,
            is_hdr: false,
        };
        let jpeg_bytes = encode_image_to_memory(
            &page.image,
            &Metadata::default(),
            ImageFormat::Jpeg,
            options,
        )?;

        // Decode for printpdf and add to the document resources.
        let mut warnings = Vec::new();
        let image = RawImage::decode_from_bytes(&jpeg_bytes, &mut warnings)
            .map_err(|e| ServiceError::PrintPdf(e.to_string()))?;
        let image_id = doc.add_image(&image);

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

    Ok(doc
        .with_pages(pdf_pages)
        .save(&PdfSaveOptions::default(), &mut Vec::new()))
}

/// Write rendered pages to a PDF file at `path`.
pub fn write_pdf(
    pages: &[RenderedPage],
    color: &lumenark_core::ExportColor,
    path: &Path,
) -> Result<(), ServiceError> {
    let bytes = pdf_bytes(pages, color)?;
    std::fs::write(path, bytes)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lumenark_core::{ColorSpace, ExportColor};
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
}
