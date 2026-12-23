# Tasks: History Stack

## 1. Catalog schema and API

- [ ] Migration step 5: `history_entries` table and `images.history_position`, appended to `MIGRATIONS`
- [ ] Migration creates entry 0 with the current edit graph for every existing image
- [ ] `Catalog::append_history`, `list_history`, `set_history_position`
- [ ] Pruning of unnamed entries beyond the byte budget (10 MB) and the step cap (100), oldest first, in the same transaction as the insert
- [ ] Named snapshots are never pruned; the current entry is never pruned
- [ ] Deleting an image deletes its history entries (cascade)
- [ ] Tests: upgrade keeps images and starts their history; failed upgrade rolls back; byte-budget and step-cap pruning; snapshot exemption; cascade delete; positions with gaps after pruning

## 2. Session

- [ ] `ImageSession::save` appends the finished step to the catalog in one transaction with the edit graph write
- [ ] Opening a photo and switching variants load the history into the undo and redo stacks
- [ ] Undo and redo move `history_position` and survive closing and reopening the photo
- [ ] Reverting to an entry appends a copy as a new entry; later entries stay
- [ ] A new edit after undoing appends at the end and keeps the abandoned entries
- [ ] Tests: undo after reopening; redo after reopening; revert keeps later entries; variants have separate histories

## 3. App

- [ ] History tab in the develop module's left panel, after `mockups/v2/screens/develop.js`: snapshots first, then steps, current entry highlighted, entries after the current position dimmed
- [ ] "New snapshot" asks for a name and appends a named entry
- [ ] Clicking an entry reverts to it, with the usual save failure handling
- [ ] The known gap "Undo steps are lost when another photo or virtual copy is opened" is removed from `docs/roadmap.md`

## 4. Review

- [ ] Decide the open questions in `design.md` (abandoned entries in the UI, renaming snapshots) before implementing
- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
