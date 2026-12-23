# Design: Known Gaps after Milestone 8

## Keywords and folders
Both are trees with sets of photos. They share the code in `tree.rs` (catalog) and
`library_sidebar.rs` (app). Keywords ignore upper and lower case, folders do not.

A photo is only stored with the keywords it was given. "Places" finds photos with
"Places/Italy" because the library looks inside of each keyword.

## Smart folders
A smart folder is a row in `folders` with a rule as JSON: a place and a `PhotoFilter`. It is
evaluated in memory, like the filter bar. A rule cannot be based on another smart folder,
so rules cannot form a circle.

"The last 30 days" is stored as a number of days, not as a date.

## Removing photos
Deletes the rows of the photos, and with them edits, ratings, folders, and keywords. Importing
the files again adds them as new photos.

## RAW files
They are developed to 8-bit sRGB when opened, so everything after that works as for JPEG
files. Thumbnails are developed with half the size, which is two to three times as fast.

The maker note of a RAW file can be larger than a JPEG file allows for all EXIF data.
It is left out in this case, so that the rest is kept.

## USB cameras
See ADR-017. Names of files come from the camera, so characters that have a meaning in
paths are replaced.
