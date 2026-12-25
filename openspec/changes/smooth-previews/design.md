# Design: Smooth Previews and Histogram Styles

## Background Work

`RenderJob` in `lumenark-services` owns everything that rendering needs: the shared photo and a
copy of the edits. So later edits cannot change what a thread works on.

`Background` in the app runs one calculation on a thread. It is separate from `Tasks`, because the
app waits for tasks before it closes, and nobody needs an unfinished preview then.

`Renderer::needs_cpu` tells in advance whether the CPU has to do the work: without a graphics
card, after it failed, for soft proofs, and for plugins. Everything else stays on the UI thread,
where the GPU delivers the picture for the same frame.

## Previews

Each preview runs at most one calculation. A newer change waits for it and skips all changes in
between.

1. The time of the last calculation tells how long the next one will take
2. If that is more than 100 ms, a draft with up to 4 times fewer pixels in each direction is
   rendered first. It should take about 50 ms
3. The full preview follows when nothing has changed for 150 ms. It would delay the next draft
   otherwise

An earlier picture is drawn at its place on the photo, so zooming and moving work at once. After
changing the crop, its middle stays. It is never shown for another photo.

## Histogram Styles

The buttons are below the graph, between the numbers for shadows and highlights. A click on the
graph switches as well, and the choice is also in the settings. The brightness was always
calculated, so switching needs no calculation. The clipped parts stay the same in both styles:
one color channel without detail is enough.
