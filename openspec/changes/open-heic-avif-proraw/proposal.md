# Proposal: Open HEIC, AVIF, and Apple ProRAW

## Why

- iPhones save HEIC photos by default, and newer cameras offer them. The app could not open them, nor
  AVIF photos, not even its own exports
- Apple ProRAW is a DNG file, but newer iPhones compress it with JPEG XL. The app showed only the small
  preview in these files. ProRAW photos also got sharpening and noise reduction, which the phone had
  already done

## What Changes

- HEIC (`.heic`, `.heif`, `.hif`) and AVIF photos can be opened and imported, with thumbnails, metadata,
  color profiles, 10 bits per channel, and brighter highlights for HDR
- HEIC needs a decoder of the system, because its compression is patented. If it is missing, a message
  says what to install
- A RAW and a HEIC file with the same name become one photo, like RAW and JPEG
- DNG files with JPEG XL are developed from their full data
- RAW photos that the camera or another app has already processed start without sharpening and noise
  reduction. This is recognized by finished colors for each pixel

## Not Included

- Exporting HEIC, because writing it needs a patent license as well
- Bursts, live photos, depth, and pictures made of overlapping parts
- Installing the decoder

## Impact

- New crate `lumenark-heif`, and new dependencies `rav1d` and `jxl-oxide` (ADR-040)
- Photos that are already in the library stay the same
