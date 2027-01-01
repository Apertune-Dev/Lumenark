## MODIFIED Requirements

### Requirement: Watch Folder (Auto-Import)

The system SHALL monitor a folder that the user chose, and automatically import new images as they
appear, until the user stops it or closes the app. It SHALL NOT change the files in this folder.

#### Scenario: New file in watch folder
- **WHEN** a new supported image file was completely written to the watched folder
- **THEN** it SHALL be automatically imported into the catalog within 5 seconds, unless the file does
  not tell whether it is complete
- **THEN** the user SHALL see a non-blocking notification

#### Scenario: File that is still being written
- **WHEN** a file in the watched folder grows
- **THEN** it SHALL NOT be imported before it stopped changing

#### Scenario: Copying a file pauses
- **WHEN** a file in the watched folder stops changing, but the file says that the photo needs more than is there
- **THEN** it SHALL NOT be imported, no matter how long the pause is
- **THEN** the user SHALL see after 30 seconds that it was not imported, and why
- **WHEN** the rest of the file arrives
- **THEN** it SHALL be imported as one photo

#### Scenario: File that does not tell whether it is complete
- **WHEN** nothing in a file shows whether something is missing at its end, for example because its
  space was reserved before its content was written
- **THEN** it SHALL be imported only after it did not change for 30 seconds

#### Scenario: Photos that are there already
- **WHEN** a user starts to watch a folder with photos
- **THEN** these SHALL be imported only if the user chose it

#### Scenario: Show new photos
- **WHEN** a photo is imported while the Library shows its place
- **THEN** it SHALL be shown large, unless the user turned this off or is busy with a dialog, a text,
  or comparing photos

#### Scenario: RAW and JPEG
- **WHEN** the RAW and the JPEG file of a shot appear one after the other, in any order
- **THEN** they SHALL become one photo, if the user chose to combine them

#### Scenario: Folder not available
- **WHEN** the watched folder cannot be read
- **THEN** the user SHALL see it, and watching SHALL continue once it is available again

#### Scenario: Photo that cannot be imported
- **WHEN** importing a photo fails
- **THEN** the user SHALL see why, and the system SHALL try again
