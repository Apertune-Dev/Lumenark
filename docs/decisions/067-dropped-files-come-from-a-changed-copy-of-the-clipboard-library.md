# ADR-067: Dropped Files Come from a Changed Copy of the Clipboard Library

**Status:** Accepted
**Date:** 2026-12

## Context
Files can be dragged from the file browser of the system into the Library. `winit` 0.30 reports them on
Windows, macOS, and X11, but not on Wayland, which GNOME and KDE use. There, a window has to ask for a
*data device*. `smithay-clipboard` has one for every window already, because it also serves the
clipboard, but it ignores files.

## Decision
1. **`vendor/smithay-clipboard` is a copy with small changes.** It accepts files above the main window
   and passes on their addresses. All changes are marked with "Lumenark". The commit that adds the copy
   is separate, so a comparison shows the rest
2. **An `egui` plugin adds the files to the input of the window,** as `winit` does on other systems. So
   everything after it is the same on all systems
3. **Files are always copied, never moved,** in what the app answers to the other program. It must not
   delete originals after a drop

## Rationale
- **GNOME serves one data device of each program:** Mutter sends dragged files only to one, and a new
  one replaces the one before. A second one next to the clipboard, like `lumenark-pen` does for pens
  (ADR-043), would either get no files or break pasting text

## Alternatives Considered
- **`winit` 0.31:** `eframe` needs 0.30
- **An own data device:** See above
- **X11 through Xwayland:** Gives up HDR and sharp text at fractional scales

## Consequences
- The copy has to be updated together with `egui`, which decides its version
- When `eframe` uses a `winit` that reports files on Wayland, the copy can be removed
