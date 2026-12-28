# Enlargement in Prints

## Why
Photos with few pixels, for example after a strong crop, look soft in large prints. The export can enlarge them with a network
(ADR-060), but prints from the app could not.

## What Changes
- **Enlarge with AI** in the Print module, which print presets keep
- Prints are prepared in the background, with progress and a way to stop. Closing the app asks what to do with them
- Prints remove noise with the network if the edits ask for it, like exports
- Fixed: PDF files, and prints on Linux and macOS, had only about 85 pixels per inch on A4, no matter which resolution was chosen
- Fixed: photos that were turned to fit the page or cropped were stretched

## Impact
- Specs: `export`
- Code: `print/render.rs`, `print/job.rs`, `print/pdf.rs`, and `export/enlarge.rs` in `lumenark-services`; `print.rs` in `lumenark-app`
