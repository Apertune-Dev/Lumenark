# Design: WebP Quality and Export Destinations

## WebP

- `WebPEncodeRGBA` of the installed libwebp writes files with a quality, next to the lossless function that was used so far
- What was saved before has no choice between them. Presets and settings of older versions stay lossless, so that the same
  preset keeps making the same files. New settings are not
- The format has at most 16383 pixels per side. The error says so

## Destinations

- `ExportTargets` finds the folder and the name of every file before the export starts. Names are unique per folder
- **Folders like in the Library:** the whole path of a virtual folder is used, with characters replaced that some systems do
  not allow. A photo in several folders is exported once: into the folder that the user exports from, or else into the
  most nested one. Photos without a folder go directly into the chosen one. Smart folders are left out, because they
  contain no photos of their own
- Folders are only created inside of the chosen one if that exists. Otherwise the files of a removed drive would end up in
  its empty mount point
- **Next to the originals:** files there are often photos that are not in the library, such as the JPEG files of a camera.
  Nothing is replaced, so "Overwrite" is not offered and becomes "Rename". A name that belongs to an original in the
  library gets a number
- Retrying keeps the names of the first attempt. If the destination was changed in the meantime, names that are taken get
  a number
- The second file of a RAW and JPEG pair is now protected like every other original, for all destinations
