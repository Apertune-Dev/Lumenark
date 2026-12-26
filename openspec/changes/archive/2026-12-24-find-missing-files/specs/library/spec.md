# Library Spec Changes

## ADDED Requirements

### Requirement: Show Missing Files

The system SHALL find out in the background which photos have no file at their path, and SHALL let
users show only these photos.

#### Scenario: Folder moved outside of the application
- **WHEN** a user moves a folder with photos and starts the application
- **THEN** the library SHALL show how many photos are missing, without scrolling to them

#### Scenario: Disk connected again
- **WHEN** the disk with the missing files is connected again and the user returns to the window
- **THEN** the photos SHALL NOT be shown as missing any more

### Requirement: Find Missing Files

Users SHALL be able to choose the new file of a missing photo, or a folder to search for all missing
files. The system SHALL only accept files with the same content, and SHALL NOT change any file.

#### Scenario: Choose one file
- **WHEN** a user chooses the new file of a photo whose folder was moved
- **THEN** the photo SHALL use this file, and SHALL keep its edits, metadata, and virtual folders
- **THEN** other missing photos from the moved folder SHALL be found as well

#### Scenario: Different content
- **WHEN** a user chooses a file with other content
- **THEN** the photo SHALL stay missing, and the system SHALL tell the user why

#### Scenario: File of another photo
- **WHEN** a user chooses a file that belongs to another photo of the library
- **THEN** nothing SHALL change, and the system SHALL tell the user why

#### Scenario: Search a folder
- **WHEN** a user chooses a folder that contains files with the names of missing photos
- **THEN** those with the same content SHALL be connected with their photos
- **THEN** the system SHALL say how many photos were found and how many are still missing

#### Scenario: RAW and JPEG pair
- **WHEN** the RAW file of a pair is found and its JPEG was moved with it
- **THEN** the JPEG SHALL be found as well
