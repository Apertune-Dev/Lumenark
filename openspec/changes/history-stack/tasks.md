# Tasks: History Stack

## 1. Catalog schema and API

- [x] Migration step 5: `history_entries` table and `images.history_position`, appended to `MIGRATIONS`
- [x] Migration creates entry 0 with the current edit graph for every existing image
- [x] `Catalog::ensure_history`, `list_history`, `save_history` (append, rename, and position move in one transaction; the planned `append_history`/`set_history_position` were merged into `save_history`)
- [x] Pruning of unnamed entries beyond the byte budget (10 MB) and the step cap (100), oldest first, in the same transaction as the insert
- [x] Named snapshots are never pruned; the current entry and the base state (entry 0) are never pruned either
- [x] Deleting an image deletes its history entries (cascade)
- [x] Tests: upgrade keeps images and starts their history; failed upgrade rolls back; byte-budget and step-cap pruning; snapshot exemption; cascade delete; positions with gaps after pruning

## 2. Session

- [x] `ImageSession::save` appends the finished step to the catalog in one transaction with the edit graph write
- [x] Opening a photo and switching variants load the history into the undo and redo stacks
- [x] Undo and redo move `history_position` and survive closing and reopening the photo
- [x] Reverting to an entry appends a copy as a new entry; later entries stay
- [x] A new edit after undoing appends at the end and keeps the abandoned entries
- [x] Tests: undo after reopening (also end-to-end through `open_loaded`); redo after reopening; revert keeps later entries; variants have separate histories

## 3. App

- [x] History tab in the develop module's left panel, after `mockups/v2/screens/develop.js`: snapshots first, then steps, current entry highlighted, plain steps off the visited path dimmed
- [x] "New snapshot" asks for a name and appends a named entry
- [x] Clicking an entry reverts to it, with the usual save failure handling
- [x] The known gap "Undo steps are lost when another photo or virtual copy is opened" is removed from `docs/roadmap.md`

## 4. Review

- [x] Open question decided: naming an entry that already has a name renames it in place; creating a snapshot appends a named copy and makes it current
- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
