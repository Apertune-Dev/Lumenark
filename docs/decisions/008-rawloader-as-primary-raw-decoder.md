# ADR-008: rawloader as Primary RAW Decoder

**Status:** Superseded by ADR-016
**Date:** 2025-01 (spec phase)

## Context
Need to decode RAW files from many camera manufacturers. Preference for
pure-Rust solutions.

## Decision
Use `rawloader` (pure Rust) as the primary RAW decoder, with LibRaw bindings
(`rawlib`/`rsraw`) as fallback for unsupported cameras.

## Rationale:
- **Pure Rust:** No C dependencies for the common case
- **Active:** Maintained by the darktable-rs community
- **Broad support:** Covers major camera manufacturers
- **License:** MIT/Apache-2.0 (compatible)
- **Fallback:** LibRaw (LGPL, dynamic linking) for edge cases

## Alternatives Considered:
- **LibRaw only:** Rejected — C++ dependency, LGPL license complexity
- **libopenraw:** Considered — less mature Rust integration
- **dcraw:** Rejected — unmaintained

## Consequences:
- Need to test RAW decoding across many camera models
- LibRaw fallback adds a C dependency for some cameras
- RAW decoding errors need graceful handling
