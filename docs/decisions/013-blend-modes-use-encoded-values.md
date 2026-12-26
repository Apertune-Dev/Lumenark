# ADR-013: Blend Modes Use Encoded Values

**Status:** Accepted (confirmed by project owner), changed by ADR-019: no clipping above white
**Date:** 2026-12

## Context
ADR-012 defines linear light for exposure, opacity and Normal blending, and leaves
the other blend modes open.

## Decision
All blend modes except Normal use sRGB-encoded values clipped to 0-1, with the
formulas of the W3C Compositing specification. Lighter Color and Darker Color, which
it does not define, choose the color with the higher or lower luminosity. The result
is converted back to linear light before opacity and mask are applied.

## Rationale
- **Familiar results:** Overlay, Soft Light and Hard Light pivot at 50% grey. In
  linear light that pivot is a much brighter tone
- **Documented formulas:** Results can be checked against a public standard

## Alternatives Considered
- **Linear light for all modes:** Rejected, results would differ from other editors

## Consequences
- These modes clip values brighter than white. Normal does not
- Every blended layer needs two conversions per pixel
