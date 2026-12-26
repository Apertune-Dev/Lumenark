# ADR-023: Color Mixer and Color Grading

**Status:** Accepted
**Date:** 2026-12

## Context
Changing single colors needs a definition of hue. Coloring tones needs a definition of shadows,
midtones, and highlights. Both need a place in the fixed order of ADR-014.

## Decision
1. **Order:** tone, color mixer, vibrance and saturation, color grading. This extends ADR-014.
2. **Hue is that of Oklab.** The mixer also calculates in Oklab, starting from linear light.
3. **Colors that cannot be stored get less saturated**, and keep their hue and lightness.
4. **Grading adds a color to encoded values** by brightness, and does not change the brightness.
5. **Both are adjustments of the background and of every layer** (ADR-020).

## Rationale
- **Hue:** In HSL, blue turns purple when its saturation changes, and yellow is much brighter
  than blue at the same lightness
- **Black and white:** The mixer sets the brightness of each color, and grading adds a tone

## Alternatives Considered
- **HSL:** Simpler and known from other apps, but see above
- **A 3D lookup table:** One step for everything, but loses light above white and precision
- **Lift, gamma, gain:** Usual for video. The ranges overlap completely, which makes it harder
  to change only the shadows

## Consequences
- The edit graph has version 7. Older versions of the app cannot read it
- Values of other apps cannot be copied, as their hues and ranges differ
