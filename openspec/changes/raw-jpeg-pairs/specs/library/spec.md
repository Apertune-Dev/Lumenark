# Library Spec Changes

## ADDED Requirements

### Requirement: Combine RAW and JPEG Photos

Users SHALL be able to combine selected RAW and JPEG photos with the same name that are in the same
folder or were taken at the same time. The system SHALL NOT change any file.

#### Scenario: Only one photo has metadata
- **WHEN** a user combines a RAW photo with a JPEG photo that has a rating, keywords, and folders
- **THEN** the RAW photo SHALL have them
- **THEN** the JPEG SHALL NOT be a photo of its own any more

#### Scenario: Different metadata or edits
- **WHEN** both photos have different ratings, labels, flags, or texts, or the JPEG has edits
- **THEN** the system SHALL ask which ones to keep
- **THEN** nothing SHALL happen to these photos if the user cancels

#### Scenario: Edits of the JPEG
- **WHEN** the user keeps the edits of the JPEG
- **THEN** the previous edits of the RAW photo SHALL stay in the history

#### Scenario: Virtual copies of the JPEG
- **WHEN** the JPEG photo has virtual copies
- **THEN** the system SHALL NOT combine it

### Requirement: Separate RAW and JPEG Photos

Users SHALL be able to turn the JPEG of a pair into a photo of its own, with the same metadata and
folders but without edits.

#### Scenario: Missing JPEG
- **WHEN** the JPEG file cannot be read
- **THEN** it SHALL stay a part of the pair, and the system SHALL tell the user

### Requirement: Pairs Are One Photo

The library SHALL mark pairs, and SHALL show where both files are. Catalog-only
removal SHALL leave both files on disk. The separate confirmed OS trash action
SHALL include both files and their existing sidecars.

#### Scenario: Remove a pair
- **WHEN** a user removes a pair from the library with the catalog-only action
- **THEN** the library SHALL forget both files, and both SHALL stay on disk

#### Scenario: Trash a pair
- **WHEN** a user confirms the OS trash action for a pair
- **THEN** both files SHALL be moved before their catalog entries are removed

#### Scenario: Open the JPEG
- **WHEN** a user opens the JPEG file of a pair
- **THEN** the system SHALL open the RAW photo
