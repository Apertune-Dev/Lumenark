//! IPP backend for Linux and macOS, talking to the local CUPS server.
//!
//! Uses the pure-Rust `ipp` crate with its blocking client (ureq). No
//! libcups is linked. The CUPS server is at `ipp://localhost:631/`.
//!
//! Pages arrive as raw RGB pixels and are embedded into a PDF before
//! submission, since `application/pdf` is the most widely supported
//! document format for IPP print jobs.

use std::collections::BTreeMap;

use ipp::attribute::{IppAttribute, IppAttributeName};
use ipp::model::DelimiterTag;
use ipp::operation::PrintJob as IppPrintJob;
use ipp::operation::builder::IppOperationBuilder;
use ipp::parser::IppParseError;
use ipp::payload::IppPayload;
use ipp::prelude::{IppClient, IppValue, Uri};

use super::{PrintBackend, PrintError, PrintJob, PrinterInfo};
use crate::print::pdf::pdf_bytes;

/// The bit in the type of a printer that CUPS sets for the default one.
const IS_DEFAULT: i32 = 0x2_0000;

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
            let mut is_default = false;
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
                    "printer-type" => {
                        if let IppValue::Enum(kind) | IppValue::Integer(kind) = attribute.value() {
                            is_default = kind & IS_DEFAULT != 0;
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
                    is_default,
                });
            }
        }

        if printers.is_empty() {
            return Err(PrintError::NoPrinters);
        }
        Ok(printers)
    }

    fn submit(&self, job: PrintJob) -> Result<(), PrintError> {
        let printer_uri: Uri = job
            .printer
            .parse()
            .map_err(|_| PrintError::PrinterNotFound(job.printer.clone()))?;

        let paper = paper_attributes(&job).map_err(|e| PrintError::JobRejected(e.to_string()))?;
        // Build a PDF from the raw page pixels.
        let pdf = pdf_bytes(job.pages);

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

        for attribute in paper {
            operation.add_attribute(attribute);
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

/// The paper of the job, and that pages keep their size on it. Otherwise, the printer takes its usual
/// paper, and can change the size of the pages to fit on it.
fn paper_attributes(job: &PrintJob) -> Result<Vec<IppAttribute>, IppParseError> {
    let Some(page) = job.pages.first() else {
        return Ok(Vec::new());
    };
    // The paper is upright for the printer, which turns pages in landscape format itself.
    let (short, long) = (
        page.width_mm.min(page.height_mm),
        page.width_mm.max(page.height_mm),
    );
    // In hundredths of a millimeter.
    let length = |mm: f64| IppValue::Integer((mm * 100.0).round() as i32);
    let size = BTreeMap::from([
        ("x-dimension".try_into()?, length(short)),
        ("y-dimension".try_into()?, length(long)),
    ]);
    let paper = BTreeMap::from([("media-size".try_into()?, IppValue::Collection(size))]);
    Ok(vec![
        IppAttribute::with_name("media-col", IppValue::Collection(paper))?,
        IppAttribute::with_name("print-scaling", IppValue::new_keyword("none")?)?,
    ])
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
    use std::io::{BufRead, BufReader, Cursor, Read, Write};
    use std::net::TcpListener;
    use std::sync::mpsc::{Receiver, channel};

    use ipp::IppHeader;
    use ipp::attribute::{IppAttributeGroup, IppAttributes};
    use ipp::model::{IppVersion, Operation, StatusCode};
    use ipp::parser::IppParser;
    use ipp::request::IppRequestResponse;

    use crate::print::PrintPage;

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

    /// The part of CUPS that printing needs. Each request is answered with the next response.
    struct FakeServer {
        address: String,
        /// What was asked, with the document behind it.
        requests: Receiver<(IppHeader, IppAttributes, Vec<u8>)>,
    }

    impl FakeServer {
        fn start(responses: Vec<IppRequestResponse>) -> Self {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let address = format!("ipp://{}", listener.local_addr().unwrap());
            let (sender, requests) = channel();
            std::thread::spawn(move || {
                for response in responses {
                    let (mut stream, _) = listener.accept().unwrap();
                    let body = read_body(&mut BufReader::new(stream.try_clone().unwrap()));
                    let parser = IppParser::new(Cursor::new(body));
                    let (header, attributes, reader) = parser.parse_parts().unwrap();
                    let mut document = Vec::new();
                    let mut payload = reader.into_payload();
                    payload.read_to_end(&mut document).unwrap();
                    sender.send((header, attributes, document)).unwrap();
                    let answer = response.to_bytes();
                    let head = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/ipp\r\nContent-Length: {}\r\n\
                         Connection: close\r\n\r\n",
                        answer.len()
                    );
                    stream.write_all(head.as_bytes()).unwrap();
                    stream.write_all(&answer).unwrap();
                }
            });
            Self { address, requests }
        }
    }

    /// The body of an HTTP request, also if it comes in chunks.
    fn read_body(reader: &mut impl BufRead) -> Vec<u8> {
        let mut line = || {
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            line.trim().to_ascii_lowercase()
        };
        let head: Vec<_> =
            std::iter::from_fn(|| Some(line()).filter(|it| !it.is_empty())).collect();
        let length = head
            .iter()
            .find_map(|it| it.strip_prefix("content-length:"));
        if let Some(length) = length {
            let mut body = vec![0; length.trim().parse().unwrap()];
            reader.read_exact(&mut body).unwrap();
            return body;
        }
        let mut body = Vec::new();
        loop {
            let mut size = String::new();
            reader.read_line(&mut size).unwrap();
            let size = usize::from_str_radix(size.trim(), 16).unwrap();
            let mut chunk = vec![0; size + 2];
            reader.read_exact(&mut chunk).unwrap();
            if size == 0 {
                return body;
            }
            body.extend(&chunk[..size]);
        }
    }

    fn response(status: StatusCode) -> IppRequestResponse {
        IppRequestResponse::new_response(IppVersion::v1_1(), status, 1).unwrap()
    }

    /// Add a printer to the list of a response.
    fn add_printer(response: &mut IppRequestResponse, name: &str, kind: i32, is_accepting: bool) {
        let uri = format!("ipp://localhost/printers/{name}");
        let attributes = vec![
            IppAttribute::with_name(
                "printer-name",
                IppValue::new_name_without_language(name).unwrap(),
            ),
            IppAttribute::with_name("printer-uri-supported", IppValue::new_uri(uri).unwrap()),
            IppAttribute::with_name("printer-type", IppValue::Enum(kind)),
            IppAttribute::with_name("printer-is-accepting-jobs", IppValue::Boolean(is_accepting)),
        ];
        let attributes = attributes.into_iter().map(Result::unwrap).collect();
        let mut group = IppAttributeGroup::new(DelimiterTag::PrinterAttributes);
        *group.attributes_mut() = attributes;
        response.attributes_mut().groups_mut().push(group);
    }

    #[test]
    fn test_printers_of_the_server() {
        let mut list = response(StatusCode::SuccessfulOk);
        add_printer(&mut list, "Office", 0x1004, true);
        add_printer(&mut list, "Broken", 0x1004, false);
        add_printer(&mut list, "Photos", 0x1004 | IS_DEFAULT, true);
        let server = FakeServer::start(vec![list]);
        let printers = IppBackend::with_server_uri(&server.address)
            .printers()
            .unwrap();
        let found: Vec<_> = printers
            .iter()
            .map(|it| (it.name.as_str(), it.is_default))
            .collect();
        assert_eq!(found, [("Office", false), ("Photos", true)]);
        assert_eq!(printers[1].uri, "ipp://localhost/printers/Photos");
        let (header, ..) = server.requests.recv().unwrap();
        assert_eq!(
            header.operation_or_status,
            Operation::CupsGetPrinters as i16
        );
    }

    #[test]
    fn test_no_printers() {
        let server = FakeServer::start(vec![response(StatusCode::SuccessfulOk)]);
        let result = IppBackend::with_server_uri(&server.address).printers();
        assert!(matches!(result, Err(PrintError::NoPrinters)), "{result:?}");
    }

    /// Two pages of A4 in landscape format.
    fn job(server: &FakeServer, copies: u32) -> PrintJob {
        let page = || PrintPage {
            width_mm: 297.0,
            height_mm: 210.0,
            ..test_page()
        };
        PrintJob {
            pages: vec![page(), page()],
            printer: format!("{}/printers/Photos", server.address),
            copies,
            job_name: "Lumenark — Photos".to_string(),
        }
    }

    #[test]
    fn test_job_has_the_pages_copies_and_paper() {
        let server = FakeServer::start(vec![response(StatusCode::SuccessfulOk)]);
        IppBackend::new().submit(job(&server, 3)).unwrap();
        let (header, attributes, document) = server.requests.recv().unwrap();
        assert_eq!(header.operation_or_status, Operation::PrintJob as i16);
        let value = |group: DelimiterTag, name: &str| {
            let mut groups = attributes.groups_of(group);
            let attribute = groups.find_map(|group| {
                group
                    .attributes()
                    .iter()
                    .find(|it| it.name().as_str() == name)
            });
            attribute
                .unwrap_or_else(|| panic!("{name} is missing"))
                .value()
                .to_string()
        };
        let operation = DelimiterTag::OperationAttributes;
        assert!(value(operation, "printer-uri").ends_with("/printers/Photos"));
        assert_eq!(value(operation, "document-format"), "application/pdf");
        assert_eq!(value(operation, "job-name"), "Lumenark — Photos");
        let job = DelimiterTag::JobAttributes;
        assert_eq!(value(job, "copies"), "3");
        assert_eq!(value(job, "print-scaling"), "none");
        // The paper is upright, also for pages in landscape format.
        let paper = "<media-size=<x-dimension=21000, y-dimension=29700>>";
        assert_eq!(value(job, "media-col"), paper);
        assert!(document.starts_with(b"%PDF"));
        assert!(String::from_utf8_lossy(&document).contains("/Count 2"));
    }

    #[test]
    fn test_rejected_job_is_an_error() {
        let rejection = response(StatusCode::ServerErrorNotAcceptingJobs);
        let server = FakeServer::start(vec![rejection]);
        let result = IppBackend::new().submit(job(&server, 1));
        assert!(
            matches!(result, Err(PrintError::JobRejected(_))),
            "{result:?}"
        );
    }

    /// Needs a CUPS server whose default printer writes PDF files. Lumenark never starts this by itself,
    /// because it prints: `cargo test-crate lumenark-services test_with_cups -- --ignored`
    #[test]
    #[ignore = "prints on the default printer"]
    fn test_with_cups() {
        let backend = IppBackend::new();
        let printers = backend.printers().unwrap();
        let printer = printers.iter().find(|it| it.is_default).unwrap();
        // Grey pages with a black corner at the top left, 1 pixel for each millimeter.
        let page = |width: u32, height: u32| PrintPage {
            pixels: (0..width * height)
                .flat_map(|i| {
                    [if i % width < 30 && i / width < 30 {
                        0
                    } else {
                        180
                    }; 3]
                })
                .collect(),
            width,
            height,
            width_mm: f64::from(width),
            height_mm: f64::from(height),
            dpi: 25.4,
        };
        for (name, pages) in [
            ("A3", vec![page(297, 420); 2]),
            ("A4 landscape", vec![page(297, 210)]),
            ("10x15", vec![page(100, 150)]),
        ] {
            let job = PrintJob {
                pages,
                printer: printer.uri.clone(),
                copies: 2,
                job_name: format!("Lumenark test {name}"),
            };
            backend.submit(job).unwrap();
        }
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
        let result = backend.submit(job);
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
        let result = backend.submit(job);
        assert!(matches!(result, Err(PrintError::PrinterNotFound(_))));
    }

    #[test]
    fn test_pages_become_a_pdf() {
        let pages = vec![test_page(), test_page()];
        let pdf = pdf_bytes(pages);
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
