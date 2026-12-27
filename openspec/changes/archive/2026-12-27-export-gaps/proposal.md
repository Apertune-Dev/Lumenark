# Proposal: WebP Quality and Export Destinations

## Why

- WebP files were always lossless, so they were much larger than needed for the web, and the quality in the export
  settings did nothing
- Exports only went to one folder. Photos of a whole project had to be sorted again by hand

## What Changes

- WebP files have a quality from 1 to 100, and a switch for lossless files. The preset "Web (WebP)" has quality 80
- Exports can go to one folder, to folders like the virtual ones in the Library, or next to the originals

## Impact

- The settings, presets, and the export queue have new fields. Files of older versions can still be read
- No new library: libwebp does both
