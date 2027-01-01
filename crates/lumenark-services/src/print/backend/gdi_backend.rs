//! GDI backend for Windows, using the print spooler and GDI rendering.
//!
//! Printer discovery uses `EnumPrintersW` from winspool.drv. Job submission
//! tells the driver the paper with `DocumentPropertiesW`, opens a printer DC
//! with `CreateDCW`, then draws each page with
//! `StretchDIBits` between `StartPage`/`EndPage`, wrapped in
//! `StartDocW`/`EndDoc`.
//!
//! All Windows API calls are `unsafe` and collected in this one module,
//! per the project's rule that `unsafe` lives in small, documented wrappers
//! for foreign functions.

#![cfg(windows)]
#![allow(unsafe_code)] // Only calls of the Windows API, see above.

use std::ffi::c_void;
use std::ptr;

use windows_sys::Win32::Graphics::Gdi::{
    BITMAPINFO, BITMAPINFOHEADER, CreateDCW, DEVMODEW, DIB_RGB_COLORS, DM_COPIES, DM_IN_BUFFER,
    DM_ORIENTATION, DM_OUT_BUFFER, DM_PAPERLENGTH, DM_PAPERSIZE, DM_PAPERWIDTH, DMORIENT_LANDSCAPE,
    DMORIENT_PORTRAIT, DeleteDC, GetDeviceCaps, HDC, LOGPIXELSX, LOGPIXELSY, PHYSICALOFFSETX,
    PHYSICALOFFSETY, SRCCOPY, StretchDIBits,
};
use windows_sys::Win32::Graphics::Printing::{
    ClosePrinter, DocumentPropertiesW, EnumPrintersW, OpenPrinterW, PRINTER_ENUM_CONNECTIONS,
    PRINTER_ENUM_LOCAL, PRINTER_INFO_4W,
};
use windows_sys::Win32::Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows_sys::core::PCWSTR;

use super::{PrintBackend, PrintError, PrintJob, PrintPage, PrinterInfo};
use crate::print::MM_PER_INCH;

/// What `DocumentPropertiesW` returns if it worked.
const IDOK: i32 = 1;

/// The numbers that Windows has for usual paper, with its width and height in tenths of a millimeter.
/// Drivers know these better than a size alone.
const PAPERS: [(i16, [i16; 2]); 4] = [
    (1, [2159, 2794]), // Letter
    (5, [2159, 3556]), // Legal
    (8, [2970, 4200]), // A3
    (9, [2100, 2970]), // A4
];

/// The number for paper of any other size, which has only a width and a height. Numbers from 256 on can mean
/// other paper that the driver has.
const OWN_PAPER: i16 = 0;

/// The GDI backend: printer discovery and job submission via Windows GDI.
pub struct GdiBackend;

impl GdiBackend {
    pub fn new() -> Self {
        Self
    }
}

impl Default for GdiBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl PrintBackend for GdiBackend {
    fn printers(&self) -> Result<Vec<PrinterInfo>, PrintError> {
        // First call: get the buffer size needed.
        let mut needed: u32 = 0;
        let mut returned: u32 = 0;
        // SAFETY: `EnumPrintersW` with a null buffer and zero size returns
        // the required buffer size in `needed`. The pointers are valid.
        unsafe {
            EnumPrintersW(
                PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS,
                ptr::null(),
                4,
                ptr::null_mut(),
                0,
                &mut needed,
                &mut returned,
            );
        }
        if needed == 0 {
            return Err(PrintError::NoPrinters);
        }

        // The structs at its start have pointers, which must be aligned.
        let mut buffer = vec![0u64; (needed as usize).div_ceil(size_of::<u64>())];
        // SAFETY: `buffer` is valid for `needed` bytes. The other pointers
        // are valid stack references.
        let ok = unsafe {
            EnumPrintersW(
                PRINTER_ENUM_LOCAL | PRINTER_ENUM_CONNECTIONS,
                ptr::null(),
                4,
                buffer.as_mut_ptr().cast(),
                needed,
                &mut needed,
                &mut returned,
            )
        };
        if ok == 0 {
            return Err(PrintError::ServerUnreachable(
                "EnumPrintersW failed".to_string(),
            ));
        }

        // SAFETY: `buffer` contains `returned` PRINTER_INFO_4W structs,
        // as written by EnumPrintersW. The alignment is correct because
        // the buffer has that of u64, and PRINTER_INFO_4W only contains
        // pointers and u32.
        let infos = unsafe {
            std::slice::from_raw_parts(buffer.as_ptr().cast::<PRINTER_INFO_4W>(), returned as usize)
        };

        let mut printers = Vec::with_capacity(infos.len());
        for info in infos {
            // SAFETY: `pPrinterName` is a valid null-terminated UTF-16
            // string, as returned by EnumPrintersW.
            let name = unsafe { pwstr_to_string(info.pPrinterName) };
            if name.is_empty() {
                continue;
            }
            printers.push(PrinterInfo {
                uri: name.clone(),
                name,
                is_default: false,
            });
        }

        // Find the default printer.
        if let Some(default_name) = default_printer_name() {
            for printer in &mut printers {
                printer.is_default = printer.name == default_name;
            }
        }

        if printers.is_empty() {
            return Err(PrintError::NoPrinters);
        }
        Ok(printers)
    }

