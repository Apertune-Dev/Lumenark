# Proposal: More Retouching of Portraits

**Status:** requirements only. Nothing is implemented. Work starts after the proposal and the deltas are reviewed.

## Why

- The spec names the settings of smooth skin after the sliders ("Smoothness", "Keep pores"), while the code calls them
  `amount` and `texture`. Users ask for even skin with an amount and a texture.
- Contouring a face with light and shadow is possible only by painting every stroke by hand, although dodge and burn
  exist (ADR-061).
- Dark circles below the eyes can be removed only with the brush and a layer of one's own. They were deferred in the
  archived change 2026-12-27-skin-retouching.
- Single hairs that stick out from a hairstyle must be found and clicked away one by one.

## What Changes

1. **Even skin (amount, texture):** the requirement "Smooth Skin" names the amount and the texture that stays
   explicitly, as the code does (`SkinSmoothing` in `lumenark-core`). Nothing about the smoothing itself changes.
2. **Contouring:** with one click, parts of a face become lighter or darker, so that its shape looks different. No
   pixels move, and everything stays on normal layers with masks.
3. **Dark circles:** with one click, the skin below the eyes becomes brighter and more even, on a normal layer with a
   mask.
4. **Stray hair:** single hairs that stick out from the hair are found, and each becomes a normal repair.

## Out of Scope

- Moving or reshaping pixels, as liquify does. Contouring changes light only; reshaping would need a new ADR (ADR-051).
- Recognizing who somebody is, or finding a person in other photos
- Less shine and wrinkles, which were deferred before
- Commands for assistants (MCP), which cannot create masks of people either

## Impact

- No new model or download is planned. The parts of a face come from the points that `lumenark-people` finds
  (ADR-045), and retouching stays without a model of its own (ADR-051).
- Contouring and dark circles add normal layers (ADR-061), and stray hairs become normal repairs (ADR-052).
- New settings, if any are stored, need a new version of the edit graph.
