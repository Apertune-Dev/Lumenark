# Proposal: Camera and Lens Filter, and Own Export Sizes

## Why

- Only assistants (MCP) could filter by camera and lens. The filter bar had no control for it
- The export page offered four fixed sizes, although exports can use any size

## What Changes

- The filter bar has menus for the cameras and lenses of the library. Several can be chosen, also in rules of smart folders
- They are compared by the complete name, so that "EOS R" does not include "EOS R5"
- The export page offers the long edge, the width, the height, or a percentage with any number
- Very long photos are not exported in full size any more if their short side would be less than one pixel

## Impact

- `lumenark-core`, `lumenark-services`, and `lumenark-app`. No new library, and no change of the catalog format
- Existing smart folders and export presets work as before
