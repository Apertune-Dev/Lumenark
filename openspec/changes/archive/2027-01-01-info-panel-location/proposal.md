# Proposal: Info Panel Location

## Why

Many photos carry GPS coordinates in their EXIF metadata. The metadata
pipeline already preserves the GPS tags (they are copied to exports), but
nothing parses or displays them: the photo info of the Develop module shows
no location at all. Photographers expect to see where a photo was taken —
the coordinates, the name of the place, and a map — when they check a photo.

The contents of the Info panel are specified in the `ui-framework` spec
("Info Panel Shot Data" covers camera, lens, ISO, and shutter speed).
This change adds a separate requirement for location data.

## What Changes

1. **Metadata** — the GPS tags (`GPSLatitude`, `GPSLongitude`, and their
   hemisphere references) are parsed from the EXIF data into a position,
   like the ISO and shutter speed are parsed today.
2. **Place name** — the photo info shows the name of the place the photo was
   taken. The name is resolved **offline**, from data bundled with the
   application: the coordinates of a photo are never sent to an external
   service to resolve a place name (the approach Immich moved to for
   privacy; digiKam and PhotoPrism send coordinates to online services).
3. **Map** — the photo info shows an interactive map centered on the
   location, using OpenStreetMap tiles with the required attribution.
   Tiles are fetched over the network and cached locally, so previously
   viewed areas keep working offline.
4. **App** — the photo info gains a location row (coordinates and place
   name) and the map below the existing rows, only for photos whose
   metadata contains GPS coordinates.

Display only: this change does not add editing of location data (dragging
a marker, writing GPS tags back). That is a possible later change.

## Impact

- **Specs:** adds one requirement ("Info Panel Location") to the
  `ui-framework` spec. It extends the photo info that "Info Panel Shot Data"
  specifies, but does not modify that requirement.
- **Catalog:** no schema change; the position is read from the file
  metadata at open time, like the shot data, and not stored.
- **Exports:** unchanged; the EXIF written to exports already carries the
  original GPS tags.
- **Dependencies:** new. The map widget (`walkers`, with an HTTP client
  for tiles) and an offline geocoding dataset are new dependencies;
  `docs/dependencies.md` must be updated and their licenses checked
  against the Apache-2.0 policy. See `design.md`.
- **Privacy:** place names are resolved locally. Map tile requests go to
  the OpenStreetMap tile servers and inherently reveal the viewed area at
  tile granularity; this is documented in `design.md` and mitigated by
  tile caching. The map can be turned off in the settings. No exact coordinates are transmitted for place names.
- **Network:** the map needs network access for tiles it has not cached
  yet; everything else (coordinates, place names) works offline.
- **Attribution:** the OpenStreetMap credit on the map itself (per the
  OSM tile policy) and the place-name data credit in the About dialog
  (see the `about-dialog` change), plus repo-level documentation
  following the `assets/lensfun/README.md` precedent. See the
  "Attribution" section of `design.md`.
- **Problem reports:** the log has the addresses of tiles that could not be loaded, and so the area of a photo. Reports hide it
