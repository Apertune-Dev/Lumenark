# Design: More Retouching of Portraits

See ADR-051 for the main decisions about retouching skin, ADR-052 for repairs, and ADR-061 for light and shadow on
normal layers.

## Even skin: amount and texture

- The code already calls the settings `amount` and `texture` (`SkinSmoothing` in `lumenark-core/src/adjustments.rs`);
  the spec named them after the sliders ("Smoothness", "Keep pores"). The delta names them as the code does.
- Whether the sliders themselves are renamed is open and noted in `tasks.md`. Nothing about the smoothing changes.

## Contouring

- Parts of a face become lighter or darker: for example the cheekbones and the middle of the forehead lighter, the
  hollows of the cheeks, the sides of the nose, and the jaw darker. The exact parts and strengths are chosen with
  measurements on freely licensed portraits, as faces-and-eyes plans to do.
- The parts come from the points of the faces that `lumenark-people` finds (ADR-045). No new model is planned.
- One click adds normal layers that change the exposure of the parts, like dodge and burn does (ADR-061). The user can
  change opacity, exposure, and masks like those of any other layer.
- No pixels move: the outline of the face stays. This is the difference to liquify in other applications, which is out
  of scope (ADR-051).
- Open: how exactly the parts are masked, given that masks of people have 1536 pixels at the longer side (known gap in
  `docs/roadmap.md`).

## Dark circles

- One click adds a layer with a mask for the skin below the eyes. The mask needs a part of the people masks that does
  not exist yet, derived from the points of the face (ADR-045).
- The layer brightens and evens the skin below the eyes. Eyes, eyelids, and hair stay.
- Deferred in 2026-12-27-skin-retouching ("the brush and a layer can do this"). It is specified now so that users do
  not have to build the mask by hand.

## Stray hair

- Single hairs that stick out from the outline of the hair are found by contrast, like blemishes (ADR-051): thin lines
  that stand out from the skin or the background around the head.
- Each becomes a normal repair (ADR-052) that users can move, change, or delete, with a sensitivity like for blemishes.
- Risk: single hairs are thinner than the resolution of the masks of people (1536 pixels, known gap in
  `docs/roadmap.md`). The search may have to run on the rendered photo instead of the mask. Measure this first.

## Not in This Change

- Moving or reshaping pixels (liquify)
- Less shine and wrinkles
- Commands for assistants (MCP)
