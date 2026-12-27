# Proposal: Own Folders for Development Builds

## Why

Development builds used the same catalog and settings as an installed Lumenark. If a development build updated the format of
the catalog, the installed version could not open it any more.

## What Changes

- Builds without optimizations keep their catalog, settings, presets, cache, and API keys under the name `lumenark-dev`
- Their window title is "Lumenark (development)"
- They start without photos, and do not copy a catalog from before the app was renamed
- The specification names the folders that are really used on Windows and macOS

## Impact

- `lumenark-services`, `lumenark-app`, and `lumenark-mcp`. Nothing changes for releases
- Developers who used a development build find their photos with a release build, or can copy the folders
- `directories`, which the app already uses, is now also used by `lumenark-services`
