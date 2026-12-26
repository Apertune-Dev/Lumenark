# ADR-021: Lens Correction with the Data of Lensfun, but Not Its Library

**Status:** Accepted, amended by ADR-038 and ADR-042
**Date:** 2026-12

## Context
Lens correction needs measured data for each lens. The only large open collection is the
database of Lensfun. Its data is licensed under CC BY-SA 3.0, its library under LGPLv3.

## Decision
1. **The database is built into the app**, as a separate file with its own license and a
   notice. The formulas are implemented in `lumenark-image`.
2. **The lens is corrected first**, in the same sampling step as crop and rotation. Masks
   belong to the corrected photo.
3. **The values of a profile are saved with the edits**, not only the name of the lens.
4. **A profile is never applied without the user**, and never offered if it is unclear
   which lens was used.

## Rationale
- **One step:** Pixels are interpolated once, which keeps photos sharp and is fast
- **Repeatable:** A newer database does not change finished photos
- **No surprise:** Many cameras correct JPEG photos themselves. A second correction
  would bend them in the other direction

## Alternatives Considered
- **The Lensfun library, or its port to Rust:** Rejected. The LGPL is not accepted for Rust
  crates, see the dependency policy
- **Masks in positions of the file:** Would keep them in place when the correction changes, but
  gradients would be bent on the screen

## Consequences
- The edit graph has version 5. Older versions of the app cannot read it
- Masks have to move when the correction changes, see ADR-038
- The database has to be updated with `assets/lensfun/update.sh`
