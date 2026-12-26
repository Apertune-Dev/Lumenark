# Proposal: Lens Correction from RAW Photos

## Why

The lens database does not know new lenses, for example the Sigma 28-105mm F2.8 DG DN Art. Its photos
from a Sony A7 V had no correction, although corners are 160 pixels away from where they should be. The
RAW files contain the values to correct this.

## What Changes

- **Use lens profile** also works for lenses that are missing in the database, if the photo contains a
  profile. If both are known, the user can choose
- **Start with a corrected lens** in the settings does this for new RAW photos

## Not Included

- Dark corners for Sony cameras, see ADR-042
- Correcting the lens of several photos in the library at once

## Impact

- Edit graph version 15 (ADR-042). Existing edits look the same
