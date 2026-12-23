# Design: History Stack

## Storage

Migration step 5 (appended to `MIGRATIONS` in `lumenark-catalog/src/schema.rs`,
never editing existing steps):

```sql
CREATE TABLE history_entries (
    id INTEGER PRIMARY KEY,
    image_id TEXT NOT NULL REFERENCES images(id) ON DELETE CASCADE,
    position INTEGER NOT NULL,
    name TEXT,
    edit_graph TEXT NOT NULL,
    created_at TEXT NOT NULL,
    UNIQUE (image_id, position)
);
CREATE INDEX idx_history_entries_image ON history_entries(image_id, position);

ALTER TABLE images ADD COLUMN history_position INTEGER NOT NULL DEFAULT 0;
```

- One row per state. `edit_graph` is the same versioned JSON as
  `images.edit_graph`, so `EditGraph::from_json` upgrades entries written by
  older app versions automatically. Full graphs, not deltas: graphs are small
  (the ADR rejected pixel-level states, not graph states), and copies cannot
  get out of step with new kinds of edits.
- `name` is NULL for plain steps and set for named snapshots.
- `position` orders the entries of one image. Gaps are allowed (pruning
  removes rows), so undo/redo navigate to the nearest existing entry below or
  above the current position, not to `position ± 1`.
- `images.history_position` marks the entry that matches the current edit
  graph. Entry 0 is created with the image itself (at import, or during
  migration for existing images) and holds the graph the image had at that
  moment, so position 0 is always a valid, revertable state.
- Deleting an image cascades to its entries, like `folder_images` and
  `keyword_images` today.

## Catalog API (lumenark-catalog)

- `append_history(image_id, graph, name: Option<&str>)` — inserts the entry at
  the next free position, updates `history_position`, and prunes in the same
  transaction.
- `list_history(image_id) -> Vec<HistoryEntry>` — ordered by position.
  `HistoryEntry { position, name, graph, created_at }`.
- `set_history_position(image_id, position)` — moves the current marker;
  the caller writes the matching graph to `images.edit_graph` in the same
  transaction (undo, redo, revert).
- Pruning: after an insert, unnamed entries are deleted, oldest first, until
  the unnamed history of the image fits both bounds: a byte budget
  (`HISTORY_BYTE_BUDGET`, proposed 10 MB) and a step cap (`HISTORY_STEP_CAP`,
  proposed 100, matching `MAX_UNDO_STEPS`). Named snapshots are never deleted.
  Pruning never removes the entry at `history_position`.

## Retention

Entry sizes were measured by serializing real graphs (`EditGraph::to_json`):

| Graph content | JSON size |
|---|---|
| Empty graph | 0.5 KB |
| Typical edit (7 layers, curves, gradient + luminance mask) | 4.8 KB |
| Heavy brush mask (50 strokes x 200 points) | 153 KB |
| Subject mask, realistic, 512x512 | 146 KB |
| Subject mask, realistic, 1024x1024 | 551 KB |
| Subject mask, realistic, 2048x2048 | 2.0 MB |
| Subject mask, incompressible noise, 1024x1024 | 5.1 MB |

The variance comes from `MaskImage` (subject and AI masks), which is
run-length encoded inside the graph JSON. A count cap alone therefore cannot
bound growth: 100 typical steps are 0.5 MB, but 100 steps with 1024x1024
subject masks are 55 MB. The byte budget is the primary bound; the step cap
bounds the row count and the length of the history list in the UI. 10 MB is
about 2,000 typical steps or 20 subject-mask steps per image.

A content-hash-keyed graph store could deduplicate identical entries (undo and
redo revisit the same states, variants fork from the same graph), but that is
left out of this change; revisit it if catalogs grow large in practice.

## Session (lumenark-services)

- `ImageSession` keeps its in-memory `History` as today, but `finish_step()`
  no longer only pushes to the undo stack: the new state is appended to the
  catalog when the app saves (`ImageSession::save`), in one transaction with
  the `update_edit_graph` write. The step boundary is unchanged: pressing and
  releasing the mouse button, which is also when saving happens.
- Opening a photo (and switching variants) loads `list_history` into the
  session: entries below `history_position` form the undo stack, entries above
  it the redo stack. Undo and redo therefore work across sessions.
- Undo/redo move `history_position` and load the entry's graph; they do not
  delete or insert rows.
- Reverting to an entry (snapshot or step) appends a *copy* of that graph as a
  new entry and moves the position to it. Later entries stay in the log.
- A new edit after undoing appends at the end and moves the position there.
  The abandoned entries are kept (non-destructive principle; Lightroom-style
  truncation was rejected because it would delete named snapshots that lie
  after the current position). They remain visible and revertable.

## App (lumenark-app)

- The History tab of the develop module's left panel (`mockups/v2/screens/
  develop.js`) lists snapshots first, then the edit steps, newest last, with
  the current entry highlighted. Entries after the current position (abandoned
  or redoable) are shown dimmed. This follows Photoshop's opt-in "Allow
  Non-Linear History", which keeps such states in the panel, grayed out, after
  a new edit from an earlier state. darktable dims only redoable entries and
  deletes them on the next edit; Lightroom truncates silently. No tool found
  combines dimmed abandoned entries with persisted history.
- "New snapshot" asks for a name and appends a named entry with the current
  graph. Clicking an entry reverts to it (with the usual save failure
  handling). No pixel rendering is involved; reverting only swaps graphs.

## Concurrency

History writes happen at save time on the UI thread, on the same catalog
connection as `update_edit_graph` today. The import job keeps its own
connection and never touches history. No new locking is needed.

## Open questions

- **Snapshot of a snapshot:** naming an entry that already has a name renames
  it (proposed) rather than creating a copy.
