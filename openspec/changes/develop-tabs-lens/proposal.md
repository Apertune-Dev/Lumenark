# Proposal: Develop Tabs and Lens Correction

## Why

- All tools of the Develop module were in one long list. The project owner asked for sub-tabs
  with categories, names, and icons
- Lens correction was specified, but missing

## What Changes

- Tabs beside the photo: Light, Color, Mask, Lens, Crop, and Info
- Lens correction with profiles from the Lensfun database: distortion, color fringes, and dark
  corners. The lens is found by the metadata of the photo, or chosen by hand
- Manual correction, also without a profile
- Straightened and corrected photos are sampled with more pixels, so they stay sharp

## Not Included

- Removing purple and green fringes at high-contrast edges (longitudinal aberration)
- Reading lenses from the private data of manufacturers other than Canon and Nikon
- Own profiles, and updates of the database without updating the app

## Impact

- Edit graph version 5. Older edits are upgraded. Older versions of the app cannot read them
  afterwards
- New dependencies: `roxmltree` and `flate2`, both already used by others in the tree
- New data under CC BY-SA 3.0, about 0.5 MB
