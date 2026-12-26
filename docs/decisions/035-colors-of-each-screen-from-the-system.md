# ADR-035: Colors of Each Screen from the System

**Status:** Accepted, amended by ADR-037
**Date:** 2026-12

## Context
The user had to choose the colors of the screen, and there was one choice for all screens. Most
people do not know what to choose, and the second window is meant for another screen. Macs were
limited to sRGB, because `wgpu` marks windows as sRGB (ADR-034).

## Decision
1. **The app uses the ICC profile that is set in the system** for the screen that shows the middle
   of a window. Each window has its own. The user can choose something else for each screen.
2. **Windows are Display P3 on macOS.** The app sets the color space of the layer of `wgpu` itself
   for every frame, because `egui` has no option for it.
3. **On Wayland, the app uses sRGB,** which desktops expect. They do not tell where a window is.
4. **All of it is in `lumenark-screen`,** with `windows-sys`, `x11rb`, and `objc2`. Others already
   use them.

## Rationale
- **Nothing to set up:** Calibration programs and vendors set the profile in the system
- **Same colors as in other apps,** because these use the same profile

## Alternatives Considered
- **Convert to the profile of each screen on macOS:** Rejected. macOS already does that, also for
  windows on two screens
- **An own version of `egui` that sets the color space:** Rejected, because it has to be kept up to
  date. An option in `egui` would be best
- **The color management protocol of Wayland:** Needs access to the surface of the window, and only
  some desktops support it. Possible later

## Consequences
- Setting the color space on macOS depends on how `wgpu` creates its layer. If that changes, the app
  falls back to sRGB
- Buttons are slightly more saturated on macOS
- Photos are still limited to sRGB on Windows with HDR, and on Wayland
