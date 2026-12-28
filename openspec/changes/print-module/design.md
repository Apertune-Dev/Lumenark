# Design: Print Module

## How other applications do it

| Application | Layouts | Color management | Job submission |
|---|---|---|---|
| Lightroom Classic | Single Image, Contact Sheet, Picture Package, Custom | Printer ICC profile, rendering intent, BPC | Native printer APIs per OS |
| darktable | Single image with border/position | Export profile + printer ICC profile, 4 intents | CUPS on Linux/macOS |
| digiKam | Print wizard via KIPI | Printer profile | CUPS/KDE print dialog |
| GIMP | Size, position, resolution | Printer profile | System print dialog |

Lightroom is the reference for the layout engine. darktable proves that
CUPS submission works for a photo editor on Linux/macOS.

## Architecture

Printing splits into two independent parts:

```
┌─────────────────────────────────┐
│  Layout engine (platform-free)  │  Page setup, templates, photo placement.
│  Render + color-manage pages    │  Reuses Renderer, PrinterProfile,
│  Rasterize each page            │  OutputSharpening, encode_image.
└──────────────┬──────────────────┘
               │ page images (RGB pixels + DPI)
┌──────────────▼──────────────────┐
│  Job submission (per-OS)        │  Linux/macOS: IPP to CUPS.
│                                 │  Windows: GDI / winspool.
│  Also: write pages to PDF       │  Works everywhere, no printer needed.
└─────────────────────────────────┘
```

The layout engine lives in `lumenark-services` (it combines rendering,
color management, and geometry — a workflow). The job submission lives
behind a trait in `lumenark-services` with platform implementations,
following the `TrashMover` pattern (ADR-036) where the service defines
the interface and the platform provides the implementation.

## Layout engine

### Page setup

- **Paper size:** A4, A3, Letter, Legal, and custom width/height in
  millimeters. A built-in list covers the common sizes; custom sizes
  cover the rest.
- **Orientation:** portrait or landscape.
- **Margins:** top, bottom, left, right in millimeters. The printable
  area is the paper minus margins.

### Layout templates

- **Single Image.** One photo per page, scaled to fit the printable area
  while keeping its aspect ratio. The photo can be rotated to best fit
  (portrait photo on landscape page and vice versa). Options: horizontal
  and vertical alignment within the printable area, and an optional
  caption below the photo.
- **Contact Sheet.** A grid of cells (rows × columns) on one page. Each
  selected photo fills one cell, scaled to fit while keeping its aspect
  ratio. Options: cell spacing, cell padding, and whether to repeat a
  single photo in every cell.
- **Picture Package.** One photo repeated in several cell sizes on one
  page (e.g. a large portrait plus small wallet-size copies). The user
  picks from standard photo sizes (10×15 cm, 13×18 cm, 15×20 cm, 20×25
  cm, 20×30 cm, 30×40 cm); the engine arranges them on the page.

Templates are an enum; each template computes a list of
`Placement { photo_index, rect_mm, rotation }` from the page setup and
the photos' aspect ratios. The layout computation is pure geometry —
unit-testable without rendering.

### Per-photo settings

- **Print sharpening:** none, glossy, or matte, with an amount
  (reuses `OutputSharpening` and `SharpenPreset`).
- **Rotation:** follow the photo's orientation, or force portrait/
  landscape.

### Page-level settings

- **Output color:** an `ExportColor` (standard space or `PrinterProfile`
  with ICC path, rendering intent, and black point compensation).
- **Resolution (DPI):** the rasterization resolution of the page, default
  300 DPI. Higher DPI means more pixels and slower rendering; the printer
  driver may resample anyway.
- **Guides (preview only):** show margins, cell borders, and dimensions
  in the preview. Guides are never printed.

## Rendering a page

1. For each photo on the page, render the edit graph at the pixel size
   the placement needs (placement size in mm × DPI / 25.4), using the
   existing `Renderer`.
2. Apply print sharpening (`sharpen_for_export` with the chosen preset)
   at the target pixel size.
3. Convert to the output color space (`ExportColor` → ICC transform,
   reusing the export color pipeline).
4. Composite the photo pixels onto the page raster at the placement
   position. The page raster starts as paper white.
5. The result is one RGB image per page plus the page's physical size
   and DPI.

All of this reuses existing `lumenark-image` functions. The only new
code is the compositing step (placing one image onto a larger canvas at
a position) and the layout computation.

## Job submission

### Print to PDF (all platforms)

The composed pages are written to a PDF file with `printpdf` (MIT AND
BSD-3-Clause, pure Rust). Each page is embedded as a JPEG or Flate
image at the page's physical size. The user can then print the PDF from
any viewer. This path needs no printer APIs at all and is the fallback
when direct submission is unavailable.

### Direct submission — Linux and macOS: IPP

CUPS is the print system on both Linux and macOS. The pure-Rust `ipp`
crate (MIT/Apache-2.0) speaks IPP (RFC 8011) directly — no linking to
libcups (LGPL), which fits the project's license policy (pure Rust
preferred; LGPL C libraries only when runtime-loaded with no pure-Rust
alternative, ADR-030/048 pattern).

- **Printer discovery:** IPP Get-Printer-Attributes against the local
  CUPS server (`ipp://localhost:631/`), or the `ipp` crate's printer
  enumeration. Printers the user added to the system appear here.
- **Job submission:** IPP Print-Job with the page raster as
  `application/vnd.cups-raster` or as a PDF (`application/pdf`). PDF is
  simpler: CUPS converts it through its filter chain to the printer's
  native format. Sending PDF means the app does not need to implement
  the CUPS raster format.
