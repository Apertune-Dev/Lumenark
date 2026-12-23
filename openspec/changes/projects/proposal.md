# Proposal: Projects (Phase 1 — Basic Projects)

## Why

The library spec defines Projects (openspec/specs/library/spec.md:257) as
top-level virtual folders with their own settings, for a body of work like a
client engagement or personal series. They are listed as a known gap in the
roadmap. This change implements Phase 1: projects as top-level folders with
sidebar presence and CRUD operations. Project settings (develop preset,
export preset, watermark) are Phase 2.

## What Changes (Phase 1)

- **`is_project` flag** on folders — projects are top-level folders marked
  as projects (catalog migration v6)
- **Projects section** in the sidebar, above the Folders section
- **Create/rename/delete** projects via the sidebar
- **Project-scoped view** — clicking a project shows photos in it and its
  subfolders (already works via the existing folder hierarchy)
- Projects can contain regular folders and smart folders (existing hierarchy)

## Decisions

- Projects are folders with `is_project = true` and `parent_id = NULL`
  (top-level). This reuses the entire folder infrastructure.
- The sidebar shows a "Projects" section above "Folders"
- Project settings (presets, watermark) are deferred to Phase 2
- No changes to the photo-to-folder assignment model — photos can be in
  multiple projects (same as folders)

## Not in this change (Phase 2+)

- Project settings: default develop preset, export preset, watermark
- Project-scoped filter facets
- Project templates
- Project export (export entire project)
