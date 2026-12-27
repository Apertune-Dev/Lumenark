# ADR-052: Red Eyes Are a Kind of Repair

**Status:** Accepted
**Date:** 2026-12

## Context
The light of a flash close to the lens makes pupils red. Users expect one click for this. The photo has to stay unchanged,
and the correction has to work with all other edits, crops, and lens corrections.

## Decision
1. **A red eye is a repair** (ADR-024) of its own kind. It has a place, a size, and softness, and can be moved and
   deleted like others, but no other part of the photo replaces it
2. **Only red pixels in the circle change.** They get dark and neutral. Skin, eyelids, the white of the eye, and the
   reflection of the flash stay, so the circle does not have to be exact
3. **Repairs are calculated once for the GPU and the CPU,** so both show the same
4. **Automatic correction only looks at the eyes** that the models for people find (ADR-045), and compares them with the
   skin around them. If it is not sure, it changes nothing. A missed eye is one click, but a wrong change can stay unseen
5. **Copying repairs to other photos leaves red eyes out,** because they are at another place there

## Alternatives Considered
- **A layer with a mask:** Several steps for users, and the mask would have to follow the red exactly
- **A network that paints new eyes:** No suitable license (ADR-051), and it changes how a person looks

## Consequences
- The edit graph has version 21. Older versions of the app cannot read it
- The shining eyes of animals, which are green, yellow, or white, are not corrected
