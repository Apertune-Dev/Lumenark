## ADDED Requirements

### Requirement: Export the JPEG of a Pair

Users SHALL be able to export the JPEG of RAW and JPEG pairs instead of the edited RAW photo. It SHALL have no edits, but
the metadata of the photo and all other export settings. Export presets SHALL contain this choice.

#### Scenario: Pairs and other photos
- **WHEN** a user exports the JPEG of pairs, and the queue also contains other photos
- **THEN** the other photos SHALL be exported with their edits

#### Scenario: JPEG to export is missing
- **WHEN** the JPEG file cannot be read
- **THEN** the export of this photo SHALL fail with a message, and SHALL NOT use the RAW photo instead

#### Scenario: Copies of originals
- **WHEN** the export format is DNG
- **THEN** the system SHALL copy the RAW file