    fn submit(&self, job: PrintJob) -> Result<(), PrintError> {
        if job.pages.is_empty() {
            return Err(PrintError::JobRejected("No pages to print".to_string()));
        }

        // Convert the printer name to a wide string.
        let wide_name = to_wide(&job.printer);
        let job_name_wide = to_wide(&job.job_name);

        let settings = printer_settings(&wide_name, &job.pages[0]);
        if settings.is_none() {
            tracing::warn!(
                printer = job.printer,
                "Could not tell the printer which paper to use"
            );
        }
        let settings = settings
            .as_ref()
            .map_or(ptr::null(), |it| it.as_ptr().cast::<DEVMODEW>());
        // SAFETY: `wide_name` is a valid null-terminated UTF-16 string, and
        // `settings` is null or what the driver of this printer returned.
        // CreateDCW with null driver and port uses the printer name.
        let dc = unsafe { CreateDCW(ptr::null(), wide_name.as_ptr(), ptr::null(), settings) };
        if dc.is_null() {
            return Err(PrintError::PrinterNotFound(job.printer.clone()));
        }

        // SAFETY: `dc` is a valid printer DC. All GDI calls below are
        // paired correctly (StartDoc/EndDoc, StartPage/EndPage) and
        // DeleteDC is called on every path via the guard.
        // Each copy is a document of its own, because not all drivers can repeat pages, and a printer
        // for two-sided printing would put the next copy on the back of the one before.
        let submit = || unsafe { submit_to_dc(dc, &job, &job_name_wide) };
        let result = (0..job.copies.max(1)).try_for_each(|_| submit());

        // SAFETY: `dc` was created by CreateDCW and not yet deleted.
        unsafe {
            DeleteDC(dc);
        }
        result
    }
}

/// Submit all pages once to an open printer DC.
///
/// # Safety
/// `dc` must be a valid printer DC from `CreateDCW`. The caller must
/// call `DeleteDC` afterwards.
unsafe fn submit_to_dc(dc: HDC, job: &PrintJob, job_name_wide: &[u16]) -> Result<(), PrintError> {
    let doc_info = DOCINFOW {
        cbSize: std::mem::size_of::<DOCINFOW>() as i32,
        lpszDocName: job_name_wide.as_ptr(),
        lpszOutput: ptr::null(),
        lpszDatatype: ptr::null(),
        fwType: 0,
    };

    // SAFETY: `dc` is valid, `doc_info` is a valid DOCINFOW.
    let job_id = unsafe { StartDocW(dc, &doc_info) };
    if job_id <= 0 {
        return Err(PrintError::JobRejected("StartDocW failed".to_string()));
    }

    for page in &job.pages {
        // SAFETY: `dc` is valid and inside a StartDocW/EndDoc pair.
        let result = unsafe { print_page(dc, page) };
        if result.is_err() {
            // SAFETY: `dc` is valid and inside a StartDocW pair. This ends it
            // without printing the rest.
            unsafe {
                AbortDoc(dc);
            }
            return result;
        }
    }

    // SAFETY: `dc` is valid and inside a StartDocW pair.
    if unsafe { EndDoc(dc) } <= 0 {
        return Err(PrintError::JobRejected("EndDoc failed".to_string()));
    }
    Ok(())
}

/// Print one page between StartPage and EndPage.
///
/// # Safety
/// `dc` must be a valid printer DC inside a StartDocW/EndDoc pair.
unsafe fn print_page(dc: HDC, page: &PrintPage) -> Result<(), PrintError> {
    // SAFETY: The caller guarantees that `dc` can start a page, and the calls
    // are paired.
    unsafe {
        if StartPage(dc) <= 0 {
            return Err(PrintError::JobRejected("StartPage failed".to_string()));
        }
        draw_page(dc, page)?;
        if EndPage(dc) <= 0 {
            return Err(PrintError::JobRejected("EndPage failed".to_string()));
        }
    }
    Ok(())
}

