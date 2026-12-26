# Tasks: Projects

## Phase 1 (merged)

- [x] Add `is_project: bool` to `Folder` in lumenark-core
- [x] Add migration v6: `is_project` column to folders table
- [x] Update `folders()` query to read `is_project`
- [x] Add `create_project()` to catalog
- [x] Add `create_project()` to services Library
- [x] Add `projects()` helper to services Library
- [x] Split sidebar: Projects section above Folders section
- [x] Add "New project" button in Projects header (Action::CreateProject)
- [x] Render project nodes with distinct styling (★ prefix)
- [x] Add root-level filter to ui_nodes for project/folder separation
- [x] Tests: create project, list projects, project hierarchy, persistence
- [x] Update roadmap

## Phase 2 (merged in PR #97)

- [x] Prevent moving projects under other folders: `ProjectNesting` error in catalog, `is_project()` check in `move_folder`, `projects` HashSet in `NodeTree` for O(1) `accepts()` lookup
- [x] Add migration v7: `project_settings` table (folder_id PK, default_develop_preset, export_preset, watermark)
- [x] Add `ProjectSettings` struct in lumenark-core (serde, all fields Optional)
- [x] Add `project_settings()` / `set_project_settings()` to catalog (upsert via ON CONFLICT)
- [x] Add `project_settings()` / `set_project_settings()` to services Library
- [x] Add `Action::ProjectSettings` + "Project settings…" context menu item for project folders
- [x] Add `project_settings_dialog` state to LibraryView + `start_editing_project_settings()` on LumenarkApp
- [x] Add `ui_project_settings_dialog()` egui Window with Save/Cancel
- [x] Tests: `test_projects_stay_at_the_top_level` (catalog), `test_project_cannot_nest` (sidebar), `test_project_settings_round_trip` (catalog)
- [x] Update roadmap

## Phase 3 (this PR)

- [x] Add `project_for_place()` + `project_settings_for_place()` to services Library (walk up folder tree from selected place)
- [x] Apply default develop preset on photo open (`apply_project_develop_preset` in finish_loading): only when the photo has no edits yet, the place is inside a project, and the preset name exists in the preset store
- [x] Preselect project export preset in mass export dialog (`MassExportDialog::open` takes optional preset name)
- [x] Fix Phase 2 dialog bug: editable state now persists between frames (`ProjectSettingsDialog` struct with String fields instead of per-frame clones)
- [x] Project settings dialog uses dropdowns for develop presets (from preset store) and export presets (built-in and own), not free text
- [x] Add `current_project_settings()` helper on LumenarkApp
- [x] Tests: `test_project_for_place` (services)
- [x] Update spec delta, tasks, roadmap

## Deferred (Phase 4+)

- [x] ~~Watermark rendering on export~~ — implemented in the `text-watermark` change (text watermarks, bundled Roboto font)
- [ ] Project-scoped filter facets (no dynamic facets exist in the filter bar yet; when added they must scope to the selected project)
- [ ] Project templates

## Archived

What is still missing is listed under the known gaps in [`docs/roadmap.md`](../../../../docs/roadmap.md). Checks by hand are in [`docs/release-checklist.md`](../../../../docs/release-checklist.md).
