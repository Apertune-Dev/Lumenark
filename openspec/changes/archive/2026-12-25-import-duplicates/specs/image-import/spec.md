# Spec Delta: Image Import

## MODIFIED Requirements

### Requirement: Duplicate Detection on Import

The system SHALL detect duplicate images during import using BLAKE3 content
hashing and SHALL give the user options for handling duplicates. It SHALL also
point out files with other content whose name and capture time are those of a
photo in the library.

#### Scenario: Duplicate detected
- **WHEN** an imported file's hash matches an existing catalog entry
- **THEN** the user SHALL be shown options: skip, keep both, or replace
- **THEN** the file SHALL be skipped if the user chooses nothing

#### Scenario: Another file of the same shot
- **WHEN** a file has the name and capture time of a photo in the library, but
  other content
- **THEN** the user SHALL be shown the same options
- **THEN** the file SHALL be imported as another photo if the user chooses nothing

#### Scenario: Keep both
- **WHEN** the user keeps both
- **THEN** the file SHALL become a photo of its own, without the edits of the other one

#### Scenario: Replace
- **WHEN** the user replaces a photo
- **THEN** the photo and its virtual copies SHALL use the new file
- **THEN** edits, ratings, keywords, and folders SHALL stay
- **THEN** the previous file SHALL NOT be deleted

#### Scenario: RAW and other formats
- **WHEN** one of the files is a RAW file and the other one is not
- **THEN** they SHALL NOT replace each other

#### Scenario: Import without a user
- **WHEN** a watched folder or a tethered camera delivers a duplicate
- **THEN** it SHALL be skipped

## ADDED Requirements

### Requirement: Comparing Duplicates

The import view SHALL let the user compare each possible duplicate with the
photos in the library before choosing what to do with it.

#### Scenario: Compare a photo
- **WHEN** the user opens the comparison
- **THEN** the new file and the photo in the library SHALL be shown side by side
- **THEN** zooming or moving one of them SHALL do the same to the other one
- **THEN** name, size, capture time, folder, and edits SHALL be shown, and
  differences SHALL stand out

#### Scenario: Several versions in the library
- **WHEN** the library has virtual copies or several photos that match
- **THEN** thumbnails of all of them SHALL be shown, and the user SHALL be able to
  compare with each

#### Scenario: Preview of a replacement
- **WHEN** the user chooses to replace a photo
- **THEN** the new file SHALL be shown with the edits of the library

#### Scenario: Many duplicates
- **WHEN** there are several duplicates of the same kind
- **THEN** the user SHALL be able to use one choice for all of them
- **THEN** thumbnails of all duplicates SHALL show their choice

#### Scenario: Photos on a camera
- **WHEN** the new file is on a camera
- **THEN** its small preview SHALL be shown, with a note about it
