# Design: Rec. 2020 and Own Profiles for Exports

## Stored Settings

`ExportColor` is a color space or a profile with its path and intent. A color space is stored as
its name only, so settings and presets from before stay readable. Only the path of a profile is
stored. If the file is missing, the export does not start and names it.

## Conversion

- **Profiles with a matrix and curves** are converted like the color spaces of the app. They do
  not have intents.
- **Profiles with tables**, which almost all printers have, are looked up directly for every
  pixel, between the 8 closest values.

`moxcms` can convert to tables too, but only through a table of its own with 33 steps for red,
green, and blue. With a made-up printer, this was off by up to 22 of 255. The direct lookup is off
by at most 1, and LittleCMS by up to 12. The reference was the table itself, calculated with
64-bit numbers. An export of 24 megapixels takes about half a second longer than with a color space.

Colors are cut off at ProPhoto RGB before the lookup, like in soft proofs. Tables end at colors
that do not exist.

Many profiles have a table for one intent only. It then applies to both.

## Which Profiles

Only RGB profiles that can convert to their colors. Gray, CMYK, device link, abstract, and named
color profiles are refused as soon as the user picks them. The original file is stored in the
export, byte by byte.
