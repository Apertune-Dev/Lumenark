# Design: Layer Templates

## Storage

Templates are in `layer-templates.json` next to the presets, and part of backups. Each one contains an
edit graph with only layers. Templates of older versions are therefore upgraded like edits. The graph
is read when the template is used, so one that this version cannot read does not affect the others.
The internal format is unchanged by sharing: `../layer-template-sharing/` adds a separate versioned
`.lumtemplate` envelope for importing and exporting one or all templates.

## Masks in another photo

Masks are stored as the user saw them, after turning and flipping the photo. A gradient over the sky
is at the top of every photo. Cropping, straightening, and perspective are not considered.

- Positions stay at the same fraction of the photo.
- Sizes grow with the photo and keep their proportions, so a circle stays a circle.
- Ranges of brightness and color stay the same, and apply to the colors of the new photo.
- Subjects are not saved, only the marked area. The app searches there again. If it finds nothing, the
  layer is hidden, because without its mask it would change the wrong part of the photo.

Painted masks and subjects get a sign in the layer list, which explains what to check. A click removes
it. Signs are not saved, since they are not edits.

## Adding the layers

They are added above the layers that exist, as one step of the history. Searching for subjects takes a
moment, so it runs in the background. In the Library, photos are only read if the template has subjects.
