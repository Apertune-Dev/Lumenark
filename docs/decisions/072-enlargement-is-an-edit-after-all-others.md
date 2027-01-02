# ADR-072: Enlargement Is an Edit After All Others

**Status:** Accepted. Changes ADR-060
**Date:** 2027-01

## Context
The project owner asked for AI enlargement as an edit in Develop. ADR-060 made it a part of the export only, because every mask,
repair, and preview would have to handle four times the pixels. That is true if the photo is enlarged before the edits, but not if it
happens after them. Without an edit, users cannot see the result before exporting, and have to choose the size for each export again.

## Decision
1. **Edits can enlarge the photo 2, 3, or 4 times,** with the network of ADR-060. It comes after all other edits and the crop, where the
   export does it as well. Masks, repairs, and crops stay as they are
2. **Only the factor and the number of the network are saved** in the edit graph, as for noise removal (ADR-057). Photos keep their
   network when the app gets a better one, so this network has the number 1 now
3. **Develop enlarges only the visible part,** when it is zoomed in so closely that new details are visible, and nothing changed for a
   moment. The preview without them is shown until then
4. **Sizes of an export count from the enlarged photo.** The network only runs if the file gets more pixels than the edited photo has
   without it, so a small export stays fast
5. **Exports and prints can still enlarge without the edit,** as ADR-060 and ADR-063 say. Both together never enlarge more than four times

## Rationale
What the user sees at 100% has the same pixels as the exported file, and nothing has to be calculated for the whole photo before the
export. Opening a photo and moving a slider are as fast as before.

## Alternatives Considered
- **Enlarging before the edits,** like noise removal: Masks could follow finer edges, but each opened photo would take minutes without a
  graphics card, and up to 16 times the memory. Sharpening would have another effect
- **A new enlarged file in the library,** like Lightroom: Needs hundreds of megabytes for each photo, and the new file is not connected to
  the edits of the first. It can still be added later
- **Calculating the whole photo in the background:** Every change of a slider would start it again

## Consequences
- The edit graph has version 28. Older versions of the app cannot read it
- After each change and movement of the view, new details take a moment: less than a second to a few seconds with a graphics card, and
  up to half a minute for a large window without one
- Thumbnails, the preview of prints, and pictures for assistants do not show it, because they have too few pixels for it
- Close to the edges of what is visible, the network sees a little more than the view, so that parts fit to the whole
