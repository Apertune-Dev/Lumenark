# Proposal: Smooth Previews and Histogram Styles

## Why

- Without a graphics card, every change of a photo was rendered on the UI thread. The window did
  not react for up to a second. The same happened for soft proofs and plugins, which always run
  on the CPU
- Thumbnails of layers were rendered on the UI thread as well, even with a graphics card
- The histogram showed three colors and the brightness on top of each other. Many photographers
  want a single curve from shadows to highlights

## What Changes

- Previews that the CPU renders, histograms, and thumbnails of layers are calculated in the
  background. The earlier picture stays until the new one is there
- If a preview is slow, a coarse one comes first
- The histogram has two styles: RGB, as before, and Light, with only the brightness

## Not Included

- Changes for previews on a graphics card. They are fast enough to be part of a frame
- Stopping a calculation that is running
- A faster CPU renderer

## Impact

- No change to saved edits, and no new dependencies
- A new setting `histogram_style`
