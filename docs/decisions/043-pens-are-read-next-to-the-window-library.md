# ADR-043: Pens Are Read Next to the Window Library

**Status:** Accepted
**Date:** 2026-12

## Context
Desktops on Wayland send the pen of a drawing tablet only to programs that ask for tablets. `winit` 0.30
does not, so a pen moved the cursor in Lumenark, but could not click. KWin stopped to imitate a mouse,
and Mutter never did. On other systems, a pen works like a mouse, but without pressure.

## Decision
1. **An own crate reads pens:** `lumenark-pen`. It shares the connection of `winit` to the desktop,
   because positions are only sent to the connection of the window. It has an own queue and thread
2. **An `egui` plugin turns pens into a mouse** for each window. All tools and widgets work unchanged
3. **The lower button is the middle mouse button,** which moves the photo everywhere. The upper one is
   the right button, and the eraser removes from masks
4. **The thread ends before the window library closes the connection,** when `egui` announces the end

## Alternatives Considered
- **`winit` 0.31:** Supports pens on Wayland and Windows, but is a beta, and `eframe` needs 0.30
- **`octotablet`:** Has one release with older dependencies, and no mouse for the rest of the app
- **X11 through Xwayland:** Works with pens, but gives up HDR and sharp text at fractional scales

## Consequences
- `smithay-client-toolkit` must have the same version as in `winit`. Otherwise, title bars are mistaken
  for the second window
- When `eframe` uses `winit` 0.31, the module for Wayland can be removed
