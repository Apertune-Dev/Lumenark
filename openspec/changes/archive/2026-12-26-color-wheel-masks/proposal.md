# Proposal: Masks From the Color Wheel

## Why

- The color range mask starts from a color in the photo, and its tolerance mixes hue, saturation, and brightness. Users
  cannot see which colors belong to it, or select "all blues, but only the strong ones"

## What Changes

- A **Wheel** tool in the tool bar, and "Color wheel" in the "+ Area" menu. It creates a mask from a part of a color wheel:
  a range of hues with a width, and a range of saturation
- The range is changed in the wheel, with sliders, or with a click on a color in the photo
- The color range with samples stays as it is

## Impact

- The edit graph gets version 19, with another kind of mask
- No new library
