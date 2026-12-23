# Proposal: Spot Removal and Healing

## Why

- Dust on the sensor and blemishes are among the first things to remove from a photo
- The layers spec lists clone and heal, and the app had neither

## What Changes

- **Repair tool (Q):** click on a spot or paint over it. The app chooses a fitting part of the
  photo nearby and replaces the spot with it
- **Heal** uses the structure of the other part, with the color and brightness around the spot.
  **Clone** copies it as it is
- Each repair can be moved, changed in size and softness, get another source, and be deleted
- Repairs come before everything else, so all adjustments and layers apply evenly

## Not Included

- Removing large objects by generating new content. That belongs to the AI integration
- Finding dust automatically
- Copying repairs to other photos. Presets and copied adjustments leave them out
- Repairs as a layer with opacity and a blend mode. See ADR-024

## Impact

- Edit graph version 8. Older edits are upgraded and look the same. Older versions of the app
  cannot read them afterwards
- No new dependencies
