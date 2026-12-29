# Delta: Library

## ADDED Requirements

### Requirement: Folder of a Project on Disk

A project SHALL be able to have one folder on disk, with a subfolder for originals and one for exports whose names the user
can change. The folder SHALL be optional, and SHALL only decide where new files go. The system SHALL NOT move, copy,
rename, or delete existing files because a folder is chosen, changed, or removed. The folder SHALL NOT be the one of another
project, inside of it, or around it. It SHALL NOT be sent to a Hub or be a part of settings profiles.

#### Scenario: Choose a folder
- **WHEN** a user chooses a folder on disk in the settings of a project
- **THEN** new imports, tethered sessions, and exports of the project SHALL suggest it
- **THEN** the photos that the project already has SHALL stay where they are

#### Scenario: Choose a folder with files
- **WHEN** the chosen folder already contains files
- **THEN** they SHALL NOT be changed or imported because of this

#### Scenario: Folder of another project
- **WHEN** a user chooses a folder that is the one of another project, inside of it, or around it
- **THEN** the system SHALL reject it and name the other project

#### Scenario: Rename or delete the project
- **WHEN** a user renames or deletes a project that has a folder on disk
- **THEN** the folder and its files SHALL stay as they are
- **THEN** undoing the deletion SHALL bring back the setting

#### Scenario: Project without a folder
- **WHEN** a project has no folder on disk
- **THEN** imports, sessions, and exports SHALL suggest what the user chose the last time

#### Scenario: Shared project
- **WHEN** a project with a folder on disk is shared through a Hub
- **THEN** the other members SHALL NOT see the folder, and SHALL be able to choose their own

#### Scenario: What the folder contains
- **WHEN** a user chooses a folder for a project
- **THEN** the system SHALL say that the folder contains the files, and that the edits are in the library

### Requirement: Photos Outside of the Project Folder

The system SHALL show how many photos of a project are stored outside of its folder on disk, and SHALL be able to show these
photos. It SHALL find them without blocking the interface.

#### Scenario: Photos in several places
- **WHEN** 20 of 300 photos of a project are stored in another folder
- **THEN** the settings of the project SHALL show this number
- **THEN** the user SHALL be able to show these 20 photos in the grid

### Requirement: Missing Project Folder

If the folder of a project is not there, the system SHALL say so before it writes files, and SHALL let the user choose
its new place. It SHALL NOT create the folder again at the old place, and SHALL NOT use another folder without asking.

#### Scenario: Drive is not connected
- **WHEN** a user starts an import, a session, or an export into a project whose folder is on a drive that is not connected
- **THEN** the system SHALL name the missing folder, and SHALL NOT write any file
- **THEN** the user SHALL be able to choose another folder for this time

#### Scenario: Folder was moved
- **WHEN** a user chooses the new place of the folder
- **THEN** the project SHALL use it
- **THEN** the photos of the library in the old folder SHALL use the files with the same content in the new one
- **THEN** photos whose file is not found or has another content SHALL stay missing, and the system SHALL say how many

## MODIFIED Requirements

### Requirement: Project Settings

A project SHALL have its own settings, stored in a `project_settings` table
keyed by folder id: a default develop preset, an export preset, a
watermark, and a folder on disk. All settings are optional; an unset setting inherits the
application default. The project containing the selected library place is
found by walking up the folder tree.

#### Scenario: Configure project settings
- **WHEN** a user opens "Project settings…" from a project's context menu
- **THEN** the dialog SHALL offer the saved develop presets and the built-in
  and saved export presets as dropdowns, plus the watermark and the folder on disk

#### Scenario: Default develop preset
- **WHEN** a photo without any edits is opened while a place inside a project
  is selected, and the project has a default develop preset
- **THEN** the preset SHALL be applied to the photo
- **THEN** a photo that already has edits SHALL NOT be modified

#### Scenario: Export preset
- **WHEN** a user exports photos while a place inside a project
  is selected, and the project has an export preset
- **THEN** that preset SHALL be preselected

#### Scenario: Watermark
- **WHEN** a project has a watermark configured
- **THEN** it SHALL be stored with the project settings
- **THEN** exports from the project SHALL use it as described in the `export` specification
