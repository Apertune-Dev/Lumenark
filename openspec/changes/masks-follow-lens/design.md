# Design: Masks Follow the Lens Correction

## Positions

A position in the photo with the old correction is converted to one in the file, and from there to
the photo with the new correction. Distortion only changes the distance from the center, so one
number per position has to be found. The formula cannot be reversed directly, so it is searched
for by halving.

Formulas of lenses are made for distances inside the photo. Further outside they can turn around,
so that two positions would be the same. From that point on, everything moves by the same factor.

Color fringes and dark corners do not move masks.

## Shapes

| Shape | What moves |
|---|---|
| Linear gradient | Both ends |
| Ellipse | The ends of its two axes. Center, radius, and rotation follow from them |
| Brush | All points. Long straight parts are divided first. The width changes by the average scale along the stroke |
| Subject | Every pixel of the picture, and the marked area |
| Brightness and color | Nothing, they have no place |

## Many Small Changes

A slider changes the correction many times. The session keeps the masks and the correction from
before the first change, and always starts from them. If the layers or the correction are not what
the last change left behind, the user did something else, such as painting or undo. Then it starts
again from the current state.

## Checks of Stored Edits

Commands of the MCP server check all edits of a photo. Points of existing masks can now be outside
of the photo, which was possible before by dragging a gradient out of it. New masks must still be
inside. The limits for sizes stay the same.
