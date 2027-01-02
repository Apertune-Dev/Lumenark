//! Rendering a print and writing or sending it, which can run on another thread.

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicUsize, Ordering};

use lumenark_image::Renderer;

use crate::error::ServiceError;
use crate::print::backend::{PrintBackend, PrintError, PrintJob, platform_backend};
use crate::print::pdf::write_pdf;
use crate::print::render::{PrintPhoto, PrintSettings, page_to_print_page, render_pages};

/// How far a print is, shared between threads.
#[derive(Debug, Default)]
pub struct PrintProgress {
    done: AtomicUsize,
    total: AtomicUsize,
    /// How much of the slow work for the current photo is done, as the bits of an `f32`.
    part: AtomicU32,
    is_cancelled: AtomicBool,
}

impl PrintProgress {
    /// Number of finished photos and of all photos.
    pub fn photos(&self) -> (usize, usize) {
        let total = self.total.load(Ordering::Relaxed);
        (self.done.load(Ordering::Relaxed), total)
    }

    /// How much of the current photo is done, from 0 to 1. Always 0 if a network does not change it.
    pub fn part(&self) -> f32 {
        f32::from_bits(self.part.load(Ordering::Relaxed))
    }

    /// Stop soon, without a file or a print.
    pub fn cancel(&self) {
        self.is_cancelled.store(true, Ordering::Relaxed);
    }

    pub fn is_cancelled(&self) -> bool {
        self.is_cancelled.load(Ordering::Relaxed)
    }

    pub(super) fn start(&self, photos: usize) {
        self.total.store(photos, Ordering::Relaxed);
    }

    /// Returns whether to go on.
    pub(super) fn set_part(&self, part: f32) -> bool {
        self.part.store(part.to_bits(), Ordering::Relaxed);
        !self.is_cancelled()
    }

    pub(super) fn finish_photo(&self) {
        self.set_part(0.0);
        self.done.fetch_add(1, Ordering::Relaxed);
    }
}

/// Where a print goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PrintTarget {
    Pdf(PathBuf),
    Printer {
        /// The name for the user.
        name: String,
        /// The identifier: IPP URI on Unix, printer name on Windows.
        uri: String,
        copies: u32,
    },
}

/// Everything that a print needs. Later changes of the settings do not affect it.
pub struct PrintRun {
    pub settings: PrintSettings,
    pub photos: Vec<PrintPhoto>,
    pub target: PrintTarget,
}

impl PrintRun {
    /// Render the pages, and write or send them. Returns [`ServiceError::Cancelled`] if the user stopped it.
    pub fn run(self, renderer: &Renderer, progress: &PrintProgress) -> Result<(), ServiceError> {
        let color = &self.settings.color;
        let rendered = render_pages(&self.settings, &self.photos, renderer, progress)?;
        let check = || match progress.is_cancelled() {
            true => Err(ServiceError::Cancelled),
            false => Ok(()),
        };
        check()?;
        if rendered.is_empty() {
            return Err(PrintError::NoPages.into());
        }
        match self.target {
            PrintTarget::Pdf(path) => write_pdf(&rendered, color, &path),
            PrintTarget::Printer { name, uri, copies } => {
                let mut pages = Vec::with_capacity(rendered.len());
                // Each page is freed once it is converted.
                for page in rendered {
                    pages.push(page_to_print_page(&page, color)?);
                    check()?;
                }
                let job = PrintJob {
                    pages,
                    printer: uri,
                    copies,
                    job_name: format!("Lumenark — {name}"),
                };
                Ok(platform_backend().submit(job)?)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use lumenark_core::{EditGraph, ImageId};
    use lumenark_image::{LinearImage, Photo};

    use super::*;

    fn run(path: PathBuf) -> PrintRun {
        let photo = Photo::new(LinearImage::new(20, 30), None);
        PrintRun {
            settings: PrintSettings {
                dpi: 20.0,
                enlarges: true,
                ..PrintSettings::default()
            },
            photos: vec![PrintPhoto {
                photo: Arc::new(photo),
                graph: EditGraph::new(ImageId::new()),
                networks: None,
                texts: Default::default(),
            }],
            target: PrintTarget::Pdf(path),
        }
    }

    #[test]
    fn test_writes_a_pdf() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("print.pdf");
        let progress = PrintProgress::default();
        run(path.clone()).run(&Renderer::cpu(), &progress).unwrap();
        assert!(std::fs::read(path).unwrap().starts_with(b"%PDF"));
        assert_eq!((progress.photos(), progress.part()), ((1, 1), 0.0));
    }

    #[test]
    fn test_a_stopped_print_leaves_the_file_as_it_was() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("print.pdf");
        std::fs::write(&path, "before").unwrap();
        let progress = PrintProgress::default();
        progress.cancel();
        let result = run(path.clone()).run(&Renderer::cpu(), &progress);
        assert!(matches!(result, Err(ServiceError::Cancelled)));
        assert_eq!(std::fs::read_to_string(path).unwrap(), "before");
    }

    #[test]
    fn test_no_file_without_pages() {
        let folder = tempfile::tempdir().unwrap();
        let path = folder.path().join("print.pdf");
        let mut run = run(path.clone());
        run.settings.setup.margins_mm = [200.0; 4];
        let result = run.run(&Renderer::cpu(), &PrintProgress::default());
        assert!(matches!(
            result,
            Err(ServiceError::Print(PrintError::NoPages))
        ));
        assert!(!path.exists());
    }
}
