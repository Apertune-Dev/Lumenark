# Proposal: Print Module

**Status: draft**

## Why

Photographers expect to print their photos directly from the application
that edits them. Lumenark already has every building block for
high-quality print output: print sharpening presets (`PrintGlossy`,
`PrintMatte`), printer ICC profiles with rendering intent and black point
compensation (`PrinterProfile`), CMYK export, and soft proofing. What is
missing is the last mile: composing photos on a page and sending the
result to a printer.

The feature comparison lists a print module as a Lightroom Classic
feature that Capture One, darktable, and RawTherapee lack in the
comparison. A print module would close the gap between editing and
holding a physical print.

## What Changes

1. **Print module** — a fourth main module next to Library, Develop, and
   Export. It shows the selected photos (or the open photo) composed on
   a page, with a live preview.
2. **Layout engine** — page setup (paper size, orientation, margins) and
   layout templates: Single Image (one photo per page), Contact Sheet
   (grid of photos), and Picture Package (one photo in several sizes on
   one page).
3. **Print color management** — the existing `PrinterProfile` (ICC
   profile, rendering intent, black point compensation) and
   `ExportColor` choose the output color space. Print sharpening reuses
   `SharpenPreset::PrintGlossy`/`PrintMatte` with an amount control.
4. **Job submission** — the composed page is rendered and sent to a
   printer chosen from the printers the system knows. The submission
   mechanism is platform-specific; see `design.md`.
5. **Print to PDF** — the composed page can also be written to a PDF
   file, which works on every platform without a printer.

## Impact

- **Specs:** adds requirements to the `export` spec (printing is an
  output path like export) and the `ui-framework` spec (the new module).
- **Catalog:** no schema change. Print settings are UI state, like
  export presets are stored as files.
- **Dependencies:** new. A PDF writer and a platform print backend are
  new dependencies; `docs/dependencies.md` must be updated and their
  licenses checked against the Apache-2.0 policy. See `design.md`.
- **Platforms:** printing is the first feature that talks to native
  printer APIs on each OS. Linux and macOS share the IPP/CUPS path;
  Windows needs its own backend.
- **Existing code reused:** `Renderer` (pixel pipeline), `PrinterProfile`
  and `ExportColor` (color management), `OutputSharpening` (print
  sharpening), `encode_image` (page rasterization), the export module's
  preset and queue patterns.
