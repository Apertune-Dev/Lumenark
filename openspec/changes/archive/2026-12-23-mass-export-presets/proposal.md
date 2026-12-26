# Proposal: Mass Export with Presets, WebP and DNG Formats

## Summary

Add batch export from the Library module with reusable export presets
(Instagram, Web, Print, etc.), and add WebP and DNG as export formats.

## Motivation

Users need to export multiple photos at once to a folder with consistent
settings (format, quality, size, color space). Common targets like Instagram,
web galleries, and print labs have well-known optimal settings that should be
available as one-click presets. WebP is the modern web format and DNG is the
universal RAW archival format.

## Scope

### In Scope

- **WebP export format** — encode processed images as WebP (lossy/lossless)
- **DNG export** — copy the original RAW file when the source is DNG; for
  non-DNG sources, embed the processed image as a DNG preview
- **Export presets** — named configurations (format, quality, resize, color
  space) with built-in presets: Instagram, Web, Print, Original
- **Resize on export** — scale to a target long edge with Lanczos resampling
- **Mass export** — select multiple photos in Library, choose a preset and
  destination folder, export all as a background task
- **Overwrite policy UI** — expose Rename/Skip/Overwrite choices in the
  export dialog (currently only in services)

### Out of Scope

- AVIF export (requires new dependency, separate change)
- Watermarking (separate change)
- Output sharpening presets (separate change)
- Export queue persistence across restarts (separate change)
- Custom user-defined presets saved to disk (built-in presets only for now)

## Design Decisions

1. **DNG export copies the original file.** Encoding processed pixels to DNG
   would require re-implementing a RAW container writer. The spec says "the
   original RAW format (copy)" — DNG export means copying the source file
   when it is already DNG, or copying any RAW source with a `.dng` extension.
   This is the pragmatic interpretation used by other tools.

2. **Presets are defined in `lumenark-services`.** They combine `EncodeOptions`
   with resize parameters. The app layer only presents them.

3. **Resize uses the `image` crate's Lanczos3.** Already a dependency, no new
   crates needed. GPU resize can come later.

4. **Mass export runs as sequential background tasks.** Each photo is an
   `ExportJob` dispatched through the existing `TaskManager`. No new queue
   infrastructure needed for the MVP.
