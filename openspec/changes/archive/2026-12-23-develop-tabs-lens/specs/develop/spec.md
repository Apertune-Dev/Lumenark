# Develop Spec Delta

## MODIFIED Requirements

### Requirement: Lens Corrections

The system SHALL correct distortion, lateral color fringes, and vignetting with profiles from
the Lensfun database, and by hand. The GPU SHALL do this together with sampling the
photo. The CPU SHALL give the same result.

#### Scenario: Lens in the metadata
- **WHEN** the metadata of a photo contains a camera and a lens that match exactly one profile
- **THEN** the system SHALL offer this profile, and use it when the user turns it on
- **THEN** the correction SHALL fit the focal length and aperture of the photo

#### Scenario: Unclear lens
- **WHEN** the lens is missing in the metadata or matches several profiles
- **THEN** the system SHALL not choose one
- **THEN** the user SHALL be able to search the database, and to enter focal length and aperture

#### Scenario: Distortion
- **WHEN** distortion is corrected
- **THEN** straight lines SHALL be straight, and no empty border SHALL be visible
- **THEN** the amount SHALL be adjustable from 0 to 200% of the profile

#### Scenario: Vignetting
- **WHEN** vignetting is corrected
- **THEN** the amount SHALL be adjustable from 0 to 200% of the profile

#### Scenario: Not measured
- **WHEN** a profile lacks one kind of correction, or the aperture is unknown
- **THEN** its control SHALL be disabled

#### Scenario: Compare
- **WHEN** a user turns the lens correction off and on again
- **THEN** the photo SHALL be shown without and with it, and the settings SHALL be kept

#### Scenario: Saved values
- **WHEN** a photo with a profile is opened with a newer version of the database
- **THEN** it SHALL look the same as before, because the values are saved with its edits

#### Scenario: Masks
- **WHEN** a mask is drawn on a photo with a corrected lens
- **THEN** it SHALL apply to the area where it was drawn

## ADDED Requirements

### Requirement: Lens Database

The app SHALL contain the lens database. Later, users SHALL be able to update it and to import
their own profiles.

#### Scenario: Without internet
- **WHEN** the computer has no connection
- **THEN** all profiles SHALL be available
