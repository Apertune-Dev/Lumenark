# Proposal: Open HDR Photos

## Why

- Phones save photos with a second, small image that tells which parts are brighter than white. The
  app ignored it, so these photos lost their brighter highlights, on the screen and in HDR exports
- The histogram ended at white, so nobody could see how much is above it

## What Changes

- JPEG photos keep their brighter highlights. The app shows them while **HDR** is on, and exports
  them to HDR files. It reads Ultra HDR (Android), ISO 21496-1, and the format of iPhones
- The highlights follow the crop, straightening, perspective, lens correction, and repairs
- While HDR is on, the histogram goes on for three stops above white, for RAW photos too. The number
  for highlights is the part that is brighter than the screen can show
- The Info tab says how bright a photo can get

## Not Included

- HEIC, which iPhones use unless the user chooses "Most Compatible", and AVIF. The app cannot open
  these files at all
- Separate edits for HDR, and changing the strength of the highlights
- Files whose ordinary photo is the brighter one. They open as before
- Highlights in thumbnails and soft proofs

## Impact

- Without HDR, all photos, edits, thumbnails, and exports stay exactly the same
- No new dependencies
