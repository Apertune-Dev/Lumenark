# Proposal: Opening Photos Faster

## Why

- Large RAW photos take about a second to open, which adds up when going through a whole shoot
- Until then, the app showed the photo before it, or nothing but a text in the status bar

## What Changes

- While a photo is open, the app reads the next and the previous one. They open at once
- A photo that is not ready shows its thumbnail until it is. The panels and tools are locked
  meanwhile, because they still belong to the photo before it
- Photos from the grid of the Library open in Develop right away, with their thumbnail
- RAW files are decoded about 15 to 20 percent faster on four cores, with the same result
- A setting turns off reading in advance, for computers with little memory

## Not Included

- Reading the selected photo of the Library in advance. Most selected photos are never opened
- Stopping a decoder that is running
- A setting for the amount of memory

## Impact

- The app needs up to 1 GB more memory in Develop and in the loupe view
- No change of the catalog or of edits
