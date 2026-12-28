# Proposal: Merge Photos to HDR and Panoramas

## Why
Photographers take several photos with different exposures when a scene has more contrast than the sensor can record, and
several photos side by side when a scene is wider than the lens. Lightroom and ON1 merge both. Lumenark users need another
application for that, which usually gives back a finished picture instead of something that can be edited like a RAW photo.

## What Changes
- **HDR:** two to nine RAW photos of the same scene with different exposures become one photo with the light of all of them.
  Photos taken by hand are aligned, and things that moved do not appear twice
- **Panorama:** overlapping photos become one wide photo
- The result is a new DNG file next to the originals with the light of the scene. It is edited like a RAW photo, with
  the same white balance, camera profiles, and highlights. The originals never change

## Parts
1. HDR, with the DNG file and the alignment that both need
2. Panorama

## Impact
- **Specs:** `develop` (merging), `library` (the action, and where the result appears)
- **Decision:** ADR-058 for the file format
- **Code:** `lumenark-image` (`merge/`), `lumenark-services` (`develop/photo_merge.rs`), `lumenark-app` (`library/merge_window.rs`)
- **Dependencies:** none. `flate2` and `flashraw` are there already
- **Catalog and edit graph:** no change