/// The settings of a printer for the paper of this page, as its driver wants them. `None` if the
/// driver does not answer.
fn printer_settings(wide_name: &[u16], page: &PrintPage) -> Option<Vec<u64>> {
    let mut printer = Default::default();
    // SAFETY: `wide_name` is a null-terminated UTF-16 string, and `printer` a
    // valid place for the handle.
    if unsafe { OpenPrinterW(wide_name.as_ptr(), &mut printer, ptr::null()) } == 0 {
        return None;
    }
    let ask = |output: *mut DEVMODEW, input: *const DEVMODEW, mode: u32| {
        let window = ptr::null_mut();
        // SAFETY: `printer` is open. `output` and `input` are null if `mode`
        // does not use them, and otherwise have the size that the driver wants.
        unsafe { DocumentPropertiesW(window, printer, wide_name.as_ptr(), output, input, mode) }
    };
    let size = ask(ptr::null_mut(), ptr::null(), 0);
    let size = usize::try_from(size).unwrap_or(0);
    let settings = (size >= size_of::<DEVMODEW>()).then(|| {
        // The driver stores more behind the struct, which must be aligned.
        let mut buffer = vec![0u64; size.div_ceil(size_of::<u64>())];
        let settings = buffer.as_mut_ptr().cast::<DEVMODEW>();
        if ask(settings, ptr::null(), DM_OUT_BUFFER) != IDOK {
            return None;
        }
        // SAFETY: The driver filled `buffer`, which is large enough and aligned.
        choose_paper(unsafe { &mut *settings }, page);
        // The driver changes what depends on the paper.
        (ask(settings, settings, DM_IN_BUFFER | DM_OUT_BUFFER) == IDOK).then_some(buffer)
    });
    // SAFETY: `printer` is open and not used any more.
    unsafe {
        ClosePrinter(printer);
    }
    settings.flatten()
}

/// Ask for the paper of a page. Each copy is sent on its own, so the driver must not repeat them.
fn choose_paper(settings: &mut DEVMODEW, page: &PrintPage) {
    let tenths = |mm: f64| (mm * 10.0).round() as i16;
    let (width, height) = (tenths(page.width_mm), tenths(page.height_mm));
    // Paper is upright, and the orientation turns it.
    let size = [width.min(height), width.max(height)];
    let known = PAPERS.iter().find(|(_, paper)| *paper == size);
    let is_landscape = width > height;
    settings.dmFields |= DM_ORIENTATION | DM_PAPERSIZE | DM_PAPERWIDTH | DM_PAPERLENGTH | DM_COPIES;
    // SAFETY: Printers use this part of the union, and screens the other one.
    let paper = unsafe { &mut settings.Anonymous1.Anonymous1 };
    paper.dmOrientation = match is_landscape {
        true => DMORIENT_LANDSCAPE as i16,
        false => DMORIENT_PORTRAIT as i16,
    };
    paper.dmPaperSize = known.map_or(OWN_PAPER, |(number, _)| *number);
    [paper.dmPaperWidth, paper.dmPaperLength] = size;
    paper.dmCopies = 1;
}

/// Where a page goes in pixels of the printer: left, top, width, and height. Printers start to count
/// after the edge on which they cannot print, which is `offset` wide.
fn page_area(page: &PrintPage, dots_per_inch: [i32; 2], offset: [i32; 2]) -> [i32; 4] {
    let length = |mm: f64, dots: i32| (mm / MM_PER_INCH * f64::from(dots)).round() as i32;
    [
        -offset[0],
        -offset[1],
        length(page.width_mm, dots_per_inch[0]),
        length(page.height_mm, dots_per_inch[1]),
    ]
}

