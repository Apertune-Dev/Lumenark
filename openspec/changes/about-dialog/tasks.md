# Tasks: About Dialog

## 1. Credits data

- [ ] A credits list in the app crate (one entry per source: name, license, link, optional note) with the Lumenark entry (version, Apache-2.0, link) and the Lensfun lens database entry (CC BY-SA 3.0, license and project links, database date)
- [ ] Unit test: the list contains both entries with their licenses and links

## 2. About dialog

- [ ] An "About Lumenark" `egui::Window` following the Settings window pattern, showing the version, the Apache-2.0 license with a link, and the credits list
- [ ] An "About…" button in the Settings window opens the dialog; the Settings window's bottom credits block (version, Lensfun links) is removed so credits are not duplicated
- [ ] Manual check: the dialog opens, shows the correct version, and the license links open in the browser

## 3. Roadmap

- [ ] The known-gaps row about the missing central credits UI is removed from `docs/roadmap.md`

## 4. Review

- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
