# Design: Quality of RAW Photos

See ADR-033 for the decisions.

## Starting Values

`EditGraph::start` stores what the background started with. It never changes. `reset` returns to
it, `is_unedited` compares with it, and `edited_categories` lists what is different. Everything
that asked for non-neutral categories before uses these now: copying, presets, sidecars, the dots
on tabs, and the names in the history.

The catalog creates the photo with these values. They are not an additional step in the history,
and do not mark the sidecar as outdated.

If edits move between a JPEG and its RAW file (`moved_to`), each keeps its own starting values.

| ISO | Luminance | Color |
|---|---|---|
| 100 | 0 | 20 |
| 400 | 0 | 25 |
| 800 | 5 | 30 |
| 1600 | 10 | 35 |
| 3200 | 14 | 40 |
| 6400 | 19 | 46 |
| 25600 | 28 | 56 |

Sharpening always has an amount of 40. The values were chosen by looking at real photos with ISO
100, 3200, and 6400 at 100%. Stronger noise reduction for brightness left single specks in areas
that were smooth otherwise.

## Hot Pixels

A lens spreads the light of a star over several pixels. A hot pixel does not change its neighbors.
So a pixel is hot if

1. it is much brighter than the brightest pixel of the same color around it,
2. this difference is at least twice as large as all differences around it, which excludes noise
   and structures, and
3. its direct neighbors, which have other colors, are not brighter than those further away

This needs the values of the sensor. The decoder returns them, but cannot develop changed ones. So
the area that interpolation spreads the pixel to (5 x 5) is replaced in the result, along the
direction in which its border differs least.

If more than 0.2% of all pixels seem to be hot, nothing is changed. Thumbnails are not checked,
because single pixels are not visible in them.

In a photo from the space station, whose cameras suffer from radiation, this found 4700 hot
pixels.

## Fringes

`Filter::Defringe` is the first step of the plan, because all other steps change colors. For each
pixel:

1. Find the highest and lowest brightness around it. Pixels count less the farther away they are,
   up to 9 photo pixels
2. The difference tells how close a strong edge is
3. The hue tells whether the pixel is purple or green. Blue skies and most leaves are outside of
   both ranges
4. Mix the color with a gray of the same brightness

The first step works on rows and then on columns, so it needs two passes on the GPU.
