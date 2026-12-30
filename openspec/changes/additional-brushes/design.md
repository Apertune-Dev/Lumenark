# Design: Additional Brushes

## Where the brushes fit

A mask is a list of components, each a shape combined with the shapes before it
(`Mask`, `MaskComponent`, and `MaskShape` in `lumenark-core/src/mask.rs`). The brush of
today paints strokes into a `Brush` component. The new brushes add components of new
shapes, so one mask can mix round strokes, edge-aware regions, and similarity strokes.
Every existing rule keeps working: add, subtract, and intersect, feather, density,
inversion, the mask overlay, and editing one component at a time on the photo.

The brush type is a choice of the tool while painting, not of the layer. A layer keeps
its mask when the user switches between brushes, and the new layer dialog keeps its
current areas.

## Edge-aware brush

### What is stored

A new shape, sketched as
`MaskShape::EdgeBrush { strokes: Vec<BrushStroke>, edge_strength: f32, softness: f32, image: Arc<MaskImage> }`:

- `strokes` are the input, as painted, with the pressure factors of ADR-044.
- `edge_strength` says how strong a change of brightness or color must be to stop the
  region; `softness` says how gradually the region ends at an edge.
- `image` is the computed region, stored like the masks of subjects and the sky: a
  `MaskImage` over the whole photo, run-length encoded, at most 4096 pixels per side.

Storing input and result together follows the pattern of `Subject { area, image }`:
rendering only reads the stored region, so preview, export, CPU, and GPU agree by
construction, and no renderer needs the photo or the algorithm. The input is kept so
that the region can be computed again.

### What the region is

The region is the area the round brush would cover, cut along strong edges: it starts
from the stroke and grows to neighboring pixels, but never across a change stronger
than `edge_strength`, and never beyond the round brush area. Where the stroke crosses
no strong edge, the region is exactly the round brush shape.

### When the region is computed

- While painting, from the unedited photo, so that edits below the layer never move
  the region — the same stability rule as the range masks. During the stroke the
  computation runs on a downscaled copy and only when the stroke changes; when the
  stroke ends, the stored region is computed at full quality.
- Again when the user changes `edge_strength` or `softness` of a finished component,
  from its stored stroke. This follows the subject mask, whose marked area can be
  moved and searched again, and unlike ADR-044, whose pressure settings deliberately
  do not change finished strokes: here the settings are part of the stored input.
- Again when a layer template with such a component is applied to another photo. The
  strokes are fractions of the image, so they transfer; the region is computed anew in
  the new photo, the same way templates search for the sky and for subjects again.
- In erase mode (Alt), the region is computed the same way and subtracted.

### Where the code goes

- The shape and its storage: `lumenark-core` (`mask.rs`), domain types without I/O.
- The region growing: `lumenark-services`, next to the other searches
  (`develop/sky.rs`, `develop/people.rs`), as a workflow over the unedited photo.
- Rendering: `lumenark-image` samples the stored region through the existing
  `Prepared::Picture` path, so no new CPU or GPU kernel is needed.
- The tool, its settings, and the cursor: `lumenark-app` (`develop/mask_tools.rs`).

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

- **Edge-aware region computed at render time:** region growing needs the neighborhood
  and the connectivity to the stroke, so it cannot be evaluated per pixel the way
  ranges are. Every renderer would need the photo, the algorithm, and a cache, on CPU
  and GPU with identical results. Storing the computed region avoids all of that.
- **Edge-aware region stored as plain strokes:** the cut boundary is not a path with a
  radius, so it cannot be expressed as `BrushStroke` points.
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

- Two new `MaskShape` variants need the next edit graph version (24; today it is 23),
  with an upgrade that leaves existing masks untouched. Older versions of the app
  cannot read the new shapes.
- A new ADR records where the two brushes store input and result, like ADR-044 did for
  pressure. The new shapes also go into XMP sidecars and copies, like the existing ones.

## Risks

| Risk | What to do |
|---|---|
| Region growing stops at noise in noisy photos | Compute on a downscaled, slightly smoothed copy of the unedited photo; the mask-level edge smoothness does not apply to stored regions |
| A stored region of at most 4096 pixels per side is coarser than a large export | The same limit as the masks of the sky and of subjects today; raise it with a format version if it shows in practice |
| Re-computing on every settings change is slow on large photos | Compute on a downscaled copy, debounced, and only for the changed component |
| Live region while painting may lag on big strokes | Downscaled computation during the stroke, full quality when it ends |
