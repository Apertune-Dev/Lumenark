# ADR-034: sRGB While the System Converts Colors

**Status:** Accepted, amended by ADR-035
**Date:** 2026-12

## Context
The user chooses the color space or the ICC profile of the screen (ADR-019). This is only right if
the system passes colors on unchanged. macOS always converts colors, because `wgpu` marks windows
as sRGB. Windows does it if HDR or automatic color management is on. Colors were then converted
twice.

## Decision
1. **The app asks the system who converts colors, and uses sRGB if the system does.** The choice
   of the user is kept.
2. **The crate `lumenark-screen` asks Windows with `windows-sys`.** Only this crate contains
   the `unsafe` code for it.
3. **On Linux, the settings explain when to choose sRGB.** Desktops have no common way to ask.

## Rationale
- **Nothing to set up:** Most users do not know which programs convert colors
- **Safe:** sRGB is never wrong while the system converts, only less saturated than possible

## Alternatives Considered
- **Windows with a larger color space, or 16 bits for HDR:** Better, but `egui` chooses the format
  of the window and offers no other. Possible later
- **Only explain it in the settings:** Rejected. HDR is turned on and off often

## Consequences
- Photos are limited to sRGB on Macs, and on Windows with HDR
- An own ICC profile has no effect there. The profile that is set in the system is used
