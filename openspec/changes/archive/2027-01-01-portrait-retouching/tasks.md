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

- **Names of the sliders:** "Smoothness" and "Keep pores" stay. They say more than "Amount" and "Texture", and translations
  exist.
- **Skin below the eyes, and light and shadow of a face,** are parts of the masks of people, so that users can also
  choose them by hand (ADR-071).
- **Hairs on the neck and on clothes** stay, like those on the face: wrinkles and folds look the same.

## 0. Before the Start

- [x] Review and approve the proposal and the deltas for implementation (Henri started the work on 2027-01-01)
- [x] Decide whether the sliders "Smoothness" and "Keep pores" are renamed: they keep their names

## 1. Measure and Design

- [x] Choose the parts of the face for contouring and their strengths, measured on freely licensed portraits, and note
  their licenses: 24 photos of Open Images (CC BY 2.0) with one to three faces, which `faces/fetch.py` of
  `lumenark-people` downloads. They are not part of the repository. `cargo run --release -p lumenark-services --example
  portraits` writes the photos before and after
- [x] Measure whether single hairs can be found at the resolution of the masks of people: no, so the search uses the photo.
  In 19 of the 24 photos, 1 to 15 hairs were found in the end. The first version also took the gaps of a wall for hairs (29 of 53 in
  one photo), so lines that are common farther away in the background no longer count
- [x] Measure how exact a mask for the skin below the eyes can be: it follows the lower eyelid also for laughing, turned,
  and closed eyes and behind glasses. A red nose that hid half of a face moved it
- [x] ADR-071, because there is a new kind of mask. No new model

## 2. Implement

- [x] Even skin: the spec has the names of the code. Nothing else changes
- [x] Contouring: one click adds a layer for light and one for shadow
- [x] Dark circles: one click adds a layer with a mask for the skin below the eyes
- [x] Almost white skin stays: darker, it became gray, and lighter, a spot. Both were seen in photos
- [x] Stray hair: find single hairs, each a normal repair, with a sensitivity
- [x] GPU and CPU give the same result: there are no new calculations for pixels, only masks, adjustments, and repairs whose
  tests compare both
- [x] Slow work does not run on the UI thread: it uses the existing searches for people and for repairs

## 3. Finish

- [x] Merge the delta specs into `openspec/specs/`, archive the change, and move checks by hand with real portraits to
  `docs/release-checklist.md`
