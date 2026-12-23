# Tasks: Info Panel Location

## 1. Metadata

- [ ] A position type `{ latitude: f64, longitude: f64 }` in degrees exists in `lumenark-core`; `Shot` gains `position: Option<Position>`
- [ ] `Metadata::shot()` parses `GPSLatitude`/`GPSLongitude` (degrees/minutes/seconds rationals) and `GPSLatitudeRef`/`GPSLongitudeRef` (hemisphere signs) from the GPS IFD
- [ ] Tests: EXIF with GPS tags yields the expected signed coordinates; missing or damaged tags yield `None`; southern/western hemispheres flip the sign

## 2. Offline place names

- [ ] Choose the offline geocoding crate/dataset; check its license and the dataset license against the Apache-2.0 policy; update `docs/dependencies.md` (crate + dataset attribution if required)
- [ ] A place-name lookup function resolves a position to a city/region-level name locally, with no network requests
- [ ] Attribution for the dataset: a credit line in the Info tab next to the place name (naming the source and license, with a link), and a README next to any bundled data file following the `assets/lensfun/README.md` precedent, with the license text alongside
- [ ] Tests: known coordinates yield the expected name; a position far from any city yields a sensible fallback

## 3. Map widget

- [ ] Add `walkers` (version compatible with egui 0.38) and the HTTP client it needs; update `docs/dependencies.md` with licenses
- [ ] OSM tiles are fetched with an identifying User-Agent and cached on disk in the platform cache directory
- [ ] The Info tab embeds the map centered on the photo's position with a marker, pan/zoom, and a visible "© OpenStreetMap contributors" credit in a corner of the map

## 4. Info tab

- [ ] Photos with GPS data show a "Location" row (coordinates + place name) after "Shutter" and the map below the grid; photos without GPS data are unchanged
- [ ] Manual check on a real photo with GPS data: coordinates, place name, map, marker, and attribution are correct; cached tiles work offline

## 5. Review

- [ ] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
- [ ] `docs/roadmap.md` status updated
