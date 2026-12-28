# ADR-057: An Own Network Removes Noise Before All Edits

**Status:** Accepted
**Date:** 2026-12

## Context
The project owner asked for AI noise removal that runs on the computer. The noise reduction of ADR-022 has to choose
between noise and details. The runtime for models is ready, but no model was there. The spec asked for a layer with
the result, but a result has as many pixels as the photo, which is more than 100 MB for each one.

## Decision
1. **An own small network** (1.1 million values, 2.2 MB) is part of the app, like the one that finds the sky (ADR-050). It
   needs no provider, download, or network connection
2. **It is trained only with photos of Open Images that are listed as CC BY 2.0.** The noise is added to the values of a sensor,
   and the app itself develops these files, so that the network learns the noise that users see. The scripts are in the
   repository (`assets/denoise/`)
3. **Only the amount and the number of the network are saved** in the edit graph. The same network always finds the
   same noise, so the result is calculated again when a photo is opened or exported
4. **It comes before all other edits,** for the whole photo. Masks, repairs, and everything else see the photo without noise
5. **The network returns what to add to the colors.** Light above white and colors outside of sRGB, which it never sees, stay
6. **Photos keep their network.** A better one gets a new number, and the app keeps the old one for photos that use it
7. **It runs on the graphics card, and on the processor without one,** or if the card fails. Users are told about that

## Alternatives Considered
- **Ready networks,** such as NAFNet, Restormer, and SCUNet: Better, but trained with photos that only allow research, or
  for which nobody says what they allow. They are also many times slower
- **A layer with the result:** Could have a mask, but needs more space than the photo itself, in the catalog, in sidecars, and
  for shared projects
- **A layer that calculates it:** Would need the graphics card to keep both photos, and its place among other
  layers would change what the network sees
- **Using the values of the sensor:** Removes noise best, but needs another network for each kind of sensor, and does nothing for
  JPEG files. `flashraw` also does not let the app change these values
- **Saving results on the disk:** Opens photos faster, but needs about 150 MB for each. It can be added later

## Consequences
- The edit graph has version 22. Older versions of the app cannot read it
- A photo is shown with its noise first when it is opened. Exports wait
- Noise removal cannot be limited to a part of the photo. The other noise reduction still can
- Results of a graphics card and of the processor differ by rounding, which is not visible
- The project is responsible for the quality of this network (measurements: `assets/denoise/README.md`)
