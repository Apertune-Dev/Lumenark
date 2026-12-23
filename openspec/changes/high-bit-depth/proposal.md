# Proposal: High Bit Depth

## Why
Photos were edited with 8 bits per channel. Highlights of RAW files could not be
recovered, and strong edits showed steps between tones.

## What Changes
- All photos are edited in linear light with 16-bit floating point numbers
- RAW photos keep light above white, and bring it back with a lower exposure or the
  Highlights control
- PNG files with 16 bits per channel keep them when opened and exported
- The export panel has a choice between 16 and 8 bits for PNG

## Decisions
ADR-018.

## Not in this change
TIFF, color management, and larger color spaces for display and export.
