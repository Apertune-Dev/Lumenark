# ADR-069: The Similarity Brush Stores Colors, Not an Area

**Status:** Accepted
**Date:** 2027-01

## Context
The similarity brush selects what has a similar color as the place where a stroke starts, but only below the stroke. Color
ranges already decide for each pixel how similar its color is, and round strokes how strongly it is painted.

## Decision
1. **A mask component `ColorBrush` stores the strokes, the colors, a tolerance, and a smoothness.** Its strength at a pixel is the
   one of the round brush times the one of a color range. The edit graph gets version 25
2. **A stroke takes the color where it starts,** from the unedited photo. Otherwise, a stroke from a red jacket over a grey
   wall would select the wall, too
3. **Strokes on similar colors share a component. A stroke on another color gets its own.** A component selects all of its
   colors below all of its strokes, so a later stroke on the wall would select the wall beside the jacket as well
4. **A color that is selected by at least half, but not completely, is added to the component.** So the shades of a sky can be
   collected with a few strokes
5. **Strokes erase the color where they start from the whole mask,** with a component that is subtracted, like those of the
   edge-aware brush. If this brush painted the whole mask, and one component alone selects
   the color, the stroke erases inside of it, so that painting and erasing in turns adds no components. It
   then uses the tolerance of that component, and takes back what the same stroke painted
6. **A component that intersects with others keeps its strokes,** also on another color, because a further component could
   not select more. That color then counts below all of its strokes

## Rationale
- Tolerance, smoothness, and colors change at once, without searching for anything again
- There is no limit of the resolution, and layer templates work in other photos without a new search
- CPU and GPU use what they have for color ranges and brushes

## Alternatives Considered
- **All colors below the stroke:** Selects everything that the user paints over, like the round brush
- **Colors for each stroke:** Needs no further components, but the list of colors, which users can change, would not say where
  each color counts
- **A brush and a color range that intersect:** The range would also limit the components before the brush
- **A stored area as in ADR-068:** Only needed if a pixel depends on others

## Consequences
- Painting many different colors creates many components, each with its own tolerance
- After a color was removed from other shapes, a stroke that adds gets a new component. In an earlier one, the color would be
  removed again
- Colors that the user adds with the eyedropper count below all strokes of their component
- Older versions of Lumenark cannot open edits with this brush, as after every change of the format
