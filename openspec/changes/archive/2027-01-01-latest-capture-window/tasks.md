# Tasks: Latest Capture in the Second Window

## Specification and review assumptions

- [x] Decide with the user that this is a mode of the existing second window,
  not a third window of its own: the second window already has full screen,
  per-screen colors (ADR-035), and independent zoom
- [x] Decide with the user that the window shows the photo as it was imported:
  the preset of the session is applied on import (`StartingEdits`), so there is
  no with/without-preset switch in the window
- [x] Record that what the main window shows on new photos ("Show new photos"
  of the spec `image-import`) stays unchanged and independent of the second
  window
- [x] Record that the second window in this mode is not held back by the main
  window being busy (dialogs, text input, comparing), because it shows on
  another screen
- [x] Record that no change in `lumenark-services` is expected: tethered
  captures are imported by a `WatchedFolder` of the session folder, and
  `WatchUpdate.latest` already names the newest photo of both sources; if a
  source ever bypasses `WatchedFolder`, it must emit the same new-photo event
- [x] Record that the follow choice is stored with the settings of the second
  window and defaults to the selected photo, so settings of older versions
  keep their behavior
- [x] Record that manual imports, cameras, and memory cards are out of scope:
  only tethered sessions and watched folders feed this mode

Decided while implementing:

- [x] The window opens the photo a second time. The proposal expected to draw it with what the
  window has, but that is the photo of the main window, which has to stay there
- [x] "The main window keeps showing what it showed" contradicted "Show new photos", which shows
  each new photo large in the main window by default. That stays as it is, and the spec says so
- [x] The choice is in the settings of the second window on the page for pens and tablets, not in
  `screens/settings.rs`, which is about colors
- [x] The drawing tools of the second window are off in this mode, because they would change the
  photo of the main window without showing it
- [x] The newest photo is not remembered across restarts, only the choice. Until a photo arrives, the
  window says that it waits

## 1. App: announce new photos independently of the main window

- [x] Factor the "a new photo arrived" step out of `show_new_photo` in
  `crates/lumenark-app/src/import/watch.rs`, before its busy check, so that
  the main window and the second window can react independently
- [x] Keep the main window's behavior exactly as it is (busy check,
  `shows_photos`, loupe in the Library)
- [x] Test that a new photo reaches both consumers, and that a busy main
  window still only holds back the main window. Tried in the running app with a watched
  folder: a title being typed, comparing, and an open dialog. No automated test covers
  the step from `import/watch.rs` to the second window, because none builds the whole app

## 2. App: the follow choice of the second window

- [x] Add the source choice (selected photo / latest capture) to
  `SecondWindow` in `crates/lumenark-app/src/screens/second_window.rs`;
  selection changes of the Library are ignored in the latest-capture mode
- [x] Store the choice with the settings of the second window
  (`screens/second_screen.rs`), defaulting to the selected photo
- [x] Let the user change it in the settings of the second window and in the second window
  itself, next to its full screen button
- [x] Test the persistence, the default for older settings, and the switching
  between both modes

## 3. App: show the latest capture

- [x] Show each new photo of a tethered session or a watched folder in the
  second window when it follows the latest capture, with the edits it received
  on import
- [x] Keep showing the last photo when the session ends or watching stops
- [x] Say so when the followed
  photo cannot be rendered, and follow the next new photo
- [x] Test all of the above, including RAW+JPEG pairs arriving one after the
  other. Tried in full screen on the only screen. A second screen and a real tethered
  session were not available, and are in `docs/release-checklist.md`

## 4. Localization and documents

- [x] Add the new texts to `en.ftl` and `de.ftl`, following
  `docs/translating.md`
- [x] Run `python3 scripts/check_docs.py` and the four checks of AGENTS.md
  once the implementation is complete
