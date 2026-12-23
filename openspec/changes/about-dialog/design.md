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
- The active `info-panel-location` change specifies credit lines in the
  Info tab as the interim placement, and records central in-app credits
  (for example an About dialog) as the agreed future direction.

## Form

- A dedicated `egui::Window` titled "About Lumenark", following the
  Settings window pattern exactly (overlay window, an `about_open`
  flag, non-collapsible, scrollable content).
- **Opening it:** a small menu next to the "Lumenark" logo in the
  top-left corner of the main window's toolbar (an egui menu button).
  The menu holds two entries: "Settings…" and "About…". The "⚙"
  button on the right side of the toolbar is removed, so the menu
  becomes the single entry point for both windows. The Settings window
  itself is unchanged apart from losing its bottom credits block (see
  below); it no longer needs an About button of its own.
- Content: the app name and version (`env!("CARGO_PKG_VERSION")`), the
  Apache-2.0 license with a link, and the credits list.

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
- Manual check: the dialog opens from Settings, shows the correct
  version, and the license links open in the browser.
- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets
  -- -D warnings`, `cargo test --workspace --all-targets`.
