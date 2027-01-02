# ADR-073: An Own Network Sharpens by Changing Light

**Status:** Accepted
**Date:** 2027-01

## Context
The project owner asked for AI sharpening of the whole picture that is not destructive, and allowed ready-made models with a license that fits
to Apache-2.0. Sharpening with a radius makes edges steeper, but it does not know how a photo became soft, and it also sharpens noise. Edits are
calculated again for every change, so a network that needs seconds cannot be one of the usual steps.

## Decision
1. **An own small network** finds what is missing in photos that are a little out of focus, moved, or soft because of the lens. It is built into
   the app, and trained like the one that removes noise, only with photos that allow commercial use and changes
2. **It returns by how many stops the light of each pixel changes,** the same for all colors, and at most three
3. **It is an adjustment,** with an amount and the number of the network, in the sharpening of the background and of each layer. So masks, opacity,
   presets, copied edits, and the history work like for all others. Photos keep their network when the app gets a better one
4. **The result becomes a second version of the photo** in memory. Edits multiply the light by the difference between both versions, at the same place
   and in the same size. The network runs once for each photo, for any amount, mask, and number of layers
5. **Noise comes first.** With AI noise removal, the network looks at the photo without any noise. Without it, the network leaves noise as it is

## Rationale
The difference in light can be used after the removal of noise and together with any other edit, in one step that a graphics card calculates at once.
Colored lines along edges, a common mistake of such networks, are impossible. A part of the photo, such as the eyes, can be sharpened with the
masks that exist already.

## Alternatives Considered
- **nagi_sharpen** (Apache-2.0, trained with photos that were taken twice, in focus and not): its own measurements say that it makes real photos only 0.02 to 0.18
  dB better, and half of them slightly worse. Each of its networks has 10 MB
- **NAFNet** (MIT): only for the movement of a camera in videos, not for lenses or focus. It has tens of megabytes to hundreds
- **Other ready-made networks:** mostly trained with the same videos, or with licenses that do not allow every use
- **Networks that invent details** (GAN, diffusion): faces and letters could become others, and photos must stay true
- **A setting for the whole photo only,** like noise removal: simpler, but people often want to sharpen only a face or an animal
- **Saving the result in the catalog:** tens of megabytes for each photo, and the network can find it again

## Consequences
- The edit graph has version 29. Older versions of the app cannot read it
- A sharpened photo that is open needs as much memory again, 8 bytes for each pixel
- Opening such a photo takes longer: seconds with a graphics card, and up to a minute without one. The photo is shown without it until then
- Strong blur stays. The network does not invent details, so the result is weaker than that of programs that do
