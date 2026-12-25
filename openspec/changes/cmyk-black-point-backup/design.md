# Design: CMYK, Black Point Compensation, and ICC Files in Backups

## CMYK

The direct lookup in tables now works for three and four channels and in both directions. An
export goes from light to inks, and a soft proof goes back to light.

`image` cannot write CMYK files. TIFF files are written with `tiff`, which was used already, and
JPEG files with `jpeg-encoder`. All four inks are stored in full detail and inverted, with the marker
of Adobe, as other programs expect. PNG, WebP, and AVIF have no CMYK, so an export does not start
with them. Transparency is ignored, like in RGB JPEG files.

## Black Point Compensation

Lightness is scaled in CIE XYZ so that black becomes the darkest color of the printer, and white stays
the same. The darkest color is found like Adobe published it: a ramp from black to white is
converted to the printer and back. Where the result is not exact, a parabola through the shadows
tells where they would reach black.

Perceptual tables since version 4 of ICC always expect the same black. The switch has no effect
on them.

Exports with the profiles FOGRA39, SNAP newsprint, and SWOP were compared with LittleCMS, with
both intents, with and without compensation. They differ by 0.1 to 0.2 of 255 on average, and black
is the same except for 1 of 255 in single inks.

## Soft Proof

The way back from the printer always uses the colorimetric table, because it was measured. The gamut
warning compares each color with what the colorimetric tables make of it. Before, it used the chosen
intent, and perceptual tables change almost every color. Tables are not exact, so a distance of
5 in CIE Lab is accepted, like in LittleCMS.

## Backups

- Every text in settings and presets that ends in `.icc` or `.icm` counts, so nothing is
  forgotten when settings are added. Only files with the signature of ICC are stored
- They are in `color-profiles/<hash>/<name>`, and `color-profiles.json` tells which path belongs to
  which file
- Files are only restored together with settings, because nothing else uses them
- If the path exists on the computer, nothing happens. Otherwise, the file is written to a folder
  next to the catalog, and the settings get its new path
- The hash is checked, and names in a backup cannot lead to another folder
