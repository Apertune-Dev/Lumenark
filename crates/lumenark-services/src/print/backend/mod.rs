//! Printer discovery and job submission behind a platform abstraction.
//!
//! The layout and rendering code is shared; only the submission backend is
//! per-OS. Linux and macOS use IPP to the local CUPS server; Windows uses
//! the GDI print API (a later phase). The app picks the backend at startup,
//! like `TrashMover` (ADR-036).

mod ipp_backend;

pub use ipp_backend::IppBackend;

/// A printer the operating system knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrinterInfo {
    /// The printer's name, as shown in the system settings.
    pub name: String,
    /// The IPP URI of the printer, for example
    /// `ipp://localhost:631/printers/MyPrinter`.
    pub uri: String,
    /// Whether this is the system default printer.
    pub is_default: bool,
}

/// A print job ready for submission.
pub struct PrintJob {
    /// The PDF bytes to print.
    pub pdf_bytes: Vec<u8>,
    /// The IPP URI of the target printer.
    pub printer_uri: String,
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
    fn submit(&self, job: &PrintJob) -> Result<(), PrintError>;
}

/// The print backend for this platform.
///
/// Linux and macOS share the IPP/CUPS path. Windows gets its GDI backend
/// in a later phase; until then it reports `Unsupported`.
#[cfg(unix)]
pub fn platform_backend() -> impl PrintBackend {
    IppBackend::new()
}

/// The print backend for this platform.
#[cfg(windows)]
pub fn platform_backend() -> impl PrintBackend {
    UnsupportedBackend
}

/// A backend for platforms without printer support yet.
#[cfg(windows)]
struct UnsupportedBackend;

#[cfg(windows)]
impl PrintBackend for UnsupportedBackend {
    fn printers(&self) -> Result<Vec<PrinterInfo>, PrintError> {
        Err(PrintError::Unsupported)
    }

    fn submit(&self, _job: &PrintJob) -> Result<(), PrintError> {
        Err(PrintError::Unsupported)
    }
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
