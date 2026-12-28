//! IPP backend for Linux and macOS, talking to the local CUPS server.
//!
//! Uses the pure-Rust `ipp` crate with its blocking client (ureq). No
//! libcups is linked. The CUPS server is at `ipp://localhost:631/`.
//!
//! Pages arrive as raw RGB pixels and are embedded into a PDF before
//! submission, since `application/pdf` is the most widely supported
//! document format for IPP print jobs.

use ipp::attribute::{IppAttribute, IppAttributeName};
use ipp::model::DelimiterTag;
use ipp::operation::PrintJob as IppPrintJob;
use ipp::operation::builder::IppOperationBuilder;
use ipp::payload::IppPayload;
use ipp::prelude::{IppClient, IppValue, Uri};
use printpdf::{Mm, Op, PdfDocument, PdfPage, PdfSaveOptions, RawImage, XObjectTransform};

use super::{PrintBackend, PrintError, PrintJob, PrintPage, PrinterInfo};

/// JPEG quality for page images embedded in the PDF sent to the printer.
const PDF_JPEG_QUALITY: u8 = 92;

/// The IPP backend: printer discovery and job submission via CUPS.
pub struct IppBackend {
    /// The CUPS server URI, without a trailing printer path.
    server_uri: Uri,
}

impl IppBackend {
    pub fn new() -> Self {
        Self {
            server_uri: Uri::from_static("ipp://localhost:631/"),
        }
    }

    /// A backend pointing at a different server, for tests.
    #[cfg(test)]
    fn with_server_uri(uri: &str) -> Self {
        Self {
            server_uri: uri.parse().expect("valid test URI"),
        }
    }
}

impl Default for IppBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl PrintBackend for IppBackend {
    fn printers(&self) -> Result<Vec<PrinterInfo>, PrintError> {
        let client = IppClient::new(self.server_uri.clone());
        let cups = IppOperationBuilder::cups();
        let operation = cups.get_printers();
        let response = client
            .send(operation)
            .map_err(|e| PrintError::ServerUnreachable(e.to_string()))?;

        if !response.header().status_code().is_success() {
            return Err(PrintError::ServerUnreachable(format!(
                "CUPS returned {:?}",
                response.header().status_code()
            )));
        }

        let mut printers = Vec::new();
        // CUPS-Get-Printers returns one PrinterAttributes group per printer.
        for group in response
            .attributes()
            .groups_of(DelimiterTag::PrinterAttributes)
        {
            let mut name = None;
            let mut uri = None;
            for attribute in group.attributes() {
                match attribute.name().as_str() {
                    "printer-name" => {
                        name = Some(value_string(attribute.value()));
                    }
                    "printer-uri-supported" => {
                        // Take the first (usually ipp://) URI.
                        if uri.is_none() {
                            uri = Some(value_string(attribute.value()));
                        }
                    }
                    "printer-is-accepting-jobs" => {
                        // Skip printers that are not accepting jobs.
                        if let IppValue::Boolean(false) = attribute.value() {
                            name = None;
                            break;
                        }
                    }
                    _ => {}
                }
            }
            if let (Some(name), Some(uri)) = (name, uri) {
                printers.push(PrinterInfo {
                    name,
                    uri,
                    is_default: false,
                });
            }
        }

        if printers.is_empty() {
            return Err(PrintError::NoPrinters);
        }
        Ok(printers)
    }

    fn submit(&self, job: &PrintJob) -> Result<(), PrintError> {
        let printer_uri: Uri = job
            .printer
            .parse()
            .map_err(|_| PrintError::PrinterNotFound(job.printer.clone()))?;

        // Build a PDF from the raw page pixels.
        let pdf = pages_to_pdf(&job.pages)?;

        let client = IppClient::new(printer_uri.clone());
        let payload = IppPayload::new(std::io::Cursor::new(pdf));

        let mut operation = IppPrintJob::new(
            printer_uri,
            payload,
            Some("Lumenark"),
            Some(job.job_name.as_str()),
            Some("application/pdf"),
        )
        .map_err(|e| PrintError::JobRejected(e.to_string()))?;

        // Copies as an IPP job attribute.
        if job.copies > 1 {
            operation.add_attribute(IppAttribute::new(
                IppAttributeName::COPIES,
                IppValue::Integer(job.copies as i32),
            ));
        }

        let response = client
            .send(operation)
            .map_err(|e| PrintError::ServerUnreachable(e.to_string()))?;

        if response.header().status_code().is_success() {
            Ok(())
        } else {
            Err(PrintError::JobRejected(format!(
                "IPP status {:?}",
                response.header().status_code()
            )))
        }
    }
}

