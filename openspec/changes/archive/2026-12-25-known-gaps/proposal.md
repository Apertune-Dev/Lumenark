# Proposal: Known Gaps after Milestone 8

## Why
The library could only be filled with JPEG and PNG files from drives. Photos could not be
removed, and there were few ways to find them again.

## What Changes
- Photos can be removed from the library with a catalog-only action. Their files
  stay on disk; a separate change defines the explicit OS trash action
- Virtual folders can be moved into others
- Keywords in a tree
- Smart folders, created from the filter
- RAW files can be opened, imported, and exported to JPEG and PNG
- Import from cameras and phones that are connected by USB

## Decisions
- ADR-016 replaces ADR-008: `flashraw` instead of `rawloader`, which is under the LGPL
- ADR-017: `mtp-rs` instead of libgphoto2 for importing

## Not in this change
Editing with more than 8 bits per channel, thumbnails of photos on a camera,
projects, loupe and compare views, and keywords in exported files.
