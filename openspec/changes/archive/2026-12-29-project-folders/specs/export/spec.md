# Delta: Export

## ADDED Requirements

### Requirement: Export into a Project Folder

If photos are exported from a project that has a folder on disk, the system SHALL suggest its folder for exports. A folder
that the user chooses for this export, or that an export preset contains, SHALL be used instead. The system SHALL show the
destination before the export starts. The suggestion SHALL NOT change what is suggested for exports outside of the project.

#### Scenario: Export from a project
- **WHEN** a user exports photos from a project with a folder on disk, and the export preset contains no destination
- **THEN** the files SHALL be written to the folder for exports of the project

#### Scenario: Preset with a folder
- **WHEN** the chosen export preset contains a folder
- **THEN** the files SHALL be written to the folder of the preset

#### Scenario: Structure of the library
- **WHEN** a user keeps the structure of the library in an export from the project
- **THEN** the subfolders SHALL be created inside of the folder for exports of the project

#### Scenario: Photos of several projects
- **WHEN** the queue contains photos of several projects
- **THEN** the project of the first photo SHALL decide the destination, as it does for the watermark
- **THEN** the system SHALL say so when a photo of another project is added

#### Scenario: Continue after a restart
- **WHEN** a user continues an export from the project after restarting the application
- **THEN** the remaining files SHALL be written to the same destination as the first ones
