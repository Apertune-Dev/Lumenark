# Design: Open HEIC, AVIF, and Apple ProRAW

See ADR-040 for the reasons.

## Reading files

- The content decides whether a file is HEIC, AVIF, or something else, like for other formats
- `container.rs` reads the items of a file, their properties, and how they belong together. Numbers from
  the file are limited, so that damaged files cannot use much time or memory
- `photo.rs` finds the photo, its metadata, transparency, and gain map. Rotation is only taken from the
  file structure. The EXIF data of phones repeats it, and applying both would turn photos twice
- `single.rs` writes a small file with one picture for the decoder of the system. It says that the colors
  are sRGB, so that no decoder converts them
- `yuv.rs` converts the colors of AV1. HEVC decoders do this themselves

## Colors

- A color profile has priority over the codes of ITU-T H.273. Curves for video count as sRGB, like in
  browsers
- Light in HDR10 and HLG is compared with white at 203 cd/m², like in our own HDR exports. So an export
  that is opened again has the same light

## Missing decoders

- `photo_info` fails if the decoder is missing. It is called for each import, so the file is not added, and
  the report says why

## ProRAW

- The `jpegxl` feature of `flashraw`. Everything else already worked, because ProRAW is an ordinary DNG file
  with finished colors (linear DNG) and a map that brightens parts of the photo
- `PhotoInfo::is_processed` is set for DNG files with finished colors. Small RAW files of Canon also have
  them, but their noise is not reduced
