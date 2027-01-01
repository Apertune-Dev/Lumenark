# Tasks: Info Panel Location

## 1. Metadata

- [x] A position type `{ latitude: f64, longitude: f64 }` in degrees exists in `lumenark-core`; `Shot` gains `position: Option<Position>`
- [x] `Metadata::shot()` parses `GPSLatitude`/`GPSLongitude` (degrees/minutes/seconds rationals) and `GPSLatitudeRef`/`GPSLongitudeRef` (hemisphere signs) from the GPS IFD
- [x] Tests: EXIF with GPS tags yields the expected signed coordinates; missing or damaged tags yield `None`; southern/western hemispheres flip the sign

## 2. Offline place names

- [x] Choose the offline geocoding crate/dataset; check its license and the dataset license against the Apache-2.0 policy; update `docs/dependencies.md` (crate + dataset attribution if required)
  - Chose `reverse_geocoder` 4.1.1 (MIT OR Apache-2.0); bundled GeoNames dataset is CC-BY-4.0, credited in `docs/dependencies.md`. NOTICE regeneration happens in CI (needs `cargo-about`).
- [x] A place-name lookup function resolves a position to a city/region-level name locally, with no network requests
  - `place_name()` in `lumenark-services/src/places.rs`, lazily initialized via `OnceLock`.
- [x] Attribution for the dataset: an entry in the About dialog (added by the `about-dialog` change), and a README next to any bundled data file following the `assets/lensfun/README.md` precedent, with the license text alongside
  - The About dialog already exists with a credits system (`credits.rs`). Added "GeoNames place names" (CC BY 4.0) entry there. The dataset is bundled inside the `reverse_geocoder` crate, so no separate README is needed.
- [x] Tests: known coordinates yield the expected name; a position far from any city yields a sensible fallback

## 3. Map widget

- [x] Add `walkers` (version compatible with egui 0.38) and the HTTP client it needs; update `docs/dependencies.md` with licenses
  - Added `walkers` 0.68.0 (MIT, uses egui 0.38). It brings its own `reqwest` 0.13 and `http-cache-reqwest` for disk caching.
- [x] OSM tiles are fetched with an identifying User-Agent and cached on disk in the platform cache directory
  - User-Agent: `Lumenark/<version>`. Cache: `cache_dir()/map-tiles` via `app_folders()`.
- [x] The photo info embeds the map centered on the photo's position with a marker, pan/zoom, and a visible "© OpenStreetMap contributors" credit in a corner of the map
  - `MapPanel` in `lumenark-app/src/develop/map_panel.rs`. Marker via `Plugin`, attribution as a hyperlink in a corner of the map. Fixed height 200px, initial zoom 12.

## 4. Photo info

- [x] Photos with GPS data show a "Location" row (coordinates + place name) after "Shutter" and the map below the grid; photos without GPS data are unchanged
  - Location row shows `60.1699° N, 24.9384° E — Helsinki, FI` format. Map appears below the grid only when GPS data exists.
- [x] A switch in **Settings > General** turns the map off. Nothing is requested then, and settings profiles do not change it
- [x] Manual check on a real photo with GPS data: coordinates, place name, map, marker, and attribution are correct; cached tiles work offline
  - The project owner saw the map with pictures of the area for a photo with a location, in 1.0.0-alpha5 on Fedora 45.
  - The rest was tried in the running app on Linux (Wayland, Mutter, software renderer) with JPEG files that got their GPS
    tags from ExifTool, and a stand-in for the tile server on the same computer: coordinates and place names in the north
    east and the south east, the marker, the credit, a photo without a location, expired tiles after a restart without a
    network, and no request while the map is turned off, also after a restart.
  - Not tried: Windows and macOS. They are in `docs/release-checklist.md`.
- [x] Problem reports hide the area in the addresses of map tiles, which the log has if the server cannot be reached. Test: a report with such lines, about the current session and about one that crashed
- [x] The About dialog names OpenStreetMap and its license, which the requirement "About Dialog" asks for and which was missing
- [x] Test: tiles that were seen stay without a network, also after they expired, and the server is told that Lumenark asks

## 5. Review

- [x] `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --all-targets`
- [x] `docs/roadmap.md` status updated
