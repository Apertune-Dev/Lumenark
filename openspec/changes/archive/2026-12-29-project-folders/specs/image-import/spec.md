# Delta: Image Import

## ADDED Requirements

### Requirement: Import into a Project Folder

If photos are imported into a project that has a folder on disk, the system SHALL suggest copying them to its folder for
originals. The user SHALL be able to choose another folder, or to leave the files where they are. The suggestion SHALL NOT turn on
deleting source files, and SHALL NOT change what is suggested for imports outside of the project.

#### Scenario: Import from a memory card
- **WHEN** a user imports photos from a memory card into a project with a folder on disk
- **THEN** copying to the folder for originals SHALL be preselected
- **THEN** the source files SHALL stay, unless the user chooses to delete them for this import

#### Scenario: Files that are in the folder already
- **WHEN** a user imports photos that are inside of the folder of the project
- **THEN** they SHALL be added to the library without another copy

#### Scenario: Choose something else once
- **WHEN** a user chooses another folder for one import into the project
- **THEN** the next import into this project SHALL suggest the folder of the project again

#### Scenario: Next import into another project
- **WHEN** a user imports into a project with a folder, and then into one without a folder
- **THEN** the second import SHALL suggest what the user chose before for imports outside of projects with a folder

#### Scenario: Continue an interrupted import
- **WHEN** an import was interrupted, and the folder of the project was changed since
- **THEN** continuing it SHALL use the destination that the import started with

#### Scenario: Exports in the folder
- **WHEN** a user imports or watches a folder that contains the folder for exports of a project
- **THEN** the files in it SHALL be left out, and the system SHALL say so
- **WHEN** the user chooses the folder for exports itself
- **THEN** its files SHALL be offered
