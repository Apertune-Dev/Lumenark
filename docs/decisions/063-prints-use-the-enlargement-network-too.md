# ADR-063: Prints Use the Enlargement Network Too

**Status:** Accepted
**Date:** 2026-12

## Context
ADR-060 made enlargement a part of the export. Large prints were a reason for it, but prints from the app only used
interpolation, so users had to export an enlarged file and print it with another program.

## Decision
1. **Prints use the same network, in the same place:** after all edits and the crop, and before print sharpening. All other rules of
   ADR-060 stay
2. **The size comes from the page.** A photo is enlarged to the pixels that its place on the paper needs at the chosen resolution, and only if
   it has fewer. Users choose no size
3. **It is off by default,** and a part of the print settings, so print presets keep it
4. **The preview does not use it,** because it could take minutes for a difference that a screen does not show

## Alternatives Considered
- **Always enlarging small photos:** Without a graphics card, each print would take minutes without a warning
- **Leaving it to the export:** Needs a second program, and users would have to calculate the size themselves

## Consequences
- Prints are prepared on another thread, with progress, and can be stopped
- A photo that is several times on a page is enlarged once, for its largest place
