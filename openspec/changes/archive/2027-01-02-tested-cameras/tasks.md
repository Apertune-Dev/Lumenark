# Tasks

- [x] 1. Check that compares RAW photos with the picture of the camera
- [x] 2. List of photos in the public domain with addresses and checksums, and a script that downloads them
- [x] 3. Run it, look at the pictures, and fix what fails in Lumenark
- [x] 4. `docs/cameras.md`, linked from the README
- [x] 5. Definition of a beta version in the roadmap
- [x] 6. Spec

## Notes

- The check found two mistakes in Lumenark. Small versions of photos from Fujifilm X-Trans sensors were greenish, because the
  decoder leaves out red and blue in some blocks of 2 x 2 pixels. Panasonic cameras store the lens, and older ones the ISO
  value, only in the preview. Both have tests that failed before
- Small versions of X-Trans photos now take longer: 0.8 instead of about 0.3 seconds for 40 megapixels with four
  processor cores. The full size takes 2 seconds
- Dark areas at very high ISO values are purple, because `flashraw` cuts off noise below black. LibRaw does the same. This is
  not fixed here
- Leica, Nikon, and Olympus photos with other colors than in the camera have the same colors in LibRaw, so the camera used a
  style
- RWL files of Leica have the same content as RW2 files. One worked when it was renamed. The spec does not list them
