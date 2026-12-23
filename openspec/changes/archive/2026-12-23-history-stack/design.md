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

Implemented in `lumenark-catalog/src/history.rs`:

- `ensure_history(image_id, graph) -> (Vec<HistoryEntry>, i64)` — reads the log
  and the current position, creating entry 0 with `graph` if the image has no
  entries yet. New images also get entry 0 from `insert_image_with_graph`.
- `list_history(image_id) -> Vec<HistoryEntry>` — ordered by position.
  `HistoryEntry { position, name, graph, created_at }`.
- `save_history(image_id, HistorySave) -> Vec<i64>` — writes the current graph
  and position, appends new entries, applies renames, and prunes, all in one
  transaction. Returns the pruned positions so the session can drop them.
  (The planned `append_history`/`set_history_position` were merged into this
  one method so that a save is atomic.)
- Pruning: after an insert, unnamed entries beyond the base state are deleted,
  oldest first, until they fit both bounds: a byte budget (`BYTE_BUDGET`,
  10 MB) and a step cap (`STEP_CAP`, 100). Named snapshots, the base state
  (entry 0), and the entry at `history_position` are never deleted.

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

Implemented in `lumenark-services/src/history.rs` (`History`) and `session.rs`:

- The session keeps the log and the visited path in memory: `undo` and `redo`
  stacks of positions, the current position, and the highest persisted
  position. `finish_step()` appends a state to the in-memory log when the
  graph changed; `ImageSession::save` writes everything new to the catalog in
  one transaction (`save_history`). The step boundary is unchanged: pressing
  and releasing the mouse button, which is also when saving happens.
- Opening a photo (and switching variants) loads the log via
  `History::load_from`: entries below `history_position` form the undo stack,
  entries above it the redo stack. Undo and redo therefore work across
  sessions.
- Undo/redo move `history_position` and load the entry's graph; they do not
  delete or insert rows. They follow the visited path, not the log order, so
  undoing after an edit goes back to the state the user came from.
- Reverting to an entry (snapshot or step) appends a *copy* of that graph as a
  new entry and moves the position to it. Later entries stay in the log.
- A new edit after undoing appends at the end and moves the position there.
  The abandoned entries are kept (non-destructive principle; Lightroom-style
  truncation was rejected because it would delete named snapshots that lie
  after the current position). They remain visible, dimmed, and revertable.
- Creating a snapshot appends a named copy of the current graph and makes it
  current. Naming a state that already has a name renames it in place
  (decided; was an open question).

## App (lumenark-app)

- The History tab of the develop module's left panel (`mockups/v2/screens/
  develop.js`) lists snapshots first, then the edit steps, with the current
  entry highlighted. Plain steps off the visited path (abandoned or redoable)
  are shown dimmed; named snapshots never are. This follows Photoshop's
  opt-in "Allow Non-Linear History", which keeps such states in the panel,
  grayed out, after a new edit from an earlier state. darktable dims only
  redoable entries and deletes them on the next edit; Lightroom truncates
  silently. No tool found combines dimmed abandoned entries with persisted
  history.
- "New snapshot" asks for a name and appends a named entry with the current
  graph. Clicking an entry reverts to it (with the usual save failure
  handling). No pixel rendering is involved; reverting only swaps graphs.

## Concurrency

History writes happen at save time on the UI thread, on the same catalog
connection as `update_edit_graph` today. The import job keeps its own
connection and never touches history. No new locking is needed.

## Open questions

None left; the snapshot renaming question was decided during implementation
(rename in place, see Session).
