# Delta: UI Framework

## ADDED Requirements

### Requirement: Info Panel Shot Data

The Info tab of the Develop module SHALL display the ISO and the shutter speed
of the photo when its metadata contains them, alongside the camera and lens
data. A value that the metadata does not contain SHALL NOT be shown as an
empty row.

#### Scenario: ISO and shutter speed
- **WHEN** a user opens the Info tab of a photo whose metadata contains ISO 400 and a shutter speed of 1/250 s
- **THEN** the panel SHALL show the ISO and the shutter speed next to the camera and lens data

#### Scenario: Missing values
- **WHEN** the metadata of a photo does not contain an ISO or a shutter speed
- **THEN** the panel SHALL omit the row of the missing value
