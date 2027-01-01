# Proposal: Export Size in Megapixels

## Why

Stock agencies, contests, and print services often give the size of photos in megapixels. The specification already asks for
this, but the export page only offered the long edge, the width, the height, and a percentage. For photos with different
crops, users had to calculate another size for each.

## What Changes

- The export page offers **Megapixels…** as an own size, from 0.1 to 400 with one decimal place
- Every photo gets that number of pixels with its own proportions. Smaller ones are only enlarged with **Enlarge with AI**
- Export presets keep the size

## Impact

- `lumenark-core` and `lumenark-app`. No new library, and no change of the catalog format
- Existing export presets work as before. Versions before this change cannot read presets with a size in megapixels
