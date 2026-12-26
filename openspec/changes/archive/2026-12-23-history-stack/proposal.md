# Proposal: History Stack

**Status: draft**

## Why

Undo steps are kept in memory only and are lost when another photo or virtual
copy is opened (known gap in [`docs/roadmap.md`](../../../../docs/roadmap.md)).
The develop spec already requires a per-image history stack with named
snapshots (`openspec/specs/develop/spec.md`), and the MCP spec assumes that
operations are recorded in each image's history
(`openspec/specs/mcp-server/spec.md`). This change stores the history in the
catalog, so that it survives closing and reopening a photo, and adds the UI to
create snapshots and revert to any previous state.

## What Changes

1. **Catalog** — a new `history_entries` table (migration step 5) holds one
   edit graph per step, plus named snapshots. A position marker on the image
   row tracks which entry is current, so undo and redo survive reopening.
   Plain steps are pruned, oldest first, when they exceed a byte budget
   (10 MB) or a step cap (100); named snapshots are never pruned.
2. **Session** — finishing a step appends it to the catalog when the edits are
   saved; opening a photo loads its history back. Reverting to an entry
   appends a new entry instead of rewriting or deleting history, in line with
   the non-destructive principle.
3. **App** — the History tab of the develop module's left panel (see
   `mockups/v2/screens/develop.js`) lists the steps and snapshots of the open
   photo, with commands to create a named snapshot and to revert to an entry.

## Impact

- **Existing catalogs:** migrated automatically on open by an append-only
  schema step, like all schema changes so far. No edits are touched; every
  image starts its history with its current edit graph as entry 0.
- **Storage:** each entry is a full edit graph JSON, measured from 0.5 KB
  (empty graph) to 5 MB (noisy subject mask). A byte budget (10 MB) and a step
  cap (100) on unnamed steps bound growth per photo; snapshots are exempt.
- **Active changes:** `fix-review-findings` adds an "Undo and Redo" requirement
  whose wording says steps are kept while the photo is open. When that change
  is archived, the modified requirement of this change supersedes it.
- **MCP server:** the mechanism this change adds is what
  `develop_apply_preset`'s "recorded in each image's history" scenario needs;
  wiring the MCP tools to it is out of scope here.
- **No new dependencies.**
