# Proposal: XMP Sidecars

## Summary

Read ratings, labels, flags, keywords, titles, captions, copyright, creators, locations, capture
times, and Lumenark edits from XMP sidecars and from XMP inside of photos when importing. Write
sidecars after changes if the user turns that on, and re-import them on request. Let users choose
which metadata exports contain.

This implements phases A, B, and C of [hybrid-xmp](../2026-12-24-hybrid-xmp/) (ADR-027).

## Why

Users who switch from Lightroom or darktable lose their ratings and keywords. Users who work with
both cannot see in one application what they did in the other.

## Out of scope

- Editing titles, captions, copyright, creators, and locations
- The older IPTC format (IIM). Its fields are written as XMP, which is what IPTC recommends
- Using edits of other applications (rejected in ADR-027)
