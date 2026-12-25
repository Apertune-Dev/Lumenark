# Proposal: Masks Follow the Lens Correction

## Why

- Masks move off their subject if the lens is corrected after drawing them, by up to a few percent
  of the photo. The layer then changes the wrong part, and users may not notice

## What Changes

- Masks stay on the same part of the photo when the lens correction changes: gradients, brush
  strokes, and subjects, also in groups and hidden layers
- Turning the correction off and on again restores masks exactly
- The history shows such a change as "Lens correction" only

## Not Included

- Correcting masks that shifted in older versions. The app cannot know whether the user has
  adapted them since
- Bent gradients and ellipses

## Impact

- No new version of the edit graph, and no new dependencies
- ADR-038 describes the decision
