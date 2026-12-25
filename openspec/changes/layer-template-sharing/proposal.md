# Layer Template Sharing

## Summary

Let users export one or all saved layer templates to a versioned `.lumtemplate` file and import that file on another computer.

## Why

Layer templates already recreate layer stacks and masks on other photos, but they exist only in the local preset store and backups. Sharing them as files lets photographers exchange reusable retouching stacks without sharing a catalog or original photos.

## What Changes

- Add **Export…** for one template and **Export all…** for the complete collection.
- Add **Import…**, available even when no templates are saved yet.
- Use one versioned JSON envelope for single and multiple templates.
- Validate the complete import before changing the local store.
- Automatically rename conflicts instead of replacing existing templates.
- Preserve existing mask reprojection and ⚠ review markers when imported templates are applied.

## Decisions

- Use `.lumtemplate` with format `lumenark-layer-templates`, outer version 1, and a `templates` array.
- Keep the exchange envelope independent from the internal preset-store and backup formats.
- Use the existing edit-graph codec for inner version upgrades and rejection of unsupported versions.
- Resolve existing and within-file name conflicts as `Name 2`, `Name 3`, and so on.
- Bound input and expanded mask data, and write exports through a temporary file so a failed export does not leave a partial destination.

## Out of Scope

- Built-in templates or choosing templates during photo import.
- Changing how templates are applied, how masks are reprojected, or how subjects are found again.
- Changing the internal `layer-templates.json` store or backup format.
- Executing plugin or AI models during template import.
