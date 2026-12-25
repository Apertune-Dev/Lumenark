# Proposal: Correct Colors in AVIF Files, Soft Proofs, and on Managed Screens

## Why

- AVIF files did not say which color space they use, so exports in anything but sRGB had wrong
  colors in every other app
- Soft proofs were limited to sRGB. Printers can print some colors that sRGB does not contain.
  These were missing, and the gamut warning did not mark them
- macOS, and Windows with HDR or automatic color management, convert colors for the screen
  themselves and expect sRGB. If the user had chosen another color space, colors were converted
  twice. The app even recommended this for Macs

## What Changes

- AVIF files contain the ICC profile of their color space
- Soft proofs keep colors outside of sRGB, and compare them with those of the printer
- The app notices whether the system converts colors. It then uses sRGB, and the settings explain
  why there is no choice. The choice of the user is kept for when it is needed again
- The profiles in all exports follow the ICC specification exactly

## Not Included

- Colors outside of sRGB on the screens of Macs, and on Windows with HDR
- Highlights brighter than white on HDR screens, and HDR exports
- Finding the profile of a screen automatically, and one for each screen
- Export in Rec. 2020 or with an own ICC profile

## Impact

- New crate `lumenark-screen`, because asking Windows needs `unsafe` code
- Soft proofs of photos with very saturated colors look different
