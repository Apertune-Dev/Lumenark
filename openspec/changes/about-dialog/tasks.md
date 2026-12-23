# Tasks: About Dialog

## 1. Credits data

- [ ] A credits list in the app crate (one entry per source: name, license, link, optional note) with the Lumenark entry (version, Apache-2.0, link) and the Lensfun lens database entry (CC BY-SA 3.0, license and project links, database date)
- [ ] Unit test: the list contains both entries with their licenses and links

## 2. About dialog and application menu

- [ ] A menu button with a hamburger icon where the "⚙" toolbar button sits today, with "Settings…", "Catalog backup…", and "About…" entries; the "⚙" button is removed
- [ ] Each entry opens its window: the Settings window, the existing backup window of the `catalog-backup` change, and the About dialog
- [ ] An "About Lumenark" `egui::Window` following the Settings window pattern, showing the version, the Apache-2.0 license with a link, and the credits list; it opens from the menu
- [ ] The Settings window's bottom credits block (version, Lensfun links) and its "Backups…" button are removed so windows are not reachable from two places
- [ ] Manual check: all three windows open from the menu, the dialog shows the correct version, and the license links open in the browser

## 3. Roadmap

- [ ] The known-gaps row about the missing central credits UI is removed from `docs/roadmap.md`

## 4. Review

- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
