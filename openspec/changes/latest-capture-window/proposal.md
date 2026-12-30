# Proposal: Latest Capture in the Second Window

**Status: draft**

## Why

During a tethered session, and while a folder is watched, every new photo is
shown large in the main window (spec `tethering`, "Tethered Capture";
spec `image-import`, "Watch Folder"). The photographer often works on the main
screen while a client, an art director, or a second photographer watches on
another screen. Today the second window only follows the photo that is selected
in the Library (spec `ui-framework`, "Multi-Monitor Support"), so showing each
new capture there means selecting it by hand after every shot. A window that
follows the latest capture by itself, full screen on a second screen, is what
tethered workflows in other applications offer.

## What Changes

1. **The second window chooses what it follows** — next to the selected photo
   (today), the second window can follow the latest photo that a tethered
   session or a watched folder imported. The choice belongs to the second
   window and is remembered across restarts.
2. **New captures appear there by themselves** — when a tethered session or a
   watched folder imports a new photo, the second window in this mode shows it
   without anything being selected in the main window. What the main window
   shows on new photos is unchanged and independent of this mode.
3. **The photo is shown as it was imported** — with the edits it received on
   import, which include the develop preset of the session when one was chosen
   (spec `tethering`, "Next-Capture Adjustments"; spec `image-import`, "Import
   Presets"). There is no separate with/without-preset switch in the window:
   the choice of the session decides.
4. **Full screen on another screen** — full screen, the colors of each screen,
   and the independent zoom of the second window (spec `ui-framework`,
   "Multi-Monitor Support"; ADR-035) work unchanged in this mode.

## Out of Scope

- A third window of its own for latest captures; the second window gains a mode
  instead.
- Changing what the main window shows when a new photo arrives.
- A switch in the second window to show the photo with or without its edits.
- Live view of a camera in the second window.
- Following newest photos of sources other than tethered sessions and watched
  folders (manual imports, imports from a camera or memory card).

## Impact

- **Specs:** adds the requirement "Latest Capture in the Second Window" to
  `tethering`, and modifies "Multi-Monitor Support" in `ui-framework`.
- **Code:** `lumenark-app` (`screens/second_window.rs`, `import/watch.rs`,
  `tether.rs`, `screens/settings.rs`) gains the follow choice and lets the
  second window react to the same new-photo updates that today show a photo
  large in the main window. `lumenark-services` should not need a change:
  tethered captures are already imported by a `WatchedFolder` of the session
  folder, and `WatchUpdate.latest` already names the newest photo of both
  sources.
- **Settings:** the choice is stored with the settings of the second window;
  settings of older versions keep working through their default.
- **Localization:** new texts in `en.ftl` and `de.ftl`.
- **Dependencies:** none.
- **Non-destructive guarantee:** unchanged. The window only displays photos and
  never modifies, moves, or deletes an original.
