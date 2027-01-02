# Proposal: AI Sharpening

## Why
The project owner asked for AI sharpening that works on the whole picture and is not destructive. The sharpening sliders make edges
steeper, but cannot bring back details of a photo that is a little out of focus, moved, or taken with a soft lens.

## What Changes
- **AI sharpening** with an amount in the Detail tab, for the whole photo and for each layer with its mask
- An own small network for it, which changes only light and not colors (ADR-073)
- Exports, prints, presets, and copied edits use it. Assistants can set it with `ai_sharpen`

## Out of Scope
- Photos that are so blurred that details would have to be invented
- Another network, or one that the user chose
- Object removal and more AI masks, which are changes of their own
