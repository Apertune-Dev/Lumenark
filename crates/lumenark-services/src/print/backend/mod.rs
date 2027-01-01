//! Printer discovery and job submission behind a platform abstraction.
//!
//! The layout and rendering code is shared; only the submission backend is
//! per-OS. Linux and macOS use IPP to the local CUPS server; Windows uses
//! the GDI print API. The app picks the backend at startup,
//! like `TrashMover` (ADR-036).

#[cfg(windows)]
mod gdi_backend;
#[cfg(unix)]
mod ipp_backend;

#[cfg(windows)]
pub use gdi_backend::GdiBackend;
#[cfg(unix)]
pub use ipp_backend::IppBackend;

/// A printer the operating system knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrinterInfo {
    /// The printer's name, as shown in the system settings.
    pub name: String,
    /// The printer identifier: IPP URI on Unix, printer name on Windows.
    pub uri: String,
    /// Whether this is the system default printer.
    pub is_default: bool,
}

/// One page of a print job, as 8-bit RGB pixels in the output color space.
#[derive(Clone)]
pub struct PrintPage {
    /// RGB pixels, 8 bits per channel, row-major from the top-left.
    /// Length is `width * height * 3`.
    pub pixels: Vec<u8>,
    /// Width in pixels.
    pub width: u32,
    /// Height in pixels.
    pub height: u32,
    /// Physical width in millimeters.
    pub width_mm: f64,
    /// Physical height in millimeters.
    pub height_mm: f64,
    /// The resolution the page was rasterized at.
    pub dpi: f64,
}

/// A print job ready for submission.
pub struct PrintJob {
    /// The pages to print, in order.
    pub pages: Vec<PrintPage>,
    /// The printer identifier: IPP URI on Unix, printer name on Windows.
    pub printer: String,
    /// Number of copies.
    pub copies: u32,
    /// The job name shown in the print queue.
    pub job_name: String,
}

/// Errors from printer discovery and submission.
#[derive(Debug, thiserror::Error)]
pub enum PrintError {
    #[error("No printers were found. Add a printer in the system settings")]
    NoPrinters,

    #[error("There is nothing to print. The margins may leave no room on the paper")]
    NoPages,

    #[error("The printer \"{0}\" was not found")]
    PrinterNotFound(String),

    #[error("The print server did not answer: {0}")]
    ServerUnreachable(String),

    #[error("The printer rejected the job: {0}")]
    JobRejected(String),

    #[error("Printing is not available on this platform yet")]
    Unsupported,
}

/// The platform print backend.
pub trait PrintBackend: Send + Sync {
    /// List the printers the operating system knows.
    fn printers(&self) -> Result<Vec<PrinterInfo>, PrintError>;

    /// Submit a print job to a printer.
    fn submit(&self, job: PrintJob) -> Result<(), PrintError>;
}

/// The print backend for this platform.
///
/// Linux and macOS share the IPP/CUPS path. Windows uses the GDI print API.
#[cfg(unix)]
pub fn platform_backend() -> impl PrintBackend {
    IppBackend::new()
}

/// The print backend for this platform.
#[cfg(windows)]
pub fn platform_backend() -> impl PrintBackend {
    GdiBackend::new()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_print_error_messages() {
        assert!(PrintError::NoPrinters.to_string().contains("No printers"));
        assert!(
            PrintError::PrinterNotFound("HP".to_string())
                .to_string()
                .contains("HP")
        );
        assert!(
            PrintError::ServerUnreachable("timeout".to_string())
                .to_string()
                .contains("timeout")
        );
        assert!(
            PrintError::JobRejected("bad media".to_string())
                .to_string()
                .contains("bad media")
        );
        assert!(
            PrintError::Unsupported
                .to_string()
                .contains("not available")
        );
    }

    #[test]
    fn test_printer_info_equality() {
        let a = PrinterInfo {
            name: "HP".to_string(),
            uri: "ipp://localhost/printers/HP".to_string(),
            is_default: true,
        };
        let b = PrinterInfo {
            name: "HP".to_string(),
            uri: "ipp://localhost/printers/HP".to_string(),
            is_default: true,
        };
        let c = PrinterInfo {
            name: "Canon".to_string(),
            uri: "ipp://localhost/printers/Canon".to_string(),
            is_default: false,
        };
        assert_eq!(a, b);
        assert_ne!(a, c);
    }

    #[cfg(unix)]
    #[test]
    fn test_platform_backend_is_ipp() {
        // On Unix, the platform backend should be the IPP backend.
        // We can't directly check the type, but we can verify it exists
        // and returns an error when CUPS is not running.
        let backend = platform_backend();
        // This will either succeed (CUPS is running) or fail with a
        // connection error. Both are valid outcomes.
        let _ = backend.printers();
    }
}
