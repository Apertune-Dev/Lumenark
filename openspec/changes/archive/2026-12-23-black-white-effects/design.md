# Design: Black and White, Vignette, and Grain

See ADR-026 for the main decisions.

## Black and White

The color mixer with a saturation of -100, without its hues, and with other values for the
brightness. Colors change by up to 1.5 stops. Grey does not change.

Sliders are independent: brighter reds do not make blues darker. A real filter does both, so
filters are presets for all sliders.

## Vignette

The distance from the center is 1 in the corners, for every shape. An exponent makes the shape
more like a rectangle. For a circle, both axes get equally long. The strength changes smoothly by
up to 5 stops darker or 2 stops brighter.

It follows the crop. While cropping, the whole photo is shown, so the vignette is there as well.

## Grain

Random values at the points of a grid, with smooth transitions. Two grids that are turned
against each other hide their pattern. Roughness adds a third one with larger cells. The random
values come from whole numbers, so that the CPU and all graphics cards agree.

The change is strongest in middle tones and 0 in black and white. If a pixel of the view is
larger than a grain, the grain gets weaker, as if it had been averaged.
