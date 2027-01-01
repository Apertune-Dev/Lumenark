# Library Delta

## MODIFIED Requirements

### Requirement: Full-Text Search

The system SHALL provide full-text search across filenames, keywords, captions,
EXIF data (camera maker, camera model, lens), and custom metadata fields. Each word SHALL be
found as a part of any of them, without regard to upper and lower case.

#### Scenario: Search by camera
- **WHEN** a user searches for "EOS R5"
- **THEN** all images captured with that camera SHALL be returned

#### Scenario: Search by maker and lens
- **WHEN** a user searches for "canon 50mm"
- **THEN** images captured with a camera of that maker and a lens whose name contains "50mm" SHALL be returned

#### Scenario: Camera in the rule of a smart folder
- **WHEN** a user saves a search for a camera as a smart folder
- **THEN** the smart folder SHALL contain the images captured with that camera

#### Scenario: Combined search
- **WHEN** a user searches for "Paris sunset rating:5"
- **THEN** images matching all criteria SHALL be returned, ranked by relevance
