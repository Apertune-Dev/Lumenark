# Proposal: Sharpening and Noise Reduction

## Why

- The develop spec requires both, and the app had neither
- RAW photos need them most, because the camera does not do it for them

## What Changes

- Sharpening with amount, radius, and threshold
- Noise reduction for luminance and color, with a setting to keep detail
- Both for the whole photo or in a layer, so masks can limit them
- A Detail tab in Develop, with a small view of the photo at 100%

## Not Included

- Default values for new RAW photos. They start without sharpening and noise reduction
- Sharpening for the size of an export, which belongs to the export spec
- Suggesting a strength by the ISO value or by measuring the noise
- Removing single hot pixels
- AI denoise

## Impact

- Edit graph version 6. Older edits are upgraded and look the same. Older versions of the app
  cannot read them afterwards
- No new dependencies