/// Draw one page onto the printer DC using StretchDIBits.
///
/// # Safety
/// `dc` must be a valid printer DC inside a StartPage/EndPage pair.
unsafe fn draw_page(dc: HDC, page: &PrintPage) -> Result<(), PrintError> {
    // SAFETY: `dc` is a valid printer DC.
    let get = |index: u32| unsafe { GetDeviceCaps(dc, index as i32) };
    let [left, top, area_width, area_height] = page_area(
        page,
        [get(LOGPIXELSX), get(LOGPIXELSY)],
        [get(PHYSICALOFFSETX), get(PHYSICALOFFSETY)],
    );

    // DIB rows are bottom-up and pixels are BGR(A), not RGB.
    // Convert from the page's top-down RGB to bottom-up BGRX.
    let (width, height) = (page.width as i32, page.height as i32);
    let row_bytes = (page.width * 4) as usize;
    let mut dib_pixels = vec![0u8; row_bytes * page.height as usize];
    for y in 0..page.height as usize {
        let src_row = y * page.width as usize * 3;
        // DIB is bottom-up: the last row of the image is the first row of
        // the DIB.
        let dst_row = (page.height as usize - 1 - y) * row_bytes;
        for x in 0..page.width as usize {
            let src = src_row + x * 3;
            let dst = dst_row + x * 4;
            dib_pixels[dst] = page.pixels[src + 2]; // B
            dib_pixels[dst + 1] = page.pixels[src + 1]; // G
            dib_pixels[dst + 2] = page.pixels[src]; // R
            dib_pixels[dst + 3] = 0; // X (unused)
        }
    }

    // BITMAPINFOHEADER for a 32-bit bottom-up DIB. A negative height
    // would mean top-down, but we already flipped the rows, so use a
    // positive height.
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: height,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: 0, // BI_RGB
            biSizeImage: dib_pixels.len() as u32,
            biXPelsPerMeter: 0,
            biYPelsPerMeter: 0,
            biClrUsed: 0,
            biClrImportant: 0,
        },
        bmiColors: [Default::default()],
    };

    // Scale the image to the size of the page, edge to edge.
    // SAFETY: `dc` is valid, `dib_pixels` and `bmi` are valid for the
    // duration of the call, and the dimensions are correct.
    let result = unsafe {
        StretchDIBits(
            dc,
            left,
            top,
            area_width,
            area_height,
            0,
            0,
            width,
            height,
            dib_pixels.as_ptr() as *const c_void,
            &bmi,
            DIB_RGB_COLORS,
            SRCCOPY,
        )
    };
    if result == 0 {
        return Err(PrintError::JobRejected("StretchDIBits failed".to_string()));
    }
    Ok(())
}

/// Get the name of the default printer, if any.
fn default_printer_name() -> Option<String> {
    // GetDefaultPrinterW is in Win32_Graphics_Printing.
    // First call to get the buffer size.
    let mut size: u32 = 0;
    // SAFETY: First call with null buffer to get the size.
    unsafe {
        windows_sys::Win32::Graphics::Printing::GetDefaultPrinterW(ptr::null_mut(), &mut size);
    }
    if size == 0 {
        return None;
    }
    let mut buffer = vec![0u16; size as usize];
    // SAFETY: `buffer` is valid for `size` u16s.
    let ok = unsafe {
        windows_sys::Win32::Graphics::Printing::GetDefaultPrinterW(buffer.as_mut_ptr(), &mut size)
    };
    if ok == 0 {
        return None;
    }
    // SAFETY: `buffer` contains a null-terminated UTF-16 string.
    Some(unsafe { pwstr_to_string(buffer.as_ptr()) })
}

/// Convert a null-terminated UTF-16 string pointer to a Rust String.
///
/// # Safety
/// `ptr` must be a valid null-terminated UTF-16 string or null.
unsafe fn pwstr_to_string(ptr: PCWSTR) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: The caller guarantees `ptr` is a valid null-terminated
    // UTF-16 string.
    let mut len = 0;
    unsafe {
        while *ptr.add(len) != 0 {
            len += 1;
        }
        let slice = std::slice::from_raw_parts(ptr, len);
        String::from_utf16_lossy(slice)
    }
}

/// Convert a Rust string to a null-terminated UTF-16 vector.
fn to_wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(width_mm: f64, height_mm: f64) -> PrintPage {
        PrintPage {
            pixels: Vec::new(),
            width: 0,
            height: 0,
            width_mm,
            height_mm,
            dpi: 300.0,
        }
    }

    #[test]
    fn test_paper_of_the_page() {
        // Number, width, height, and orientation for the driver.
        let chosen = |width, height| {
            let mut settings = DEVMODEW::default();
            choose_paper(&mut settings, &page(width, height));
            assert_ne!(settings.dmFields & DM_PAPERSIZE, 0);
            // SAFETY: All bits are valid for these numbers.
            let paper = unsafe { settings.Anonymous1.Anonymous1 };
            assert_eq!(paper.dmCopies, 1);
            let size = (paper.dmPaperSize, paper.dmPaperWidth, paper.dmPaperLength);
            (size, paper.dmOrientation == DMORIENT_LANDSCAPE as i16)
        };
        assert_eq!(chosen(210.0, 297.0), ((9, 2100, 2970), false));
        assert_eq!(chosen(297.0, 210.0), ((9, 2100, 2970), true));
        assert_eq!(chosen(215.9, 279.4), ((1, 2159, 2794), false));
        assert_eq!(chosen(100.0, 150.0), ((OWN_PAPER, 1000, 1500), false));
    }

    #[test]
    fn test_pages_start_at_the_edge_of_the_paper() {
        let area = page_area(&page(254.0, 127.0), [600, 300], [100, 50]);
        assert_eq!(area, [-100, -50, 6000, 1500]);
    }
}
