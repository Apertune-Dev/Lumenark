# Image Import Spec Changes

## ADDED Requirements

### Requirement: Continue Interrupted Imports

The system SHALL record the progress of imports on this computer. It SHALL NOT continue an import by
itself, and SHALL NOT include the record in backups.

#### Scenario: Application ends during an import
- **WHEN** the application ends unexpectedly and the user continues the import
- **THEN** each file SHALL be in the library exactly once, also if the user chose to keep duplicates
- **THEN** the destination folder SHALL NOT contain incomplete copies under the names of photos

#### Scenario: Application is started again
- **WHEN** an import was interrupted and the user starts the application again
- **THEN** the system SHALL show how many files are left and offer to continue

#### Scenario: Files failed
- **WHEN** files of an import failed and the user tries them again
- **THEN** the system SHALL import only these files and those that are left

#### Scenario: Backup restored
- **WHEN** the user restores a backup of the catalog
- **THEN** the system SHALL forget all recorded imports, and say so before

#### Scenario: Unclear whether a file was imported
- **WHEN** the library, the copy, and the source do not confirm that a photo is safe
- **THEN** the system SHALL keep the source file and list it in the report

#### Scenario: Drive is not connected
- **WHEN** the source or the destination is missing
- **THEN** the import SHALL stay interrupted, and the system SHALL say what is missing
- **THEN** no other files SHALL be reported as failed because of that

#### Scenario: Connection to the camera is lost
- **WHEN** a camera is disconnected during an import
- **THEN** the import SHALL be interrupted, without reporting files as failed because of that
- **THEN** it SHALL be possible to continue when the camera is connected again, also at another port

#### Scenario: Another memory card in the camera
- **WHEN** the user continues an import and the camera has other photos with the same names
- **THEN** the system SHALL NOT import or delete them

#### Scenario: Record from another version
- **WHEN** the record of an import is damaged or from an unknown version
- **THEN** the system SHALL leave it unchanged and report it
