## ADDED Requirements

### Requirement: Show the JPEG of a Pair

Users SHALL be able to see the JPEG of a pair instead of the edited RAW photo, without separating them, in the loupe of the
Library, in Develop, and in the focus mode. The system SHALL read it in the background, and SHALL NOT change any file or
edits.

#### Scenario: Look through photos
- **WHEN** a user shows the JPEG and goes to the next photo that is a pair
- **THEN** the system SHALL show the JPEG of that photo

#### Scenario: Edit while the JPEG is shown
- **WHEN** a user changes an edit while the JPEG is shown
- **THEN** the system SHALL show the edited RAW photo again

#### Scenario: JPEG of a pair is missing
- **WHEN** the JPEG file cannot be read
- **THEN** the system SHALL say so instead of showing the RAW photo
