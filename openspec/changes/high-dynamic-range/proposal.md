# Proposal: Highlights Brighter than White

## Why

- RAW photos contain highlights that are brighter than white. HDR screens can show them, but the
  app cut them off
- Exported files had no way to contain them
- Linux desktops support HDR since 2025, and Fedora is the most important system for the app

## What Changes

- **HDR** in the bar of Develop, and in Settings > Screen and print, shows highlights brighter than
  white on screens where HDR is on. It works in the second window as well
- The button is gray on other screens and explains why
- Colors outside of sRGB are visible while HDR is on
- JPEG and AVIF exports have the choice **HDR**. It is part of export presets
- Resized exports keep colors outside of sRGB. These were cut off before

## Not Included

- Separate edits for HDR
- The histogram, soft proofs, and thumbnails with highlights brighter than white
- Opening the brighter highlights of HDR files
- PNG, TIFF, WebP, and JPEG XL files with HDR
- Linux without Wayland

## Impact

- `vendor/egui-wgpu` is a changed copy of `egui-wgpu` (ADR-037)
- HDR is off until the user turns it on, so nothing changes for others
