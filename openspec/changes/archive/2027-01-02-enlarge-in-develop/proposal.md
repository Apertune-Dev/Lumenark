# Proposal: AI Enlargement in Develop

## Why
AI enlargement works in exports and prints, but not as an edit in Develop, as the project owner noticed. Users cannot see the result before
they export, and choose the size again each time.

## What Changes
- **AI enlargement** in the Detail tab of Develop, with 2, 3, or 4 times the width and height
- Zoomed in, Develop shows the new details of the visible part, with progress
- Exports, prints, and copied edits use it. Assistants can set it with `ai_enlarge`
- ADR-072 changes ADR-060, which had refused an edit

## Out of Scope
- A new enlarged file in the library
- Enlarging before other edits, so that masks get finer
- Another network, or one that the user chose
