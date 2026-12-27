# Proposal: Camera Profiles from a Color Chart

## Why

- Photographers use charts like the Calibrite ColorChecker Passport Photo 2 for exact colors, and need another
  application to make a camera profile from them
- The app can already use such profiles

## What Changes

- Develop makes a camera profile from a RAW photo of a chart with 24 patches. It finds the chart, and its corners can be moved
- It shows how exact the colors are without and with the profile
- The gray patches can set the white balance and the exposure of the photo
- The profile is stored with the imported ones, and can be used for other photos of the camera

## Impact

- New code in `lumenark-image`, `lumenark-services`, and `lumenark-app`. No new library and no model
- ADR-053
