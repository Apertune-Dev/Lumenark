# Proposal: Logos and Better Watermarks

## Why

The owner asked for better watermarks, including a logo as a picture. The specification already asks for image
watermarks, custom offsets, and a choice of fonts, but the app had only one line of text in one font. Users also could
not see a watermark before they exported a photo.

## What Changes

- A watermark can be a **logo**: a PNG, JPEG, WebP, or TIFF file, with its transparency
- A text can have several lines and any font of the system
- A **preview** shows the watermark on a photo while the user changes it, and dragging there moves it
- The position is chosen in a grid as in the mockup, and can be moved from there
- A watermark that is too large is made smaller instead of being cut off
- Backups contain the logos

It is the same for the watermark of all exports and for that of a project, and also for export presets and galleries.

## Impact

- `lumenark-core`, `lumenark-image`, `lumenark-services`, and `lumenark-app`. `lumenark-services` now uses `fontique`,
  which the app had already. No other library, font, or asset
- Watermarks that are saved already look the same, except for texts that were cut off at the edge, and the
  margin in images that are wider than 5:1. The format of the
  catalog does not change, because it stores watermarks as JSON, where the new values are optional
- An older version ignores what it does not know: it has no watermark where a logo is used
