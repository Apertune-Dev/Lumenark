//! Printing: composing photos on pages and sending them to a printer or PDF.
//!
//! [`layout`] computes where photos go on a page, [`render`] rasterizes the
//! pages, [`pdf`] writes them to a PDF file, and [`backend`] sends them to a
//! printer. [`job`] does all of this on another thread, with progress.

mod backend;
mod job;
mod layout;
mod pdf;
mod preset;
mod render;

pub use backend::{PrintBackend, PrintError, PrintJob, PrintPage, PrinterInfo, platform_backend};
pub use job::{PrintProgress, PrintRun, PrintTarget};
pub use layout::{
    Alignment, CaptionOptions, CaptionText, ContactSheetOptions, LayoutTemplate, MM_PER_INCH,
    Orientation, PageSetup, PaperSize, PhotoSize, PicturePackageOptions, Placement,
    SingleImageOptions,
};
pub use pdf::write_pdf;
pub use preset::{PrintPreset, builtin_print_presets, find_print_preset};
pub use render::{
    CaptionCheck, PrintPhoto, PrintSettings, PrintTexts, RenderedPage, check_captions,
    page_to_print_page, photos_to_enlarge, print_placements, render_pages, render_preview,
};
