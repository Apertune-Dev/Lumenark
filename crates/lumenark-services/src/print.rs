//! Printing: composing photos on pages and sending them to a printer or PDF.
//!
//! [`layout`] computes where photos go on a page, [`render`] rasterizes the
//! pages, and [`pdf`] writes them to a PDF file. Direct printer submission
//! is added in a later phase behind a platform backend.

mod backend;
mod layout;
mod pdf;
mod render;

pub use backend::{PrintBackend, PrintError, PrintJob, PrinterInfo, platform_backend};
pub use layout::{
    Alignment, ContactSheetOptions, LayoutTemplate, MM_PER_INCH, Orientation, PageSetup, PaperSize,
    PhotoSize, PicturePackageOptions, Placement, SingleImageOptions, compute_placements,
};
pub use pdf::{pdf_bytes, write_pdf};
pub use render::{PrintPhoto, PrintSettings, RenderedPage, render_pages};
