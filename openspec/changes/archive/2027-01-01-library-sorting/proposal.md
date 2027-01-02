# Proposal: Sort the Library

## Why

The Library always shows the photos taken last first. Photographers also look for the best ones, for what they just
imported, or for a number in a file name, and tell the story of a day from its beginning. The specification already says
that the sort order is restored, but there was none to choose.

## What Changes

- A menu above the grid sorts by capture time, import time, file name, rating, or color label, in both directions
- The loupe, the filmstrip, and everything that uses several selected photos follow this order
- The choice stays after a restart

## Impact

- `lumenark-core`, `lumenark-services`, and `lumenark-app`. No new library, and no change of the catalog format
- Nothing changes until the user chooses something else. Assistants (MCP) still get the latest photos first
