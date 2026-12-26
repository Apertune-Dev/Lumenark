# ADR-030: Load libgphoto2 for Tethering, but not on Windows

**Status:** Accepted
**Date:** 2026-12

## Context
Taking photos, live view, and most settings need commands that differ between manufacturers, and often
between models. ADR-017 left open how to do this. `mtp-rs` can send any command, but knows none of them.

## Decision
Use libgphoto2, which supports these commands for hundreds of cameras. Load it with `libloading` when
the user opens tethering, instead of linking it. Only the crate `lumenark-tether` knows it.

Leave tethering out of the build for Windows. A watched folder is the alternative there. Importing
photos from cameras stays with `mtp-rs` on all systems.

## Alternatives Considered
- **Own commands with `mtp-rs`:** They would work on more systems and need no C library. But the commands
  of Canon, Nikon, Sony, and others are not documented officially, and cannot be tested without a camera
  of each kind
- **`gphoto2` (gphoto2-rs):** Links the library, so the app could not start without it, and every
  computer that builds the app would need it
- **Shipping libgphoto2 for Windows:** There is no official version. It would have to be built and
  maintained here with its many drivers, and users would have to replace the driver of their camera
  with another tool, after which other software cannot use it

## Consequences
- Users of Linux and macOS install libgphoto2 themselves. The RPM package recommends it
- The app starts without it, and its license (LGPL) does not extend to the app
- `lumenark-tether` contains `unsafe` code. Every block says why it is correct
- Windows has no tethering until somebody solves the driver problem
