# ADR-071: Contouring, Dark Circles, and Stray Hairs Use the Points of a Face

**Status:** Accepted
**Date:** 2027-01

## Context
Contouring, dark circles below the eyes, and single hairs needed masks or repairs by hand. The models for people
(ADR-045) have no class for the parts of a face that stand out or lie back, and their masks are too coarse for a hair.

## Decision
1. **No new model.** The skin below the eyes, and the light and shadow of a face, are drawn between the 478 points of the
   face, fade out with its size, and are limited to its skin
2. **They are parts of the masks of people,** like eyes or lips. So users can change them, choose single people, and use
   them in layer templates. The edit graph gets version 27
3. **One click adds normal layers** (ADR-051): one against dark circles, and two for contouring. They change
   bright skin less, and skin that is almost white not at all. It lost a part of its color, first the red, and would
   become a gray, green, or white spot
4. **Nothing moves.** Contouring changes only light, and makes the color of its shadows a bit stronger, because
   darker skin would look dull
5. **Stray hairs are found in the photo itself,** as thin lines that are darker or lighter than both sides, start at the
   hair, and end close to it. Lines that are straight, or that are common in the background, are left out. Each one becomes a
   normal repair (ADR-052)
6. **Only hairs in front of the background** are searched. On skin and clothes, wrinkles and folds look the same

## Alternatives Considered
- **A network that separates hair from the background:** No suitable license is known, and a repair needs lines, not an
  area
- **Masks of hair as the limit:** They have 1536 pixels at the longer side, so single hairs are not in them
- **Fixed shapes, such as ellipses:** They do not follow a face that is turned

## Consequences
- Older versions of the app cannot read the edit graph
- Faces that are turned far away, and hands or things in front of a face that the models do not see, get wrong areas
- Hairs over skin and clothes, blurred ones, and hairs in front of leaves or bricks stay
