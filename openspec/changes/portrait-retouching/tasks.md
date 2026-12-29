# Tasks: More Retouching of Portraits

## How This Was Understood

- **Even skin (amount, texture)** is the existing smoothing of skin. The code already calls its settings `amount` and
  `texture` (`SkinSmoothing` in `lumenark-core/src/adjustments.rs`); the spec named them after the sliders. The delta
  names them as the code does. Whether the sliders are renamed too is open (see below).
- **Contouring** is light and shadow only, as in makeup: parts of a face become lighter or darker, and no pixels move.
  Geometric reshaping is out of scope and would need a new ADR (ADR-051).
- **Dark circles** get their own requirement with one click, like "Red Eyes" does. The enumeration in "Retouching
  Portraits" is left unchanged; it does not claim to be complete.
- **Stray hair** means single hairs that stick out from the outline of the hair, found automatically and repaired like
  blemishes, not hairs that lie on the face.

## 0. Before the Start

- [ ] Review and approve the proposal and the deltas for implementation
- [ ] Decide whether the sliders "Smoothness" and "Keep pores" are renamed to "Amount" and "Texture", or keep their
  names

## 1. Measure and Design

- [ ] Choose the parts of the face for contouring and their strengths, measured on freely licensed portraits, and note
  their licenses
- [ ] Measure whether single hairs can be found at the resolution of the masks of people, or whether the search needs
  the rendered photo
- [ ] Measure how exact a mask for the skin below the eyes can be
- [ ] ADR, if a new model or a new kind of mask is needed

## 2. Implement

- [ ] Even skin: rename the sliders if decided; nothing else changes
- [ ] Contouring: one click adds normal layers with masks for the parts of the face
- [ ] Dark circles: one click adds a layer with a mask for the skin below the eyes
- [ ] Stray hair: find single hairs, each a normal repair, with a sensitivity
- [ ] GPU and CPU give the same result, with a test that compares them
- [ ] Slow work does not run on the UI thread

## 3. Finish

- [ ] Merge the delta specs into `openspec/specs/`, archive the change, and move checks by hand with real portraits to
  `docs/release-checklist.md`
