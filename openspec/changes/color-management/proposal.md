# Proposal: Color Management

## Why
All colors were treated as sRGB, 16-bit exports were PNG only, and curves and most blend modes
cut off light above white.

## What Changes
- Color profiles of JPEG and PNG files are applied when they are opened
- Exports can be sRGB, Display P3, Adobe RGB, or ProPhoto RGB, and contain the profile
- Export to TIFF with 16 or 8 bits, with metadata
- A setting for the color space or ICC profile of the screen
- Curves and all blend modes keep light above white

## Decisions
ADR-019.

## Not in this change
Opening TIFF files, soft proofing, and detecting the profile of the screen.
