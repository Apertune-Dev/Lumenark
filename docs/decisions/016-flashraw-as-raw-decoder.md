# ADR-016: flashraw as RAW Decoder

**Status:** Accepted
**Date:** 2026-12
**Supersedes:** ADR-008

## Context
ADR-008 chose `rawloader`, because it was thought to be under MIT/Apache-2.0. It is
under LGPL-2.1, like its successor `rawler`. ADR-007 allows LGPL libraries only if they
are linked dynamically, which is not practical for Rust crates.

## Decision
Use `flashraw` (MIT OR Apache-2.0, pure Rust). Only `raw.rs` in `lumenark-image` knows
it, so it can be replaced.

## Rationale
- **License:** Fits ADR-007 without exceptions
- **Cameras:** Supports all formats required for import, also CR3
- **Complete:** Develops the photo as well, with white balance and camera colors
- **No C++:** Builds on all platforms without other tools

## Alternatives Considered
- **`rawloader`, `rawler`, `quickraw`, LibRaw, `libopenraw`:** Rejected for now, LGPL
- **`rawshift-image`:** Not chosen, MPL-2.0
- **`zenraw`:** Rejected, AGPL or commercial
- **Only the preview in the RAW file:** Rejected, it is a finished JPEG

## Consequences
- The crate is young and has one author. A failure in it is reported as a damaged file and
  does not close the application. Updates must be checked with real photos
  (`LUMENARK_RAW_FILES`, see `raw.rs`)
- Its results are cut off at white. ADR-018 describes how highlights are kept
  until the pipeline has more bits
- An update of `flashraw` can change how a photo looks