- **Job options:** copies, media (paper size), and quality are passed as
  IPP job attributes.

**Risk:** the `ipp` crate's maturity for print-job submission (as
opposed to printer discovery) needs verification during implementation.
Fallback: generate the PDF and hand it to `lp` (the CUPS command-line
tool, present on every Linux/macOS with CUPS) via `std::process::Command`,
the same pattern as `video_player.rs` uses for `open`. This keeps the
app pure-Rust with no new crate dependency for submission.

### Direct submission — Windows

Windows has no IPP client in the OS for arbitrary apps; the native API
is the print spooler (winspool.drv) with GDI rendering. The project
already depends on `windows-sys` with `Win32_Graphics_Gdi`.

- **Printer discovery:** `EnumPrinters` via `windows-sys`
  (`Win32_Graphics_Printing` feature, to be added).
- **Job submission:** open a printer DC (`CreateDCW`), then
  `StartDocW`/`StartPageW`/`EndPageW`/`EndDocW`, drawing each page with
  `StretchDIBits`. The page raster is sent as a device-independent
  bitmap (DIB). This is the classic GDI printing path and works with
  every Windows printer driver.
- The GDI calls are `unsafe` FFI; they go in a small, documented wrapper
  module per the project's `unsafe` rule, behind the same submission
  trait as the IPP path.

**Alternative considered:** send the PDF to the default PDF viewer's
print verb via shell execute. Rejected for direct submission because it
leaves the app and shows another program's dialog; kept as the PDF
path's natural next step for the user.

### The submission trait

```rust
pub trait PrintBackend {
    fn printers(&self) -> Vec<PrinterInfo>;
    fn submit(&self, job: &PrintJob) -> Result<(), PrintError>;
}
```

`PrintJob` carries the rendered pages (RGB pixels, width/height, DPI),
the physical page size, the printer name, copies, and the job name.
Implementations: `IppBackend` (Linux/macOS), `GdiBackend` (Windows),
and `PdfBackend` (all platforms, writes a file instead of printing).
The app picks the backend per OS at startup, like `TrashMover`.

## UI: the Print module

A fourth entry in the module switcher (Library, Develop, Export, Print).
The module shows:

- **Left: settings panel.** Layout template, page setup (paper,
  orientation, margins), per-template options, color management
  (profile, intent, BPC), print sharpening, DPI, printer chooser,
  copies. Organized like the Export module's settings.
- **Center: page preview.** The composed page rendered at screen
  resolution, with optional guides. Page navigation when there are
  multiple pages.
- **Bottom: filmstrip** of the photos to print (the current selection
  from the Library, or the open photo from Develop). Reorder by
  dragging; remove photos from the job.
- **Print button** submits the job; **PDF button** writes a PDF file.

Print settings persist as a named-preset system like export presets
(`PresetStore`), stored next to the export presets.

## Dependencies

| Need | Crate | License | Notes |
|---|---|---|---|
| PDF writing | `printpdf` | MIT AND BSD-3-Clause | Pure Rust. PDF path and IPP PDF submission |
| IPP client (Linux/macOS) | `ipp` | MIT/Apache-2.0 | Pure Rust. Printer discovery + job submission via CUPS |
| Windows printing | `windows-sys` (existing) | MIT OR Apache-2.0 | Add `Win32_Graphics_Printing` feature. GDI print path |

All three fit the Apache-2.0 policy. `docs/dependencies.md` must be
updated. No LGPL code is linked: the IPP path is pure Rust, and the
Windows path uses the OS API through the already-accepted `windows-sys`.

## Privacy

Printing is entirely local: page rendering happens on the machine, and
job submission talks only to the local print system (CUPS on
localhost, the Windows spooler). No photo data leaves the machine
except to the printer the user chose. This matches the project's
privacy rules — no hosted service is involved.

## Phases

1. **Foundation:** layout engine (page setup + Single Image), page
   rendering, PDF output. No printer APIs. Delivers "print to PDF" on
   all platforms.
2. **Direct submission, Linux/macOS:** IPP backend (or `lp` fallback).
   Printer discovery and job submission.
3. **Direct submission, Windows:** GDI backend behind the same trait.
4. **More layouts:** Contact Sheet and Picture Package templates.
5. **Polish:** print presets, caption, guides, multi-page navigation.

Each phase is separately shippable. Phase 1 alone already delivers
value (layout + color management + PDF) without any platform risk.

## Testing

- **Layout:** pure geometry tests — placements for each template at
  various paper sizes and photo aspect ratios; edge cases (photo
  larger than the page, zero margins, many photos on a contact sheet).
- **Rendering:** a rendered page has the expected pixel dimensions for
  its paper size and DPI; the photo lands at the expected position;
  paper white fills the margins.
- **Color:** a page rendered with a printer profile differs from the
  same page in sRGB; black point compensation changes near-black
  values.
- **PDF:** the generated PDF opens and has the right page count and
  page sizes (verified by parsing it back with `printpdf`'s reader or
  a PDF parser in tests).
- **Submission:** manual verification with a real printer (or a
  CUPS PDF printer on Linux) — the job appears, pages print in order,
  colors match the soft proof. Automated tests cover the IPP request
  construction against a mock IPP server, like `walkers` tests tile
  HTTP against a mock.
- **Windows GDI:** manual verification on Windows; the wrapper is
  thin enough that unit tests cover only the safe parts (page raster
  preparation).
