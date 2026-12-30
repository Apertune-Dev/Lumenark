# Design: Latest Capture in the Second Window

## Where new photos are announced

Both sources already reach the app through one path:

- Tethering only saves captures into the folder of the session; a
  `WatchedFolder` imports them (module comment of
  `lumenark-services/src/tethering.rs`). Watch-folder mode uses `WatchedFolder`
  directly (`lumenark-services/src/import/watched_folder.rs`).
- Every import of a new photo produces a `WatchUpdate` whose `latest` field
  names the newest photo (`Option<ImageId>`), after RAW+JPEG pairing.
- The app handles these updates in `show_watch_update` and `show_new_photo`
  (`crates/lumenark-app/src/import/watch.rs`). Today `show_new_photo` shows the
  photo large in the main window, but only when the main window is not busy
  (other module, comparing, choosing files, text input, pointer down, modal
  layer) and `WatchSettings.shows_photos` is on.

The second window therefore needs no new service channel. The design factors
the "a new photo arrived" step out of `show_new_photo`, before its busy check,
so that two independent consumers react to it:

1. the main window, exactly as today (busy check and `shows_photos` unchanged);
2. the second window, when it follows the latest capture (no busy check: a
   dialog or a text being edited in the main window must not hold back the
   photo on the other screen).

If a source ever bypasses `WatchedFolder`, the same event has to be emitted
there; this is noted in `tasks.md` rather than built now.

## The follow choice in the second window

`SecondWindow` (`crates/lumenark-app/src/screens/second_window.rs`) today has
`follows: Option<ImageId>` — the photo that is opened only here because it is
selected in the Library — and `stop_following()`. It gains a choice of source:

```rust
pub enum SecondWindowSource {
    /// The photo selected in the Library (today's behavior).
    Selection,
    /// The latest photo imported by a tethered session or a watched folder.
    LatestCapture,
}
```

- The choice is stored next to `SecondScreen` in the settings
  (`crates/lumenark-app/src/screens/second_screen.rs`), with
  `#[serde(default)]` so that settings of older versions mean `Selection`.
- The user changes it where the second window is configured today
  (`crates/lumenark-app/src/screens/settings.rs`) and in the second window
  itself, next to its full screen button.
- In `LatestCapture` mode the window ignores selection changes of the Library;
  `follows`/`tried` are only used in `Selection` mode. Switching back to
  `Selection` shows the currently selected photo.
- In `LatestCapture` mode the window keeps the last photo when the session
  ends or watching stops, until the user switches the source or closes the
  window.

## Showing the photo as it was imported

- The photo is already in the catalog with its starting edits
  (`StartingEdits`: none, same as previous, or a develop preset) applied on
  import. The second window renders through the same path as today
  (`ImageCanvas`, `PreviewTexture`), so the preset of the session is visible
  without a new rendering mode and without a with/without switch.
- Rendering with edits can take longer than a bare preview. The window shows
  the photo through the same preview and refinement steps as the main window
  loupe does today; no quality of its own is invented.
- `WatchUpdate.latest` names the photo after pairing, so a RAW+JPEG shot
  appears once, like in the main window.
- A photo that cannot be rendered (missing file, unsupported codec) gets the
  same error state the window has today for a selected photo, and the window
  follows the next new photo.

## Unchanged behavior around the window

- Full screen, the ICC profile of each screen (ADR-035), HDR, independent
  zoom/pan, and shortcuts of the second window apply to the followed photo
  like to a selected one; the spec `ui-framework` keeps its scenarios for
  them.
- The main window keeps its own reaction to new photos ("Show new photos" of
  the spec `image-import`); the two are independent in both directions.
- The window only displays. It never modifies, moves, or deletes an original.

## Localization

New texts (the choice, its two options, the error when a followed photo cannot
be shown) go into `crates/lumenark-app/src/locales/en.ftl` and `de.ftl`,
following `docs/translating.md`.
