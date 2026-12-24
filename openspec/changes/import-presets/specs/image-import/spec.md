# Image Import Spec Changes

## MODIFIED Requirements

### Requirement: Import Presets

The system SHALL let users choose a develop preset and keywords for the photos of an import and of a
watched folder, and save these choices as a named import preset. Creator and copyright from the
settings SHALL be applied as well.

#### Scenario: Apply preset on import
- **WHEN** a user imports with a preset that adds keyword "client-X" and
  applies develop preset "Portrait Base"
- **THEN** all imported images SHALL receive the keyword and the develop settings
- **THEN** the user SHALL be able to undo the develop settings of each photo

#### Scenario: Photo with edits
- **WHEN** a photo has a sidecar with edits of Lumenark
- **THEN** these edits SHALL stay, and the keywords SHALL be added to those of the sidecar

#### Scenario: Photo that is in the library
- **WHEN** an imported photo is in the library already
- **THEN** its edits and keywords SHALL stay as they are

#### Scenario: Same as the previous photo
- **WHEN** a user chose this for a watched folder, adjusted a photo, and a new one appears
- **THEN** the new photo SHALL have the same adjustments

#### Scenario: Missing develop preset
- **WHEN** the develop preset of an import preset does not exist any more
- **THEN** the import SHALL NOT start, and the user SHALL see why
