# Proposal: Pick a Neutral Gray

## Why

- The white balance could be set with a click on something gray, but only with a small button in the Color tab that is easy to miss
- The picker did not know the camera profile, so the place did not become gray with a profile
- It accepted burned out areas, whose color is wrong, and gave the wrong reason if a group was selected

## What Changes

- A button in the bar above the photo, and the shortcut W. The button in the Color tab stays
- The color at the pointer is shown with its values, and whether it can be used
- The camera profile is considered. Burned out areas are refused, and colors that are too strong are explained
- If a group or an effect is selected, the background changes

## Impact

- `lumenark-image`, `lumenark-services`, and `lumenark-app`. No new library
