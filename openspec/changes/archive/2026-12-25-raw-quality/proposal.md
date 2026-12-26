# Proposal: Quality of RAW Photos

## Why

- RAW photos looked soft and noisy next to the JPEG of the same shot, because cameras sharpen
  their JPEG photos and reduce noise in them
- Hot pixels of the sensor stayed in the photo as colored dots, and had to be repaired one by one
- Purple and green fringes around bright areas could not be removed, although the develop spec
  requires it

## What Changes

- New RAW photos start with sharpening and noise reduction that fits their ISO value. This can be
  turned off in the settings
- Resetting returns to these values. They do not count as an edit, so they are not copied to other
  photos, saved as a preset, or written to a sidecar on their own
- Hot pixels are found and removed while a RAW file is decoded
- The Lens tab has two sliders that remove purple and green fringes

## Not Included

- Other starting values for each camera. Presets for an import can replace them
- Changing photos that are in the library already, except for hot pixels
- Pixels that are too dark, and rows or columns that are damaged
- Finding fringes automatically

## Impact

- Edit graph version 14. Older edits are upgraded and look the same. Older versions of the app
  cannot read them afterwards
- Opening a RAW photo takes 0.2 to 0.4 seconds longer in a debug build
- No new dependencies
