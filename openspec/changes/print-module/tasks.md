# Tasks: Print Module

## Phase 1 — Foundation: layout, rendering, PDF

### Layout engine (lumenark-services, new module `print`)

- [x] `PageSetup` type: paper size (built-in list A4/A3/Letter/Legal + custom mm), orientation, margins
- [x] `LayoutTemplate` enum: `SingleImage`, `ContactSheet`, `PicturePackage`
- [x] `Placement { photo_index, rect_mm, rotation }` — pure geometry computed from page setup + photo aspect ratios
- [x] Single Image layout: scale-to-fit, rotate-to-fit, alignment options
- [x] Contact Sheet layout: rows × columns grid, cell spacing/padding, repeat-single-photo option
- [x] Picture Package layout: standard photo sizes, automatic arrangement
- [x] Tests: placements for each template at various paper sizes and aspect ratios; edge cases (photo larger than page, zero margins, many photos)

### Page rendering (lumenark-services `print`)

- [x] Render each placed photo through the existing `Renderer` at placement pixel size (mm × DPI / 25.4)
- [x] Apply print sharpening via existing `sharpen_for_export` + `OutputSharpening`
- [x] Convert to output color via existing `ExportColor` / `PrinterProfile` pipeline (at PDF encode time)
- [x] Composite photo pixels onto a paper-white page raster at the placement position
- [x] Tests: page pixel dimensions match paper size × DPI; photo lands at expected position; margins are paper white

### PDF output (lumenark-services `print`)

- [x] Add `printpdf` dependency; update `docs/dependencies.md`
- [x] Write composed pages to a PDF file (one PDF page per print page, correct physical size)
- [x] Tests: generated PDF parses back with correct page count and page sizes

### Print module UI (lumenark-app, new module `print`)

- [x] Add `Module::Print` to the module switcher
- [x] Settings panel: template, page setup, color management, sharpening, DPI
- [x] Page preview with page navigation (guides deferred to Phase 4)
- [x] Filmstrip of photos to print (from Library selection or open photo) — implemented in Phase 4
- [x] "Save as PDF" button

## Phase 2 — Direct submission: Linux/macOS (IPP)

- [x] Define `PrintBackend` trait: `printers()`, `submit(job)`
- [x] Add `ipp` dependency (blocking `client` feature with ureq, no reqwest conflict); update `docs/dependencies.md`
- [x] `IppBackend`: printer discovery via CUPS at `ipp://localhost:631/` using `CupsGetPrinters`
- [x] `IppBackend`: submit job as PDF (`application/pdf`) with copies job attribute
- [x] Printer chooser in the Print module settings (with default printer preselected)
- [x] "Print" button submits via the backend; copies spinner
- [ ] Tests: IPP request construction against a mock IPP server
- [ ] Manual check on Linux with a real or CUPS-PDF printer

## Phase 3 — Direct submission: Windows (GDI)

- [x] Add `Win32_Graphics_Printing` and `Win32_Storage_Xps` to `windows-sys` features
- [x] `GdiBackend`: printer discovery via `EnumPrintersW` (level 4, local + connections)
- [x] `GdiBackend`: job submission via CreateDCW/StartDocW/StartPage/StretchDIBits/EndPage/EndDoc in a documented `unsafe` module
- [x] Refactor: `PrintJob` now carries `Vec<PrintPage>` (raw RGB pixels) instead of PDF bytes; IPP backend builds PDF internally; `page_to_print_page()` converts `RenderedPage` → `PrintPage` via lossless PNG roundtrip
- [x] Cross-checked with `cargo check --target x86_64-pc-windows-msvc` via a standalone crate (C deps prevent full workspace cross-check on Linux)
- [ ] Manual check on Windows with a real printer

## Phase 4 — Polish

- [x] Print presets via `PresetStore` (named, stored next to export presets) — `PrintPreset` type, 6 built-in presets, full UI with save/rename/delete
- [x] Picture Package configuration UI — add/remove cells, choose standard sizes, set counts and spacing
- [x] Page preview guides — margin rectangle and cell borders, toggleable
- [ ] Caption below the photo (Single Image layout) — needs text rendering in the pipeline
- [x] Filmstrip of photos to print (from Library selection or open photo) — `open_print()` collects IDs, `load_print_photos()` loads from catalog, filmstrip UI with thumbnails and click-to-navigate
- [x] `docs/roadmap.md` status updated
- [x] `docs/feature-comparison.md` print module row updated

## Review (every phase)

- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
- [ ] `python3 scripts/check_docs.py`
