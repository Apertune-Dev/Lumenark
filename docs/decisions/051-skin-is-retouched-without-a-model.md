# ADR-051: Skin Is Retouched without a Model of Its Own

**Status:** Accepted
**Date:** 2026-12

## Context
Portraits need less uneven skin and fewer blemishes. The common way is a neural network that paints a new face. No such
model is known whose license and training photos fit an app whose users sell what they make (ADR-045, 050), and it
would change how a person looks.

## Decision
1. **Smoothing is a filter for layers.** It works like noise reduction (ADR-022), but on structures between pores and
   the shape of a face: these become weaker, and stronger ones stay. It runs on the GPU and the CPU with the same shader and code
   as noise reduction, and changes nothing outside of the mask of the layer
2. **Lengths are in photo pixels.** One-click retouching chooses them for the size of the face. In a reduced view, the
   filter continues with the levels that are left
3. **Blemishes are found by contrast** in green light, in which red spots are darkest. Only the skin that the models for people
   select is searched. A place counts if it is small, round, and stands out from the skin around it. Dark moles are left out,
   because they belong to a person
4. **Each blemish becomes a normal repair** that users can move, change, or delete
5. **One click adds normal layers** for skin, eyes, and teeth, with careful settings. Nothing is hidden in a
   special mode

## Alternatives Considered
- **A network that retouches faces:** No suitable license, and it invents skin
- **Frequency separation with a blur:** Simple, but light from hair and the background gets into the skin
- **A bilateral filter:** Slow for large sizes, and removes pores as well

## Consequences
- The edit graph has version 20. Older versions of the app cannot read it
- Hairs of a beard and dark lines can be taken for blemishes, and faint or very large ones are missed
- Strong smoothing also removes wrinkles, freckles, and makeup
