# ADR-044: Strokes Store What Pressure Did

**Status:** Accepted
**Date:** 2026-12

## Context
Pressing a pen harder shall change the size or the strength of the brush. Users can choose which, and how
hard they have to press. Photos have to look the same later, in exports, and on other computers.

## Decision
1. **Each point of a stroke can have a part of the size and of the strength,** from 0 to 1. This is
   the result after applying the settings, not the pressure
2. **Strokes without pressure have empty lists,** which are not saved. They are rendered as before
3. **Between points, both change evenly.** The points themselves are drawn as well, because a large
   round end can reach further than the closest part of the path

## Alternatives Considered
- **Storing the pressure and the settings:** Allows changing finished strokes, but every renderer and
  every copy of a mask would need the settings
- **Many short strokes:** Needs no new format, but the strengths of strokes do not blend evenly, and
  thousands of strokes are slow

## Consequences
- The edit graph has version 16. Older versions of the app cannot read it
- Changing the pressure settings does not change finished strokes
