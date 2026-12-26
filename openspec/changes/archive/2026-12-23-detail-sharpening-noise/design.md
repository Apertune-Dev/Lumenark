# Design: Sharpening and Noise Reduction

See ADR-022 for the decisions.

## Steps

`Step::Filter` is a new kind of step that needs the pixels around each pixel. A layer with
filters becomes a group of up to three steps: reduce noise, adjust, sharpen. The end of the group
applies opacity, blend mode, and mask, so filters need no code for these.

## Views

`View::before_filters` returns a larger view to render first. Its border is as wide as all
filters together can reach, so tiles of an export have no seams. The result is cut out of it.

- **Reduced:** Lengths are divided by the scale. Structures smaller than a pixel are skipped, as
  they are averaged already. This makes previews fast
- **Enlarged:** The photo is rendered at 100% first, and enlarged afterwards
- **Histogram:** It reads single pixels far from each other, so filters are left out

## Noise Reduction

1. Encode the color, and separate brightness from the differences of red and blue to it
2. Split it into structures of 5 sizes, by blurring it repeatedly (à trous wavelets)
3. Compare the average strength of a structure around each pixel with the expected noise. Keep
   the share that is more than noise (Wiener filter)
4. Add everything up again

Edges are much stronger than noise, so they are kept. Brightness is not changed at the largest
size, where shadings would suffer.

With noise added to two photos, the best settings improved the peak signal-to-noise ratio by 3
to 9 dB. The more noise, the higher the best setting was.

## Sharpening

The difference of the brightness to a blurred copy is made stronger (unsharp mask). The colors
stay. The change is limited, which avoids bright and dark lines along edges. The threshold
compares the contrast in 5 x 5 pixels, so noise is left alone, but fine lines are not.

## 100% View

The photo cannot be moved on the canvas when zoomed in, so there was no way to look at details
away from the center. The view in the Detail tab replaces the histogram there. A frame on the
photo shows its position. Clicking on the photo or dragging in the view moves it.
