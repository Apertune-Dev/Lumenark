# Develop Spec Changes

## ADDED Requirements

### Requirement: Lens Profiles in Photos

The system SHALL correct distortion, color fringes, and vignetting with the values that a RAW photo
contains, as far as their meaning is known.

#### Scenario: Lens is missing in the database
- **WHEN** the user turns on **Use lens profile** for a photo with a lens that the database does not know
- **THEN** the values in the photo SHALL be used, and the panel SHALL say so

#### Scenario: Both are known
- **WHEN** the database knows the lens, and the photo also contains values
- **THEN** the database SHALL be used first, and the user SHALL be able to choose the other one

#### Scenario: Some values are missing
- **WHEN** the photo does not contain one kind of correction, or its meaning is not confirmed
- **THEN** its control SHALL be disabled

#### Scenario: Corrected already
- **WHEN** decoding a photo corrects the lens already, or only the preview of the camera can be shown
- **THEN** the values in the photo SHALL not be offered
