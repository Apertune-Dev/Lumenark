# Proposal: Sliders for the Tone Curve

## Why
The spec requires regions of the tone curve (highlights, lights, darks, shadows) besides its points, but only the points exist.
With points alone, a user has to know where to click, and a small change of a range of tones needs several of them.

## What Changes
- Four sliders below the curve: Highlights, Lights, Darks, and Shadows, for RGB and for each channel
- The curve shows what the sliders do, and its points lie on it
- Saved edits have a new version, because an older app would silently lose the values. Photos that were edited before look the same
- The MCP server can read and change the values, like all other adjustments

## Not Included
- Moving the borders between the regions, as Lightroom Classic can
- Reading these values from the sidecars of other applications, which is a known gap for curves in general
