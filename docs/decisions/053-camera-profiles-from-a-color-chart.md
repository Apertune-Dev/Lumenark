# ADR-053: Camera Profiles Are Made from a Color Chart in the App

**Status:** Accepted
**Date:** 2026-12

## Context
Photographers take a photo of a chart with 24 known colors, such as the Calibrite ColorChecker Passport Photo 2, to get
the same colors from every camera and light. So far, they needed another application to make a camera profile (`.dcp`) from it.
FlashRaw (ADR-016) can already write such files, and Lumenark can use them (ADR-032).

## Decision
1. **The result is a normal `.dcp` file**, stored and used like an imported one. Other applications can read it
2. **The chart is found without a model.** Areas of one color that form a grid are compared with the known colors. Users can
   move the four corners if it is not found
3. **A matrix is fitted first, then a small table.** The matrix keeps white. The table only corrects a part of what is left,
   is smooth, and is limited, so that gradients stay gradients
4. **The colors of the chart are the published values** (CIE Lab, D50) of charts made since November 2014
5. **The differences that users see are those of their photo**, after its white balance was corrected, and not the smaller ones
   of the profile alone
6. **A profile from a chart does not become the default.** It is for the light of one photo. Users can still choose it for all
   new photos

## Rationale
Few colors are measured, so a large table would only remember them and damage the colors between. A matrix with six free values
is stable, and is right for all brightnesses.

## Alternatives Considered
- **Only correct the open photo with its color mixer:** Does not help with other photos, and depends on the exposure
- **A model that finds charts:** Another download, for something that a grid of known colors makes easy
- **Only place the chart by hand:** Simple, but slower for users who do this for every light

## Consequences
- White balance is still corrected after the profile (ADR-032). If the camera had a very different white balance, the profile
  helps less or not at all. The app shows this, and advises to set the white balance in the camera
- A profile is for one kind of light. Light that is not even over the chart makes it less exact
