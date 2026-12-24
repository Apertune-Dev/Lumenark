# Image Import Spec Changes

## ADDED Requirements

### Requirement: Import RAW and JPEG as One Photo

The system SHALL import a RAW and a JPEG file with the same name in the same folder as one photo,
unless the user turns this off. The RAW file SHALL be the one that is edited.

#### Scenario: Memory card with both files
- **WHEN** a user imports a folder with `IMG_1.CR3` and `IMG_1.JPG`
- **THEN** the library SHALL contain one photo with the RAW file
- **THEN** the JPEG SHALL be copied or moved to the same folder, with the same name

#### Scenario: Name that is taken
- **WHEN** the RAW file gets another name because the destination has a file with its name
- **THEN** the JPEG SHALL get the same new name

#### Scenario: Unclear names
- **WHEN** a folder has several RAW files or several JPEG files with the same name
- **THEN** the system SHALL import each of them as a photo

#### Scenario: Damaged RAW file
- **WHEN** the RAW file cannot be imported
- **THEN** the JPEG SHALL be imported as a photo

#### Scenario: Metadata of the JPEG
- **WHEN** only the JPEG has a rating
- **THEN** the photo SHALL have this rating

#### Scenario: Import again
- **WHEN** a user imports files again that are in the library as a pair or as separate photos
- **THEN** the system SHALL NOT add, combine, or separate anything

#### Scenario: Choose photos
- **WHEN** a user chooses which photos to import
- **THEN** each pair SHALL be shown as one photo with a mark
