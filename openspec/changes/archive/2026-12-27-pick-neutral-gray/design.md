# Design: Pick a Neutral Gray

- `grey.rs` in `lumenark-image` measures the average of 5 × 5 pixels after the camera profile and before all edits, which is where the
  white balance works
- A place of a RAW photo is burned out if green is, because green reaches its limit first and is estimated from there. For other
  photos, one channel is enough
- The shown color has the current white balance and the curve of the RAW photo, so it looks like the photo without other edits
- The tool closes after a click that worked, and stays for another try after one that did not
- Measuring takes less than a millisecond, so it runs directly while the pointer moves
