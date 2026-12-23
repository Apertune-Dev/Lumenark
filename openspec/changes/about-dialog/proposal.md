# Proposal: About Dialog

**Status: draft**

## Why

The application bundles data whose licenses require attribution: the
lens database (Lensfun, CC BY-SA 3.0) today, and map tiles and
place-name data once the info panel location change is implemented.
Today the only in-app credit is a small block at the bottom of the
Settings window (version, a Lensfun link, a CC BY-SA 3.0 link); the
full attribution lives in repo documentation (`assets/lensfun/README.md`,
`docs/dependencies.md`). Users of the built application should see the
credits in the application itself, in one central place. The info panel
location change recorded this as the agreed direction: credits
centralized in the UI, for example in an About dialog.

## What Changes

1. **About dialog** — a dedicated window (the same `egui::Window`
   overlay pattern as the Settings window) that shows the version of
   the application, its Apache-2.0 license, and a list of credits.
2. **Credits as data** — the credits are a list in the app crate
   (source, license, link, note), so that every future data source adds
   one entry. The first entries are the application itself and the
   Lensfun lens database (with its CC BY-SA 3.0 license, link, and
   database date, like the Settings window shows today).
3. **Application menu** — a small menu next to the "Lumenark" logo in
   the top-left corner of the main window holds "Settings…" and
   "About…". The "⚙" toolbar button is removed, and the Settings
   window's bottom credits block (version, Lensfun links) is removed
   with it, so credits live in the dialog only.
4. **Info panel location** — the active `info-panel-location` change is
   amended in this proposal: the credit of the place-name data moves
   from an Info-tab credit line to the About dialog. The Info tab keeps
   only the OpenStreetMap attribution on the map itself, which the OSM
   tile policy requires there regardless.

## Impact

- **Specs:** adds one requirement ("About Dialog") to the `ui-framework`
  spec, and amends the delta of the active `info-panel-location`
  change (its "Data source credits" scenario moves to the About dialog).
- **Toolbar and Settings window:** the toolbar gains a menu next to the
  logo and loses the "⚙" button; the Settings window loses its bottom
  credits block. Everything else is unchanged.
- **Roadmap:** resolves the known-gaps row about the missing central
  credits UI (removed when this change is implemented).
- **No new dependencies.**
- **No catalog or export changes.**
