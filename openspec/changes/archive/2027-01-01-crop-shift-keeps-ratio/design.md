# Design: Shift Keeps the Ratio of the Crop

- **The ratio from before the drag**, and not the one at the moment when Shift is pressed. Otherwise, the result would depend on
  where the pointer was by chance, and a crop that became too narrow could not be rescued
- **Shift works at any time of a drag.** The crop is always calculated from its start, so it follows at once when Shift is pressed
  or released, also without moving the pointer
- **A chosen ratio stays as it is.** It is kept with and without Shift, so that Shift never breaks what the user chose
- **The same rules as for a chosen ratio:** the opposite corner or side stays, a dragged side grows the other direction from the
  middle, and the crop stops at the edge of the photo
- **The smallest crop:** dragging never makes a side shorter than 3% of the photo, but a crop that is smaller already is not
  enlarged. Otherwise, a strip with a kept ratio would jump as soon as it is touched
  This is also true without Shift, and with a chosen ratio, where before only the dragged side was limited
- **No setting and no shortcut to change.** Shift is a modifier of the drag, as for selecting layers
