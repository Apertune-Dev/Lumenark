# Design: Themes

## Data

`Theme` in `lumenark-services` contains a palette, an accent color, a gray, the density, and the
text size. It does not depend on the UI library. The settings contain the whole theme and the name
of the one that it was at first. So a deleted theme or a missing `themes.json` changes nothing.

Built-in themes only set colors when they are chosen. Density and text size stay, because they
fit the user and the screen. Themes of the user set everything.

## Readability

The contrast is calculated as defined by WCAG 2. Text on the accent color is black or white,
whichever is easier to read, so it always has enough contrast. A test checks each offered accent
color on each palette. The light palettes offer darker versions of the same colors.

## Text Size

The text size changes the zoom of `egui`. All sizes grow together, so text still fits its button.
`egui` has shortcuts for this already (Ctrl with +, −, and 0). The app reads the zoom at the start
of each frame, and keeps a changed one in the settings. Both ways are limited to 80 to 200 %.

## Gray Around the Photo

The gray is separate from the color of text fields, which share a color in `egui`. It has no tint,
because the type only has one value. Text next to a photo is black or white to match.
