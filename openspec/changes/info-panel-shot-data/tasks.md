# Tasks: Info Panel Shot Data

## 1. Metadata

- [x] `Shot` gains `iso` and `shutter_speed`, extracted from `ISOSpeedRatings`/`PhotographicSensitivity` and `ExposureTime` in `Metadata::shot()`
- [x] Tests: a photo whose EXIF contains the tags yields the values; absent or zero tags yield `None`

## 2. App

- [x] The Info tab shows an ISO row (`ISO 400`) and a shutter row (`1/250 s`, `2 s`) after the aperture; missing values omit the row
- [x] Tests: the shutter formatting helper (reciprocal below 1 s, plain seconds at and above 1 s)

## 3. Review

- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
- [x] Manual check on a real photo with known EXIF: the Info tab shows the ISO and shutter speed the camera recorded (verified with CR3 files)
