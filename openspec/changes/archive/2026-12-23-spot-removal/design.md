# Design: Spot Removal and Healing

See ADR-024 for the decisions.

## Data

`EditGraph::repairs` is a list. A repair has a kind, a path (one point is a round spot), a radius,
a softness, and the offset to its source. Positions are fractions of the original photo, before
the lens is corrected. Later repairs can use the result of earlier ones.

## Healing

1. Compare the pixels in a border around the area with those around the source
2. Average the differences in a coarse grid, and continue them smoothly to the inside
3. Add them to the pixels of the source, and fade out at the edge

This uses encoded values with the primaries of Rec. 2020, so light above white is kept.

## Choosing a Source

The app tries positions in circles around the area. The best one has a similar border, a similar
color, and no more structure inside than there is around the area. Close ones are preferred. The
result is saved, so a photo always looks the same.

## Rendering

Each repair becomes patches of up to 128 × 128 pixels, only where it changes something. They are
put into the photo before rendering:

- **GPU:** only the changed parts of the texture and its smaller levels are updated
- **CPU:** a second copy of the photo is made when the first repair is rendered

A lock keeps the patches in the texture while something is rendered, because an export can use
other repairs of the same photo at the same time. Only repairs that changed, or that read from
changed parts, are calculated again.
