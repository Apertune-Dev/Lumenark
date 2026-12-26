# Library Spec Changes

## ADDED Requirements

### Requirement: Projects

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

### Requirement: Project Settings

A project SHALL have its own settings, stored in a `project_settings` table
keyed by folder id: a default develop preset, an export preset, and a
watermark. All settings are optional; an unset setting inherits the
application default. The project containing the selected library place is
found by walking up the folder tree.

#### Scenario: Configure project settings
- **WHEN** a user opens "Project settings…" from a project's context menu
- **THEN** the dialog SHALL offer the saved develop presets and the built-in
  export presets as dropdowns, plus a watermark field

#### Scenario: Default develop preset
- **WHEN** a photo without any edits is opened while a place inside a project
  is selected, and the project has a default develop preset
- **THEN** the preset SHALL be applied to the photo
- **THEN** a photo that already has edits SHALL NOT be modified

#### Scenario: Export preset
- **WHEN** a user opens the mass export dialog while a place inside a project
  is selected, and the project has an export preset
- **THEN** that preset SHALL be preselected in the dialog

#### Scenario: Watermark
- **WHEN** a project has a watermark configured
- **THEN** it SHALL be stored with the project settings
- **THEN** rendering it on export SHALL require a watermark engine (not yet implemented)
