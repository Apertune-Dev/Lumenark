# Design: Export Size in Megapixels

- **One megapixel is 1,000,000 pixels,** as for cameras and agencies, and not 1,048,576 as in some other applications.
- **Saved as tenths in a whole number.** `ResizeTarget` is compared to find out which preset is in use, and that is not
  reliable with fractions. More decimal places are not useful, because a side only has whole pixels.
- **Both sides are rounded to the nearest pixel,** so a photo can have slightly more or fewer pixels than the chosen number:
  2.5 megapixels of a photo with 6000 × 4000 are 1936 × 1291, which is 2,499,376.
- **At most 400 megapixels,** because photos are not enlarged beyond that. 400 megapixels of a photo with
  6000 × 4500 would be rounded to 400,011,174 pixels, so both sides get one pixel less in such a case.
- **A photo that would keep its width and height is left alone.** Otherwise, a photo with 6001 × 3999 would
  go through the network for minutes to reach 24 megapixels, and have the same size after it.
- **A decimal comma works like a point** in the field, because many keyboards and languages use it.
- **The label is a text of its own,** because another entry in the list of sizes would show a wrong text in languages
  that do not have it yet.
