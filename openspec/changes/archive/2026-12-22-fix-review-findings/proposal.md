# Proposal: Fix Review Findings

**Status: implemented, needs checking by hand (see [tasks](tasks.md))**

## Why

A review of `main` found bugs that can destroy photos, layer functions that do
not work, and claims in the roadmap that do not match the code. This change
fixes them. It adds no features beyond what the specs and milestones 3 to 6
already promise.

## What Changes

One commit per part:

1. **Fix first** — problems that lose data or block a release:
   - Windows did not compile.
   - Exports could overwrite an original through a hard link or linked folder,
     and a failed export destroyed the file that was there before.
   - "Skip" overwrote the existing file.
   - Photos stored sideways by the camera were shown sideways.
   - The release configuration was invalid, and the release workflow would have
     published a release without programs.
2. **Layers** — functions of milestones 4 to 6 that did not work.
3. **Reliability** — crashing tests, blocked windows, lost edits and settings.
4. **Roadmap** — statuses and claims that did not match the code.

## Impact

- **New dependency:** `same-file` (Unlicense OR MIT), see
  [`dependencies.md`](../../../../docs/dependencies.md).
- **Existing catalogs:** a sideways photo that was edited before is now upright.
  Masks on such a photo stay at the same relative position, so they cover
  another part of it and must be placed again.
- **Releases:** the MSI installer is dropped. It was never set up, and cannot be
  built for ARM Windows by `dist`. Windows gets a zip file and a PowerShell
  installer. Publishing to a Homebrew tap is dropped as well, since no job did
  it. The formula is still attached to releases.
