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

## Phase 2 (this PR)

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

## Deferred (Phase 3+)

- [ ] Project-scoped filter facets (filter bar scopes to selected project)
- [ ] Project settings actually applied (default develop preset on photo open, export preset on export, watermark on export)
- [ ] Project templates
