# Design: Retouching Portraits

See ADR-051 for the main decisions.

## Smooth skin

- Uses the passes of noise reduction. Only the strength at each size differs: nothing for pores, the full strength up to the chosen
  size, and nothing from twice as much
- The strength changes gradually with the zoom, because the sizes that a view can show do
- Runs before the other adjustments of a layer, like noise reduction

## Blemishes

1. People are searched as for masks. Then the faces are rendered with about 640 pixels
2. At four sizes, each place on the skin is compared with the skin around it. Pixels that are not skin do not
   count, so lips and hair have no influence
3. A place stays if it is the darkest one, stands out from the usual structure there, and gets
   brighter in all directions. Wrinkles do not
4. The repair tool finds a source for each one, as for dust

## Not in this change

- Changing the shape of faces or bodies
- Less shine, and dark circles below the eyes. The brush and a layer can do this
- Commands for assistants (MCP), which cannot create masks of people either
