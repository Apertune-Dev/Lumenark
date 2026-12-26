# ADR-041: Videos Are in the Library, but Other Programs Play Them

**Status:** Accepted
**Date:** 2026-12

## Context
Cameras and phones store videos next to photos. Users who empty a memory card want to have both in one place.

## Decision
1. **A video is an entry of the catalog like a photo,** with the format `video`. Ratings, labels, keywords,
   folders, sidecars, and the trash work the same
2. **The app does not decode videos.** Opening one starts the default program of the system, with the crate
   `open`. Only files with the extension of a video are opened this way, because the system would run others
3. Everything about the look of photos leaves videos out: Develop, the loupe, comparing, exports, and AI
4. `lumenark-image` reads the size, time, and location of MP4 and MOV files. Other formats have none
5. Videos of a folder are compared with the library by name, size, and time, like photos on a USB camera.
   The import itself still compares the content

## Alternatives Considered
- **A player in the app:** Needs decoders for H.264 and HEVC, which are patented (ADR-040), sound, and
  much work, while each system has a good player
- **Copying videos without adding them to the library:** They could not be found again there

## Consequences
- Versions before this one cannot read a catalog that contains videos
- Videos have no picture in the library, only a sign for playing
