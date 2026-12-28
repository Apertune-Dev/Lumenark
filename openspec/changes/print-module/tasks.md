# Tasks: Print Module

## Phase 1 — Foundation: layout, rendering, PDF

### Layout engine (lumenark-services, new module `print`)

- [ ] `PageSetup` type: paper size (built-in list A4/A3/Letter/Legal + custom mm), orientation, margins
- [ ] `LayoutTemplate` enum: `SingleImage`, `ContactSheet`, `PicturePackage`
- [ ] `Placement { photo_index, rect_mm, rotation }` — pure geometry computed from page setup + photo aspect ratios
- [ ] Single Image layout: scale-to-fit, rotate-to-fit, alignment options
- [ ] Contact Sheet layout: rows × columns grid, cell spacing/padding, repeat-single-photo option
- [ ] Picture Package layout: standard photo sizes, automatic arrangement
- [ ] Tests: placements for each template at various paper sizes and aspect ratios; edge cases (photo larger than page, zero margins, many photos)

### Page rendering (lumenark-services `print`)

- [ ] Render each placed photo through the existing `Renderer` at placement pixel size (mm × DPI / 25.4)
- [ ] Apply print sharpening via existing `sharpen_for_export` + `OutputSharpening`
- [ ] Convert to output color via existing `ExportColor` / `PrinterProfile` pipeline
- [ ] Composite photo pixels onto a paper-white page raster at the placement position
- [ ] Tests: page pixel dimensions match paper size × DPI; photo lands at expected position; margins are paper white

### PDF output (lumenark-services `print`)

- [ ] Add `printpdf` dependency; update `docs/dependencies.md`
- [ ] Write composed pages to a PDF file (one PDF page per print page, correct physical size)
- [ ] Tests: generated PDF parses back with correct page count and page sizes

### Print module UI (lumenark-app, new module `print`)

- [ ] Add `Module::Print` to the module switcher
- [ ] Settings panel: template, page setup, color management, sharpening, DPI
- [ ] Page preview with guides (margins, cell borders) and page navigation
- [ ] Filmstrip of photos to print (from Library selection or open photo)
- [ ] "Save as PDF" button

## Phase 2 — Direct submission: Linux/macOS (IPP)

- [ ] Define `PrintBackend` trait: `printers()`, `submit(job)`
- [ ] Add `ipp` dependency (or plan the `lp` command fallback); update `docs/dependencies.md`
- [ ] `IppBackend`: printer discovery via CUPS at `ipp://localhost:631/`
- [ ] `IppBackend`: submit job as PDF (`application/pdf`) with copies/media job attributes
- [ ] Printer chooser in the Print module settings
- [ ] "Print" button submits via the backend
- [ ] Tests: IPP request construction against a mock IPP server
- [ ] Manual check on Linux with a real or CUPS-PDF printer

## Phase 3 — Direct submission: Windows (GDI)

- [ ] Add `Win32_Graphics_Printing` to `windows-sys` features
- [ ] `GdiBackend`: printer discovery via `EnumPrinters`
- [ ] `GdiBackend`: job submission via CreateDCW/StartDocW/StartPageW/StretchDIBits/EndDocW in a small documented `unsafe` wrapper
- [ ] Manual check on Windows with a real printer

## Phase 4 — Polish

- [ ] Print presets via `PresetStore` (named, stored next to export presets)
- [ ] Caption below the photo (Single Image layout)
- [ ] `docs/roadmap.md` status updated
- [ ] `docs/feature-comparison.md` print module row updated

## Review (every phase)

- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
- [ ] `python3 scripts/check_docs.py`
