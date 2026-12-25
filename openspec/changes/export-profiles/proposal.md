# Proposal: Rec. 2020 and Own Profiles for Exports

## Why

Exports offer four color spaces. Rec. 2020 is missing, which video and HDR workflows use. Some
print labs ask for files in the ICC profile of their printer, which was only possible with another
program.

## What Changes

- Rec. 2020 is a color space for exports.
- "Profile…" in the export settings chooses an ICC file (`.icc`, `.icm`) of the user. Exports are
  converted to it and contain it.
- An intent chooses what happens to colors that the printer cannot print.
- Presets and settings profiles remember the ICC file.
- Soft proofs use the same conversion as exports, so they show what is in the file. It is also more
  exact than before.
- Fix: TIFF files whose color profile is larger than the photo were opened as sRGB.

## Not Included

- CMYK profiles
- Black point compensation
- ICC files in backups
