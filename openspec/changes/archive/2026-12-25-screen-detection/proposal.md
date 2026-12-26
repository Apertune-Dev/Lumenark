# Proposal: Colors of Each Screen Without Setting Them Up

## Why

- The user had to know what a color space is, and choose the right one for the screen
- There was one choice for all screens. Photos had wrong colors on all others, and in the second
  window
- Macs with a Display P3 screen only showed the colors of sRGB

## What Changes

- The app asks the system for the color profile of the screen that shows the window, and uses it.
  It notices when the window is moved to another screen, or when the profile is changed
- The second window has the colors of its own screen
- The user can still choose something else, for each screen separately
- Photos have all colors of Display P3 on Macs, on every screen that can show them

## Not Included

- Colors outside of sRGB on Windows with HDR or automatic color management
- Colors outside of sRGB on Wayland
- Highlights brighter than white on HDR screens

## Impact

- The choice of an earlier version stays, unless it was sRGB. That was the default, so it becomes
  "Automatic"
- `lumenark-screen` gets the dependencies `x11rb` and `objc2`, which were already used by others
- On Macs, the colors of buttons are slightly more saturated
