# Proposal: Develop Workspace

## Why

The project owner reviewed the app and found that it does not work like the mockups:

- Layers had a module of their own, although they belong to developing a photo
- "Open…" next to the name is a second way to get photos into the app
- Going to the next photo needed a detour through the library
- There were no visible tools for cropping, straightening, and masks. Cropping and
  straightening did not exist at all
- A layer was made for one kind of adjustment. It should be an area with all adjustments

## What Changes

- The modules are Library, Develop, and Export. Develop contains the layers
- "Open…" is gone. Photos come from the library
- Develop shows the photos of the library in a filmstrip below the photo
- Develop has a bar with tools: move, crop, straighten, brush, linear and radial gradient,
  brightness range, subject, before, mask, and filmstrip
- New: crop with aspect ratios, straighten by slider or by drawing a line, turn, and flip
- New: selecting a subject by drawing a box around it, without AI
- Adding a layer means choosing its area. Every layer has all adjustments

## Impact

- Edit graph version 4. Older edits are upgraded when they are loaded. Older versions of the
  app cannot read them afterwards
- Specs: `ui-framework`, `layers`, `masking`, `develop`
- No new dependencies
