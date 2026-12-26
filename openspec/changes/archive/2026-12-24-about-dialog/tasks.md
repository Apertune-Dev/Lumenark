# Tasks: About Dialog

## 1. Credits data

- [x] A credits list in the app crate (one entry per source: name, license, link, optional note) with the Lumenark entry (version, Apache-2.0, link) and the Lensfun lens database entry (CC BY-SA 3.0, license and project links, database date)
- [x] Unit test: the list contains both entries with their licenses and links

## 2. About dialog and application menu

- [x] A menu button with a hamburger icon where the "⚙" toolbar button sits today, with "Settings…", "Catalog backup…", and "About…" entries; the "⚙" button is removed
- [x] Each entry opens its window: the Settings window, the existing backup window of the `catalog-backup` change, and the About dialog
- [x] An "About Lumenark" `egui::Window` following the Settings window pattern, showing the version, the Apache-2.0 license with a link, and the credits list; it opens from the menu
- [x] The Settings window's bottom credits block (version, Lensfun links) and its "Backups…" button are removed so windows are not reachable from two places
- [x] An "Exit" entry below a separator closes the application like the window's close button (settings and edits are saved by the existing `on_exit` handler)
- [ ] Manual check: all three windows open from the menu, the dialog shows the correct version, the license links open in the browser, and Exit closes the app with edits saved

## 3. Roadmap

- [x] The known-gaps row about the missing central credits UI is removed from `docs/roadmap.md`

## 4. Review

- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`

## Archived

The open checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
