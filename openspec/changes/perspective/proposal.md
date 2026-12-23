# Proposal: Perspective Correction

## Why

- Walls lean inward in photos of buildings taken from below. Straightening alone cannot fix it

## What Changes

- **Sliders:** Vertical and Horizontal, below Straighten in the Crop tab
- **Automatic:** Level only rotates. Vertical makes vertical lines parallel. Full also does it
  with horizontal ones. Without enough clear lines, the photo stays as it is
- **Drawn lines:** along edges that should be vertical or horizontal. This replaces the tool for
  one level line
- The crop always stays inside the photo, and is as large as possible unless the user made it
  smaller

## Not Included

- An "Auto" mode that chooses between the others. Vertical is what it would mostly do
- Using the focal length of the photo
- Sliders for aspect ratio, scale, and offset

## Impact

- The edit graph gets version 9. Older edits are upgraded
- No new dependencies
