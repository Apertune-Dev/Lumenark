# Image Import Spec Changes

## ADDED Requirements

### Requirement: New RAW Photos with a Corrected Lens

The user SHALL be able to choose that new RAW photos start with a corrected lens. This SHALL be off at
first.

#### Scenario: New photo
- **WHEN** the setting is on, and a RAW photo with a known lens is imported or opened for the first time
- **THEN** its lens SHALL be corrected, and it SHALL not count as edited
- **THEN** resetting its edits SHALL return to this

#### Scenario: Other photos
- **WHEN** a photo is in the library already, or is no RAW photo
- **THEN** the setting SHALL not change it
