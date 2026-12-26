# ADR-033: Starting Values and Hot Pixels of RAW Photos

**Status:** Accepted
**Date:** 2026-12

## Context
RAW photos looked worse than the JPEG photos of the same camera until somebody edited them. They were soft and
noisy, and had colored dots from hot pixels. Purple and green fringes, which no lens profile describes, could not
be removed.

## Decision
New RAW photos start with sharpening and noise reduction. These are ordinary adjustments of the background that
the user can see and change. The edit graph also stores what they were at the start, so that the app can reset to
them, and knows that they are not an edit.

Hot pixels are part of decoding, not of the edits. They are found in the values of the sensor, where they differ
clearly from small lights, and repaired after interpolation, because `flashraw` cannot develop changed values.

Fringes are removed by a filter (ADR-022) before all other steps. It removes color, and only near strong edges.

## Alternatives Considered
- **Strength by the ISO value inside of the renderer:** Nothing to store, but the sliders would show 0 for a photo
  that is changed, and a later version with other values would change finished photos
- **An import preset with these values:** Exists already, but nobody would find it, and it is the same for all ISO
  values
- **Noise reduction of `flashraw`:** Measures the noise, but every change would need decoding again
- **Find hot pixels after interpolation:** No additional reading of the sensor, but they look like stars there
- **Interpolate again with own code:** Would leave no trace of a hot pixel, but replaces the most difficult part of
  the decoder

## Consequences
- All RAW photos in the library lose their hot pixels, also those that are finished. Everything else stays the same
- There is no switch for hot pixels. A star that is smaller than one pixel could be removed
- Without a graphics card, RAW photos are slower to show and export, because both filters are always used
- The edit graph has version 14. Older versions of the app cannot read it
