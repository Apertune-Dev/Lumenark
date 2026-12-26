# Design: About Dialog

## Existing state

- The Settings window (`egui::Window` overlay, toggled from the toolbar)
  ends with a credits block: the app version, a "Lens data:" line with
  hyperlinks to Lensfun and the CC BY-SA 3.0 license, and the lens
  database date (`LensDatabase::shared().date`). This is the only
  in-app credit today.
- Repo level: `assets/lensfun/README.md` (license, credit, changes,
  version, license text alongside), `docs/dependencies.md` (license
  registry), and ADR-007's consequence that distributions carry license
  texts and attribution.
- The active `info-panel-location` change first specified credit lines
  in the Info tab as the interim placement; this change moved the
  place-name credit to the About dialog and records central in-app
  credits as the agreed direction.

## Form

- A dedicated `egui::Window` titled "About Lumenark", following the
  Settings window pattern exactly (overlay window, an `about_open`
  flag, non-collapsible, scrollable content).
- **Opening it:** a menu button with a hamburger icon where the "⚙"
  settings button sits today (right side of the toolbar). The "⚙"
  button is removed. The menu holds three entries, each opening its
  window:
  - "Settings…" — the Settings window, as today.
  - "Catalog backup…" — the backup window of the `catalog-backup`
    change (merged as PR #93): automatic daily backups, manual
    backups, and restore. The menu item is only the entry point; this
    change adds no backup code.
  - "About…" — the About dialog.
  - "Exit" — below a separator, closes the application through the
    normal window close (`ViewportCommand::Close`), so the existing
    `on_exit` handler saves settings and edits exactly like the
    window's close button.

  The Settings window itself is unchanged apart from losing its bottom
  credits block (see below). Its "Backups…" button in the Catalog
  section is removed as well, so the menu is the single entry point
  for all three windows.
- Content: the app name and version (`env!("CARGO_PKG_VERSION")`), the
  Apache-2.0 license with a link, and the credits list.

History: the menu was first specified next to the logo in the top-left
corner with two entries (Settings, About). It moved to a hamburger
button replacing the gear button, gained the catalog backup entry once
that feature landed, and gained Exit at the bottom.

## Credits as data

- The credits are a plain data list in the app crate — one entry per
  source: name, license, link, and an optional note (e.g. the lens
  database date). Future changes (map tiles, place-name data) add one
  entry each; no dialog code changes.
- First entries:
  - **Lumenark** — version, Apache-2.0, link to the license/repository.
  - **Lensfun lens database** — CC BY-SA 3.0, link to the license and
    to lensfun.github.io, note with the database date, like the
    Settings window shows today.
- Rendering: one block per entry (strong name, license hyperlink, note
  as weak text), in a scroll area.

## Interaction with info-panel-location

- The delta of the active `info-panel-location` change is amended in
  the same proposal: the normative sentence and the "Data source
  credits" scenario that placed credit lines in the Info tab are
  replaced by a reference to the About dialog. The Info tab keeps the
  OpenStreetMap attribution on the map itself — the OSM tile policy
  requires it there, independent of any central credits.
- Repo-level attribution (README next to bundled data,
  `docs/dependencies.md`) stays as it is; the About dialog is the
  in-app layer, not a replacement for the repo documentation.

## Roadmap

- The known-gaps row "Credits for bundled data ... a central credits UI
  such as an About dialog is missing" is resolved by this change and is
  removed from `docs/roadmap.md` at implementation time.

## Testing

- Unit test: the credits list contains the Lumenark entry (version,
  Apache-2.0) and the Lensfun entry (CC BY-SA 3.0 with license link).
- Manual check: the dialog opens from the hamburger menu, shows the
  correct version, and the license links open in the browser.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
  -- -D warnings`, `cargo test --workspace --all-targets`.