/// Build a PDF from raw RGB page pixels.
///
/// Each page is encoded as a JPEG and embedded at its physical size.
fn pages_to_pdf(pages: &[PrintPage]) -> Result<Vec<u8>, PrintError> {
    let mut doc = PdfDocument::new("Lumenark Print");
    let mut pdf_pages = Vec::with_capacity(pages.len());

    for page in pages {
        // Encode the RGB pixels as a JPEG.
        let rgb_image = image::RgbImage::from_raw(page.width, page.height, page.pixels.clone())
            .ok_or_else(|| PrintError::JobRejected("Invalid page pixel data".to_string()))?;
        let mut jpeg_bytes = Vec::new();
        let encoder =
            image::codecs::jpeg::JpegEncoder::new_with_quality(&mut jpeg_bytes, PDF_JPEG_QUALITY);
        rgb_image
            .write_with_encoder(encoder)
            .map_err(|e| PrintError::JobRejected(format!("JPEG encode: {e}")))?;

        let mut warnings = Vec::new();
        let image = RawImage::decode_from_bytes(&jpeg_bytes, &mut warnings)
            .map_err(|e| PrintError::JobRejected(format!("PDF image: {e}")))?;
        let image_id = doc.add_image(&image);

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

/// Extract a string from an IPP value using its Display implementation.
fn value_string(value: &IppValue) -> String {
    match value {
        IppValue::Uri(s) | IppValue::UriScheme(s) => s.to_string(),
        IppValue::NameWithoutLanguage(s) | IppValue::Keyword(s) => s.to_string(),
        IppValue::TextWithoutLanguage(s) => s.to_string(),
        IppValue::MimeMediaType(s) => s.to_string(),
        other => format!("{other}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_value_string_uri() {
        let value = IppValue::new_uri("ipp://localhost:631/printers/Test").unwrap();
        assert_eq!(value_string(&value), "ipp://localhost:631/printers/Test");
    }

    #[test]
    fn test_value_string_name() {
        let value = IppValue::new_name_without_language("My Printer").unwrap();
        assert_eq!(value_string(&value), "My Printer");
    }

    #[test]
    fn test_value_string_keyword() {
        let value = IppValue::new_keyword("stationery").unwrap();
        assert_eq!(value_string(&value), "stationery");
    }

    #[test]
    fn test_value_string_integer() {
        let value = IppValue::Integer(42);
        assert_eq!(value_string(&value), "42");
    }

    #[test]
    fn test_value_string_boolean() {
        assert_eq!(value_string(&IppValue::Boolean(true)), "true");
        assert_eq!(value_string(&IppValue::Boolean(false)), "false");
    }

    #[test]
    fn test_unreachable_server() {
        // Port 1 is almost certainly closed.
        let backend = IppBackend::with_server_uri("ipp://127.0.0.1:1/");
        let result = backend.printers();
        assert!(result.is_err());
        match result.unwrap_err() {
            PrintError::ServerUnreachable(_) => {}
            other => panic!("expected ServerUnreachable, got {other:?}"),
        }
    }

    #[test]
    fn test_submit_to_unreachable_server() {
        let backend = IppBackend::with_server_uri("ipp://127.0.0.1:1/");
        let job = PrintJob {
            pages: vec![test_page()],
            printer: "ipp://127.0.0.1:1/printers/test".to_string(),
            copies: 1,
            job_name: "Test Job".to_string(),
        };
        let result = backend.submit(&job);
        assert!(result.is_err());
    }

    #[test]
    fn test_submit_invalid_printer_uri() {
        let backend = IppBackend::new();
        let job = PrintJob {
            pages: vec![],
            printer: "not a valid uri".to_string(),
            copies: 1,
            job_name: "Test".to_string(),
        };
        let result = backend.submit(&job);
        assert!(matches!(result, Err(PrintError::PrinterNotFound(_))));
    }

    #[test]
    fn test_pages_to_pdf() {
        let pages = vec![test_page(), test_page()];
        let pdf = pages_to_pdf(&pages).unwrap();
        assert!(pdf.starts_with(b"%PDF"));
        let content = String::from_utf8_lossy(&pdf);
        assert!(content.contains("/Count 2"), "has 2 pages");
    }

    fn test_page() -> PrintPage {
        // A small white page: 100×100 pixels at 72 DPI.
        PrintPage {
            pixels: vec![255; 100 * 100 * 3],
            width: 100,
            height: 100,
            width_mm: 35.28, // 100 px at 72 DPI
            height_mm: 35.28,
            dpi: 72.0,
        }
    }
}
