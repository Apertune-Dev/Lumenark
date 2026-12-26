# Design: Develop Workspace

See ADR-020 for the decisions about crop, layers, and subjects.

## Crop

`Geometry` in `lumenark-core` holds flip, quarter turns, angle, and the crop. It has the
math, without any pixels. `Geometry::frame` gives the position in the photo for each pixel of
the result. Both renderers step through the photo with it. Masks keep their positions on
the photo, so they stay on their motif when the crop changes.

While cropping, the app renders `Geometry::uncropped`: the whole rotated photo. The crop is
an upright rectangle in it. `Geometry::toward` stops a crop at the edge of the photo.
Rotating reduces the crop. The app remembers what the user chose, so that it grows again when
the photo is rotated back.

## Tools

Everything that clicks and drags on the photo can do is one value, `CanvasTool`. So two
tools cannot be active at the same time. `ScreenMap` translates between the screen and
the photo, which can be rotated and mirrored.

Tools for areas add to the mask of the selected layer. If the background is selected, they
create a layer. "+ Layer" selects the background first, so it always creates one.

A layer without any changes shows its mask in red. Otherwise, nobody would see what they
paint. The color disappears with the first adjustment.

## Subject

`lumenark-image/src/subject.rs` implements GrabCut (Rother, Kolmogorov, and Blake, 2004): five
typical colors inside and outside of the box, and a cut with the lowest cost along edges, up to
six times. `max_flow.rs` finds the cut with the algorithm of Boykov and Kolmogorov. It works
on 320 pixels. A guided filter then moves the edge to that of the photo at 640 pixels.

The result was compared with OpenCV's implementation for four photos. Both find a rocket in
front of the sky, and both miss parts of a cat in front of a background with similar colors.

The mask is saved with the edits, not calculated again, so that later versions of the app
show the same. It takes 5 to 110 KB, stored as runs of equal values.

## Filmstrip

It shows what the library shows: the same place, filter, and order. Only one photo is loaded at
a time. If the user goes on meanwhile, only the last choice is loaded.
