# Design: Tethering

## Crates

`lumenark-tether` loads libgphoto2 when it is needed (ADR-030). It has all `unsafe` code, and offers
the trait `TetherCamera`. `tethering.rs` in `lumenark-services` uses this trait, so tests can simulate
cameras. The app only draws the panel. On Windows, `no_tether.rs` replaces its module.

## Sessions

A session has a folder. Photos are written to a hidden file in it, and get their name when they are
complete. A `WatchedFolder` imports them, which has the import, pairs, presets, and new tries after
errors already. It does not wait for these files to stop growing, and it is told about each one.

- Photos on a memory card keep their name. If another camera used the name, a number is added.
- Photos that are only in the memory of the camera have no real name. They get the name of the session
  and the number of the shot.
- The RAW and the JPEG file of a shot get the same name.
- Starting a session with the name of an old one continues it.

## Cameras

Each camera has a thread, because libgphoto2 waits for the camera. It takes commands from the app,
then a picture of live view, then the next event of the camera. Photos taken with the button of the
camera arrive in the same way as others.

Settings are read after they changed, but not while a photo is being taken. If the camera refuses a
value, the app shows the old one again.

A download is tried three times, because the photo may exist nowhere else. When a session, a
connection, or the app ends, photos that are being taken are still saved and imported. The app waits
up to 15 seconds for them.

Another thread looks for cameras every 1.5 seconds while a session is open. A camera that is missing
twice in a row counts as disconnected, because not every camera reports this.

## Tests

libgphoto2 can be built with a virtual camera (`-Diolibs=vusb`). With it, one test runs a whole session,
and another one the functions of the crate. They run if `VCAMERADIR` is set. CI only checks that the
library of Ubuntu has all functions.
