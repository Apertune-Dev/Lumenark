# Design: Info Panel Shot Data

## Metadata (lumenark-image)

`Shot` in `lens/mod.rs` gains two fields, extracted in `Metadata::shot()` with
the same `number()` helper that reads the aperture and focal length:

- `iso: Option<f32>` — EXIF `ISOSpeedRatings` (0x8827, also named
  `PhotographicSensitivity` in EXIF 2.3). Cameras write it as an integer; the
  helper also accepts a rational, for the rare camera that does.
- `shutter_speed: Option<f32>` — EXIF `ExposureTime` (0x829A), a rational in
  seconds.

Both are `None` when the tag is absent or zero, like the other `Shot` fields,
so photos without the data behave as today. RAW files go through the same
EXIF path as JPEGs; whether a given camera writes the tags into its RAW is the
camera's choice, and the panel simply omits missing rows.

## App (lumenark-app)

`ui_info` in `develop_tabs.rs` adds two rows after "Aperture", using the same
optional-row pattern as the existing rows (a `None` value skips the row):

- **ISO** — the value rounded to an integer, shown as `ISO 400`.
- **Shutter** — seconds below 1 are shown as the reciprocal cameras use,
  `1/250 s` (rounded to the nearest integer); 1 s and above are shown as
  `2 s` or `2.5 s`. The formatting lives in a small helper with unit tests.

Example panel after the change: File, Format, Size, Taken, Camera, Lens,
Focal length, Aperture, ISO, Shutter.

## Open questions

None. The formatting follows what cameras and Lightroom show.
