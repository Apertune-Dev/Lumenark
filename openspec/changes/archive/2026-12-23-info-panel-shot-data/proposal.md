# Proposal: Info Panel Shot Data

**Status: draft**

## Why

The Info tab of the Develop module shows the camera, lens, focal length, and
aperture of a photo, but not the ISO or the shutter speed, although both are
standard EXIF data that the metadata parser already reads past. Photographers
expect the exposure triangle (aperture, shutter speed, ISO) together when they
check how a photo was taken. The contents of the Info panel are not specified
anywhere yet; this change specifies and adds the two missing values.

## What Changes

1. **Metadata** — `Shot` in `lumenark-image` gains the ISO and the shutter
   speed, extracted from the EXIF tags `ISOSpeedRatings`/`PhotographicSensitivity`
   and `ExposureTime`, like the aperture and focal length today.
2. **App** — the Info tab shows an ISO row and a shutter speed row after the
   aperture, formatted the way cameras display them (ISO 400, 1/250 s, 2 s).
   Rows whose value is missing are omitted, like the other optional rows.

## Impact

- **Specs:** adds one requirement to the `ui-framework` spec. It does not
  conflict with the active `develop-tabs-lens` change, which specifies the
  tabs themselves but not the panel contents.
- **Catalog:** no schema change; the values are read from the file metadata at
  open time, not stored.
- **Exports:** unchanged; the EXIF written to exports already carries the
  original tags.
- **No new dependencies.**
