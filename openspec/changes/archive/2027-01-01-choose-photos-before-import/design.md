# Design: Choose Photos Before the Import

- **On by default:** the earlier design had it off, because every photo must be decoded. But nobody finds a switch for
  something that they expect to happen. The work is done after the visible thumbnails, and nothing waits for it. The
  setting has a new name in the file, because nearly every saved `false` is the old default and not a choice
- **Small previews are enough** to find similar photos, see the [evaluation](evaluation.md). ADR-046 stays as it is: the
  hash and its limits are the same. The hash of a preview is not stored, because that of the complete photo is better
- **Black bars:** cameras fit photos into 160 × 120 pixels. Bars are only removed where a usual shape of photos would have
  them, so that a dark photo is not cropped anywhere else
- **One thread uses the camera.** It first copies a photo that the user wants to see, then reads visible previews, and then
  compares the others
- **Temporary copies:** at most five, because the temporary folder can be in memory. The import does not use them: it checks
  each of its own copies, and both stay simple
- **The large view goes through the photos in the order of the grid.** Photos of a stack follow each other, and keep zoom and
  position, to compare faces. A decision goes on to the next photo, like in the comparison of a group
