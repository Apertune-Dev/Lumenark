# Presets Spec Changes

## MODIFIED Requirements

### Requirement: Camera/Input Profiles

The system SHALL support camera-specific input profiles that correct for
camera color response, applied to RAW photos before all other edits. It SHALL
offer built-in profiles with different contrast, the profile that is stored in
a photo, and imported DNG camera profiles (`.dcp`).

#### Scenario: Camera profile
- **WHEN** a user imports images from a supported camera
- **THEN** the matching input profile SHALL be applied automatically at the
  base layer

#### Scenario: Import a profile
- **WHEN** a user imports a profile for a camera that has no default yet
- **THEN** it SHALL become the default for new photos of this camera, and photos in the library SHALL NOT change

#### Scenario: Choose the default
- **WHEN** a user chooses a profile and turns on its use for new photos
- **THEN** new photos of the same camera SHALL start with it, however they are added

#### Scenario: Another camera
- **WHEN** a photo is from a camera that an imported profile is not made for
- **THEN** the profile SHALL NOT be offered

#### Scenario: Highlights
- **WHEN** a profile is used for a photo with light above white
- **THEN** lower exposure SHALL still show details there

### Requirement: Creative Look Profiles

The system SHALL support creative look profiles (film emulations, stylistic
grades) that can be layered on top of technical corrections. It SHALL come
with looks for color, film, cinema, and black and white, and import color
tables (`.cube`).

#### Scenario: Choose a look
- **WHEN** a user opens the looks
- **THEN** the system SHALL show the open photo with each of them, including its other edits
- **WHEN** the user chooses one
- **THEN** all other edits SHALL stay as they are, and undo SHALL remove the look

#### Scenario: Amount
- **WHEN** a user changes the amount of a look
- **THEN** the photo SHALL be mixed with the one without the look

#### Scenario: Copy
- **WHEN** a user copies adjustments or saves a preset of a photo with a look
- **THEN** the look SHALL be included

#### Scenario: Unusable file
- **WHEN** a file is damaged or has an unsupported format
- **THEN** it SHALL NOT be imported, and the user SHALL see the reason

#### Scenario: Missing file
- **WHEN** a photo needs an imported file that does not exist
- **THEN** it SHALL be shown without it and with a warning, and exporting it SHALL fail with the reason

#### Scenario: Remove
- **WHEN** a user removes an imported look or profile from the list
- **THEN** photos that use it SHALL stay as they are
