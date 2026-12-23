# Design: Perspective Correction

See ADR-025 for the main decisions.

## Mapping

A value of 100 turns the camera by 30 degrees. The center of the photo stays in place and keeps
its size. The order is: flip, quarter turns, perspective, angle, crop.

`Frame` has a weight for each position. The shaders and the CPU renderer divide by it. Weights
are limited, because positions behind the camera would show the photo a second time.

## Crop

The distances of the crop's corners from the sides of the photo change evenly along a line, if
they are not divided by the weight. So the largest allowed step can be calculated directly.

If the user wants the whole photo, the largest crop with its ratio is searched. There is only one
best position, so a search by thirds finds it.

## Solver

Least squares over angle, vertical, and horizontal. The error of a line is the sine of its angle
to the direction it should have. One line only rotates. Two of a kind also correct their
direction. Two of one kind and any of the other correct everything.

## Finding Lines

1. Reduce the photo to 1200 pixels and smooth its brightness
2. Join neighboring pixels whose brightness changes in the same direction. Long and thin groups
   are lines
3. Solve for every pair of the 30 longest ones, and keep the solution that makes the greatest
   length of lines straight. Strong corrections must be clearly better
4. Solve again with all lines that fit

At least four lines must fit, and a third of the length of all. Otherwise nothing changes.

## Drawn Lines

They are kept until something else than the crop changes, such as a slider, a turn, or undo.
