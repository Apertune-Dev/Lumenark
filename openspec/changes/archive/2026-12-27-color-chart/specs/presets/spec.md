# Presets Delta

## ADDED Requirements

### Requirement: Camera Profiles from a Color Chart

The system SHALL make a DNG camera profile (`.dcp`) from a RAW photo of a color chart with the 24 classic patches, such
as the one in the Calibrite ColorChecker Passport Photo 2.

#### Scenario: Find the chart
- **WHEN** a user starts the tool with a photo of a chart
- **THEN** the system SHALL look for the chart in the background and show its patches on the photo

#### Scenario: Not found
- **WHEN** no chart is found, or in the wrong place
- **THEN** the user SHALL be able to move its corners, starting at any corner of the chart

#### Scenario: Colors that cannot be used
- **WHEN** patches are too bright or too dark, or are not those of a chart
- **THEN** the system SHALL say why and SHALL NOT make a profile

#### Scenario: Differences
- **WHEN** the chart was measured
- **THEN** the system SHALL show the average color difference that the photo has without and with the profile, and warn if the white
  balance of the camera makes the profile less exact

#### Scenario: Make the profile
- **WHEN** the user makes the profile
- **THEN** it SHALL be stored with the imported ones and used for the photo in one step that can be undone, and new photos SHALL
  NOT use it unless the user chooses that

#### Scenario: White balance and exposure
- **WHEN** the user chose to set them
- **THEN** the gray patches SHALL become gray and get the light that they reflect
