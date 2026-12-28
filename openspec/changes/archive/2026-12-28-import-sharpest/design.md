# Design: Show the Sharpest New Photos

- **When:** the scan already decodes each photo to find similar ones, so it measures the sharpness then, before the photo becomes a small thumbnail.
- **What:** the finest details of a region next to slightly larger ones. Blur removes the finest details first, while light and contrast change both alike. The noise is estimated for each brightness, and subtracted.
- **Same regions:** only the same of 12 × 16 regions are compared. An earlier try compared the sharpest parts of each photo, and small movements of the camera changed the result.
- **Limit:** a mark needs a difference of 0.35. Real bursts without visible differences were below 0.3 ([evaluation](evaluation.md)).
- **Several photos** can have the mark "Sharper", because the order of photos that are about as sharp says nothing.
- **RAW and JPEG files** are not compared with each other, because cameras sharpen their JPEG files. Photos of another size are not compared either.
- **No model and no new dependency.** Therefore it does not know what the subject is. A photo with a sharp background and a blurred face can have the mark. The hint in the app says so.
- **Not stored:** the measurement is only needed until the import, and takes about 0.1 s for a photo with 3 to 4 megapixels after decoding.
