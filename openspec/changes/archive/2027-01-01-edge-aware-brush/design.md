# Design: Edge-Aware Brush

## What is stored

`MaskShape::EdgeBrush { strokes, edge_strength, softness, image }`, see ADR-068. All rules for components keep working: add,
subtract, and intersect, feather, density, inversion, and the overlay.

## How the region is found

`lumenark-image/src/edge_region.rs`, next to the search for subjects by color. The services only run it
(`develop/edge_brush.rs`), because it only works with pixels.

- The unedited photo, with its lens correction and repairs, is reduced to at most 2048 pixels. Three maps say how strongly
  brightness and color change at each pixel: without blur, and with two strengths of it. Blurred ones ignore fine texture.
  The blur depends on the size of the photo, because it would hide edges in small ones.
- The region starts where the stroke does, and grows through the pixels that the round brush covers, but not over a
  change that is stronger than the setting. At an edge, it still climbs to its steepest pixel, so that no seam is left.
- A pen can start without pressure. Then, the first place where the stroke paints something counts.
- A stroke that starts on a texture, such as leaves, uses a blurred map, because otherwise it could not grow at all.
- Small holes are filled. The softness only works inwards, so that it never crosses the edge.
- The result is multiplied with the round brush, so hardness, strength, and pen pressure work as usual.

## While painting

The session changes the strokes at once and marks the picture next to them as outdated. The end of a stroke is a step of the
history right away. The app searches on another thread, first for what the user sees, and then for earlier steps. A
result goes to all places with the same strokes: the shown edits, steps of the history, and copies. Only saving waits for
all of them. The edges of the photo are found as soon as the user chooses the brush.

## Painting and erasing

Strokes change what the whole mask selects. A component that is added to the others cannot remove from them, so a stroke that
erases gets a component that is subtracted, unless the mask only consists of this brush. Painting again after that adds a new
component. A component that intersects is painted and erased inside.

## Different from the first design

- **One quality instead of a quick one while painting:** it is fast enough, and the mask does not change when the user lets go.
- **The algorithm is in `lumenark-image`,** like the one for subjects.
- **Large regions are compressed,** because the history has a limit of 10 MB for each photo.

## Alternatives considered

- **Computing it while rendering, or storing plain strokes:** see ADR-068. The cut boundary is not a path with a radius.
- **Edges of the edited photo:** edits below the layer would move the region.
