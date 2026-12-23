# Design: Color Management

| Part | File |
|---|---|
| ICC profiles, conversion between numbers and light | `profile.rs` |
| Conversion for the screen, on CPU and GPU | `display.rs`, `display.wgsl` |
| TIFF files | `tiff_file.rs` |
| Tone and blend modes in Rec. 2020 | `adjust.rs`, `cpu/blend.rs`, `combine.wgsl` |

A profile is a matrix and one curve per channel. The few photos whose profile only has
tables are converted to ProPhoto RGB by `moxcms` first. Damaged profiles count as sRGB.

TIFF files are not compressed, because compression saves little with 16 bits, and all apps can
read them. EXIF data is copied except for the notes of the manufacturer, which contain
positions in the original file.

## Measured
- Exports in all color spaces, converted back with LittleCMS: 0.6 to 0.9 of 255 difference
  on average to the sRGB export
- Unedited RAW photos are identical to the previous version
- Rendering and opening take as long as before. A 16-bit TIFF with 16 megapixels takes 0.4 s to
  write, a PNG 1 s
