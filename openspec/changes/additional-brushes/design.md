# Design: Additional Brushes

## Where the brushes fit

A mask is a list of components, each a shape combined with the shapes before it
(`Mask`, `MaskComponent`, and `MaskShape` in `lumenark-core/src/mask.rs`). The brush of
today paints strokes into a `Brush` component, and the edge-aware brush into an `EdgeBrush`
(ADR-068). The similarity brush adds components of a new shape, so one mask can mix them.
Every existing rule keeps working: add, subtract, and intersect, feather, density,
inversion, the mask overlay, and editing one component at a time on the photo.

The brush type is a choice of the tool while painting, not of the layer. A layer keeps
its mask when the user switches between brushes, and the new layer dialog keeps its
current areas.

## Similarity brush

### What is stored

A new shape, sketched as
`MaskShape::ColorBrush { strokes: Vec<BrushStroke>, colors: Vec<[f32; 3]>, tolerance: f32, smoothness: f32 }`:

- `strokes` are the painted area, with the pressure factors of ADR-044.
- `colors` are sampled from the unedited photo under the stroke while painting. They
  are listed like the colors of a color range mask: the user can remove them and add
  others with the eyedropper.
- `tolerance` and `smoothness` have the same meaning as in the color range mask.

### How it is evaluated

Per pixel, like the color range mask: the strength of the brush at the pixel, times
the strength of the color range at the pixel, both against the unedited photo. Both
factors exist already (`brush_strength` and `color_strength` in
`lumenark-image/src/cpu/mask.rs`), so the new shape reuses them on CPU and GPU, and
the existing tests that compare both stay the pattern for the new one.

Nothing is baked into a raster: tolerance, smoothness, and colors re-evaluate live,
there is no resolution limit, and a layer template carries the shape to another photo
as it is, like a color range mask today. Pixels outside all strokes of the component
are never selected, however similar their color — this is what sets the brush apart
from the color range mask, which selects in the whole photo.

## Alternatives considered

- **Similarity brush from existing components** (a brush stroke, then a component that
  intersects with a color range): a component combines with the whole mask before it,
  so the intersect would limit the earlier components too, not only the new stroke. A
  dedicated shape keeps each stroke's selection separate.
- **Similarity brush that grows to connected similar pixels beyond the stroke:** baked
  regions are less editable, overlap with subject by color and the edge-aware brush,
  and would need the same stored-region machinery. Deferred; the stroke-limited brush
  covers local color selection.
- **Build-up strokes for all brushes:** rejected in ADR-061, because it would change
  photos that are already edited.

## Edit graph and decisions

- The new `MaskShape` variant needs the next edit graph version, with an upgrade that leaves
  existing masks untouched. Older versions of the app cannot read the new shape.
- A new ADR records what the brush stores, like ADR-068 for the edge-aware brush. The new shape
  also goes into XMP sidecars and copies, like the existing ones.
