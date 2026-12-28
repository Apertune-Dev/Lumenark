//! GDI backend for Windows, using the print spooler and GDI rendering.
//!
//! Printer discovery uses `EnumPrintersW` from winspool.drv. Job submission
//! opens a printer DC with `CreateDCW`, then draws each page with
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
    BITMAPINFO, BITMAPINFOHEADER, CreateDCW, DIB_RGB_COLORS, DeleteDC, GetDeviceCaps, HDC,
    PHYSICALHEIGHT, PHYSICALWIDTH, SRCCOPY, StretchDIBits,
};
use windows_sys::Win32::Graphics::Printing::{
    EnumPrintersW, PRINTER_ENUM_CONNECTIONS, PRINTER_ENUM_LOCAL, PRINTER_INFO_4W,
};
use windows_sys::Win32::Storage::Xps::{DOCINFOW, EndDoc, EndPage, StartDocW, StartPage};
use windows_sys::core::PCWSTR;

use super::{PrintBackend, PrintError, PrintJob, PrintPage, PrinterInfo};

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

    fn submit(&self, job: &PrintJob) -> Result<(), PrintError> {
        if job.pages.is_empty() {
            return Err(PrintError::JobRejected("No pages to print".to_string()));
        }

        // Convert the printer name to a wide string.
        let wide_name = to_wide(&job.printer);
        let job_name_wide = to_wide(&job.job_name);

        // SAFETY: `wide_name` is a valid null-terminated UTF-16 string.
        // CreateDCW with null driver and port uses the printer name.
        let dc = unsafe { CreateDCW(ptr::null(), wide_name.as_ptr(), ptr::null(), ptr::null()) };
        if dc.is_null() {
            return Err(PrintError::PrinterNotFound(job.printer.clone()));
        }

        // SAFETY: `dc` is a valid printer DC. All GDI calls below are
        // paired correctly (StartDoc/EndDoc, StartPage/EndPage) and
        // DeleteDC is called on every path via the guard.
        let result = unsafe { submit_to_dc(dc, job, &job_name_wide) };

        // SAFETY: `dc` was created by CreateDCW and not yet deleted.
        unsafe {
            DeleteDC(dc);
        }
        result
    }
}

/// Submit all pages to an open printer DC.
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
        if unsafe { StartPage(dc) } <= 0 {
            // SAFETY: `dc` is valid and inside a StartDocW pair.
            unsafe {
                EndDoc(dc);
            }
            return Err(PrintError::JobRejected("StartPage failed".to_string()));
        }

        let draw_result = unsafe { draw_page(dc, page) };

        // SAFETY: `dc` is valid and inside a StartPage pair.
        unsafe {
            EndPage(dc);
        }
        draw_result?;
    }

    // SAFETY: `dc` is valid and inside a StartDocW pair.
    if unsafe { EndDoc(dc) } <= 0 {
        return Err(PrintError::JobRejected("EndDoc failed".to_string()));
    }
    Ok(())
}

/// Draw one page onto the printer DC using StretchDIBits.
///
/// # Safety
/// `dc` must be a valid printer DC inside a StartPage/EndPage pair.
unsafe fn draw_page(dc: HDC, page: &PrintPage) -> Result<(), PrintError> {
    // Get the physical page size in device units (pixels at printer DPI).
    // SAFETY: `dc` is a valid printer DC.
    let (phys_w, phys_h) = unsafe {
        (
            GetDeviceCaps(dc, PHYSICALWIDTH as i32),
            GetDeviceCaps(dc, PHYSICALHEIGHT as i32),
        )
    };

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

    // Scale the image to fill the physical page.
    // SAFETY: `dc` is valid, `dib_pixels` and `bmi` are valid for the
    // duration of the call, and the dimensions are correct.
    let result = unsafe {
        StretchDIBits(
            dc,
            0,
            0,
            phys_w,
            phys_h,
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
