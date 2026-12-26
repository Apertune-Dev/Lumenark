# ADR-017: mtp-rs for Import by USB

**Status:** Accepted
**Date:** 2026-12

## Context
Many cameras and all newer phones do not appear as a drive. They send files with PTP or
MTP. libgphoto2 was planned for this, but it is a C library under the LGPL that is hard
to build and ship for Windows.

## Decision
Use `mtp-rs` (MIT OR Apache-2.0, pure Rust) to import photos. Only `usb_camera.rs` in
`lumenark-services` knows it. Tethered capture is not decided here (see ADR-030), since it needs commands of
each manufacturer.

A photo is downloaded to a temporary folder next to its destination and then
imported like any other file. If photos are to be removed from the camera, each one
is read a second time and compared before it is deleted.

## Rationale
- **All platforms:** Uses the USB interface of the system, and WPD on Windows
- **Testable:** It can simulate a camera, so imports are tested without hardware

## Alternatives Considered
- **`gphoto2` (libgphoto2):** Rejected for importing, LGPL and a C library
- **Trust the transfer and delete without reading again:** Rejected. It is faster, but a
  damaged photo could not be recovered

## Consequences
- On macOS, the system claims cameras for itself. The import then reports that another
  program uses the camera
- On Linux, users need permission for USB cameras. Most desktop systems give it
- Finding duplicates needs the content, so photos are downloaded again to compare them
