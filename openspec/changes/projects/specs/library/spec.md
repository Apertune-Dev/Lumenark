# Library Spec Changes

## ADDED Requirements

### Requirement: Projects (Phase 1)

A project SHALL be a top-level virtual folder marked with `is_project = true`.
Projects SHALL appear in a dedicated "Projects" section in the sidebar, above
the "Folders" section. Projects SHALL support create, rename, and delete
operations. Projects SHALL be able to contain virtual folders and smart
folders as children. Photos SHALL be assignable to projects the same way as
folders (a photo can be in several projects).

#### Scenario: Create project
- **WHEN** a user clicks "+" in the Projects section and names it "Wedding — Smith 2025"
- **THEN** the project SHALL appear in the Projects section of the sidebar
- **THEN** it SHALL be possible to create subfolders inside it
- **THEN** photos SHALL be draggable onto it

#### Scenario: Project-scoped view
- **WHEN** a user selects a project in the sidebar
- **THEN** the grid SHALL show only photos in the project and its subfolders

#### Scenario: Projects are top-level
- **WHEN** a user tries to drag a project under another folder
- **THEN** the operation SHALL be rejected
