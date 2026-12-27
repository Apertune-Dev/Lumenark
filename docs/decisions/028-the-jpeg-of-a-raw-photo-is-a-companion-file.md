# ADR-028: The JPEG of a RAW Photo Is a Companion File

**Status:** Accepted
**Date:** 2026-12

## Context
Cameras can save a RAW and a JPEG file for each shot. Users see them as one photo, with one rating
and one set of edits. The catalog had one entry for each file.

## Decision
The catalog has an entry for the RAW file only. The table `companions` stores the JPEG for the path
of the RAW file. The JPEG has no metadata and no edits of its own.

## Rationale
- Everything that works with photos, such as filters, folders, counts, and exports, needs no
  exception for pairs
- The table belongs to the file and not to an entry, so virtual copies share the JPEG

## Alternatives Considered
- **Two entries with a link:** Keeps the edits of both, but every list, count, and change would have
  to skip or repeat one of them
- **Only hiding one of the photos in the grid:** Simple, but ratings and keywords would differ
  without the user noticing

## Consequences
- Combining photos can delete edits of the JPEG, so the user is asked first
- The JPEG can only be shown and exported as the camera made it. To edit it, users separate the pair
