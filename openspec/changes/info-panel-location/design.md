# Design: Info Panel Location

## How other open-source applications do it

| Application | Map | Place names | Privacy property |
|---|---|---|---|
| digiKam | Marble widget, OSM tiles | Online (Nominatim), results become XMP tags | Exact coordinates sent to a third party |
| darktable | Map view, OSM tiles fetched and cached | None (coordinates only, in XMP + database) | Tile requests only |
| Immich | Map view | **Offline**, embedded dataset resolved locally | No external calls for names |
| PhotoPrism | OSM tiles (cloud) | Online OSM API | Fuzzy/approximated coordinates sent |

This change follows the Immich model for place names (offline resolution)
and the darktable model for the map (OSM tiles with a local cache).

## Parsing the position

- `Metadata` in `lumenark-image` already keeps the raw EXIF blob,
  including the GPS tags; `Metadata::shot()` parses the shot data out of
  it. The GPS tags are parsed the same way, from the GPS IFD:
  `GPSLatitude`/`GPSLongitude` (rationals: degrees, minutes, seconds)
  and `GPSLatitudeRef`/`GPSLongitudeRef` (`N`/`S`, `E`/`W`, which decide
  the sign).
- The result is a position type `{ latitude: f64, longitude: f64 }`
  in degrees (positive = north/east). It lives in `lumenark-core` as a
  domain type without I/O, so the catalog can store it later if a future
  change needs that (the library spec mentions GPS coordinates in catalog
  metadata). `Shot` gains `position: Option<Position>`.
- Missing or damaged GPS tags yield `None`, like the other optional shot
  values; the Info tab omits the row, per the existing pattern.

## Offline place names

- Resolution happens locally against a dataset bundled with the
  application or shipped as a crate dependency. Candidate: the
  `reverse-geocoder` crate (offline, city-level names). The exact crate
  is chosen during implementation; the spec deliberately does not name
  one.
- License check required before adding: the project license is
  Apache-2.0 and `docs/dependencies.md` must be updated. Dataset
  licenses need attention too (GeoNames-derived data is typically
  CC-BY, which requires attribution — plan an attribution note if the
  chosen dataset needs one).
- Precision expectation: city/region-level names ("Helsinki, Finland"),
  not street addresses. This is the accepted trade-off of the offline
  approach (Immich has the same precision).
- The dataset is loaded lazily on first use and kept in memory; a lookup
  is a local nearest-city search and needs no caching layer initially.

## Map widget

- `walkers` (v0.68, compatible with the egui 0.38 this project uses) is
  the slippy-map widget for egui. `HttpTiles` with the OpenStreetMap
  source fetches tiles over HTTP and caches them; `MapMemory` keeps
  pan/zoom state between frames.
- New dependencies: `walkers` plus the HTTP client it needs for tiles
  (the project has no HTTP client yet). Both must be added to
  `docs/dependencies.md` with license notes.
- Tile cache: on disk, in the platform cache directory (the
  `directories` crate is already a dependency), so tiles survive restarts
  and previously viewed areas work offline.
- Attribution: a visible "© OpenStreetMap contributors" label in the
  Info tab next to the map, as the OSM tile usage policy requires.
  The HTTP client must send an identifying User-Agent (OSM policy).
- The map is centered on the photo's position with a marker; the user
  can pan and zoom. Map state is per-panel UI state, not saved.

## Privacy notes

- Place names: resolved locally; no coordinates leave the machine.
- Map tiles: requests to the OSM tile servers reveal the viewed area at
  tile granularity (at high zoom, a tile covers a small area). This is
  inherent to using public tile servers, is mitigated by the disk cache,
  and is the same property darktable has. No exact coordinates are
  transmitted for place names.
- A future change could make tile downloading opt-in or support offline
  tile bundles; not in scope here.

## UI layout

The Info tab keeps its existing two-column grid (file, camera, shot
data). When the photo has a position, a "Location" row is added after
"Shutter" showing the coordinates (e.g. `60.1699° N, 24.9384° E`) and
the place name, and the map is embedded below the grid at a fixed height
(about 200 px). Photos without GPS data look exactly as they do today.

## Attribution

Three layers, answering where each obligation is discharged:

1. **Map tiles (OSM tile usage policy).** Interactive maps must carry
   "© OpenStreetMap contributors" visibly on the map itself, without
   requiring interaction. The Info tab renders the credit in a corner of
   the embedded map whenever the map is shown. The HTTP client sends an
   identifying User-Agent, as the policy also requires.
2. **Place-name dataset (CC BY 4.0 if GeoNames-derived, ODbL if
   OSM-derived; decided with the crate choice).** A credit line in the
   Info tab next to the place name, e.g. "Place data © GeoNames,
   CC BY 4.0" with a link — GeoNames explicitly accepts a credit line
   accessible within one click. Repo level, following the
   `assets/lensfun/README.md` precedent for the CC BY-SA lens database:
   a README next to any bundled data file (license, credit, changes,
   version) with the license text alongside, plus an entry in
   `docs/dependencies.md`.
3. **Crates (MIT/Apache-2.0/BSD).** License texts in distributions,
   as ADR-007 already requires; registered in `docs/dependencies.md`.

The app has no About or credits dialog today. The agreed direction is to
address credits centrally in the UI in a future change — for example an
About dialog that lists all bundled data and their licenses. It would
also give the lensfun database an in-app credit, which currently exists
only in the repo (tracked in the known-gaps table of `docs/roadmap.md`).
Until then, this change keeps the credit lines in the Info tab. The OSM
credit stays on the map regardless, because the tile policy requires it
there; a future change that centralizes credits would modify the "Data
source credits" scenario of the Info Panel Location requirement.

## Testing

- Parsing: EXIF with GPS tags yields the expected signed coordinates;
  missing tags yield `None`; southern/western hemispheres flip the sign.
  Test EXIF is constructed the way the existing `Metadata` tests do.
- Place names: a lookup for known coordinates returns the expected city;
  a lookup in the ocean returns a sensible fallback (nearest city or
  none).
- Map: manual verification with a real GPS photo (tiles load, marker is
  centered, attribution visible, cached tiles work offline). Automated
  GUI testing of the map is out of scope, like other widgets.
