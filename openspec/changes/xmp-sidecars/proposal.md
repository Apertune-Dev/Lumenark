# Proposal: XMP Sidecars

## Summary

Read ratings, labels, flags, keywords, and Lumenark edits from XMP sidecars when importing, write
them after changes if the user turns that on, and re-import them on request.

This implements phase C and the sidecar part of phase A of [hybrid-xmp](../hybrid-xmp/) (ADR-027).

## Why

Users who switch from Lightroom or darktable lose their ratings and keywords. Users who work with
both cannot see in one application what they did in the other.

## Out of scope

- XMP inside of photos and exports (phase B, and the rest of phase A)
- Caption, copyright, creator, and location. The catalog has no fields for them yet
- Using edits of other applications (rejected in ADR-027)
