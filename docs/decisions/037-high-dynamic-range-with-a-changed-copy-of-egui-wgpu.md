# ADR-037: High Dynamic Range with a Changed Copy of egui-wgpu

**Status:** Accepted
**Date:** 2026-12

## Context
RAW photos contain highlights that are brighter than white (ADR-019). HDR screens can show them, and
`wgpu` supports windows for them on Linux, Windows, and macOS. But `egui-wgpu` always chooses an
ordinary window with 8 bits, and has no option for others. Files also cut these highlights off.

## Decision
1. **HDR is a property of the screen or the file,** like a color space. Edits stay the same, and so
   does their format. Only the last step differs: instead of getting closer to white, the curve of a
   photo goes on above it, up to what the screen can show.
2. **`vendor/egui-wgpu` is a copy with small changes.** `egui` draws into a texture with floating
   point numbers, and a last pass turns it into what the window expects: HDR10 on Linux, and linear
   light on Windows and macOS. All changes are marked with "Lumenark". The change that adds the
   copy is separate, so a comparison shows the rest.
3. **The desktop tells whether HDR is on,** through the color management protocol of Wayland. The
   graphics driver does not: it offers HDR on every screen. `lumenark-screen` has its own connection
   for this, without `unsafe` code. On Windows and macOS, `wgpu` knows it.
4. **HDR is off until the user turns it on,** because it has not been tried on real screens.
5. **JPEG files contain the usual photo and a gain map** (Ultra HDR and ISO 21496-1). **AVIF files
   contain HDR10** with 10 bits. Highlights in files are up to about five times as bright as white
   (1000 cd/m²).

## Rationale
- **HDR10 on Linux:** GNOME and KDE both support it, and its brightness has a clear meaning
- **Gain maps:** One file looks right everywhere, and browsers and phones know it

## Alternatives Considered
- **Wait for `egui`:** There is no plan for HDR in it
- **An own window only for photos:** Would lose zooming, brushes, and overlays on the photo
- **The surface of the window for asking the desktop:** Needs `unsafe` code. The size of the screen
  is enough to find it
- **HDR10 in PNG, or JPEG XL:** Few apps show them right

## Consequences
- The copy has to be updated together with `egui`
- GNOME does not tell how bright a screen gets. Highlights are four times as bright as white then,
  unless the user chooses the brightness of the screen
- With two screens of the same size on Wayland, HDR is used if one of them has it. The desktop
  converts the window for the other one
- HDR needs GNOME 48 or KDE Plasma 6.3, and Mesa 25.1: Fedora 42 and Ubuntu 25.10 or later
