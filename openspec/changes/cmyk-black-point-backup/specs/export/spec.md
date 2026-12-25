# Export Spec Changes

## MODIFIED Requirements

### Requirement: Color Space Conversion

The system SHALL support exporting in sRGB, Display P3, Adobe RGB (1998), Rec. 2020, and ProPhoto
RGB, and in an RGB or CMYK ICC profile that the user chooses. Every exported JPEG, PNG, TIFF, WebP,
and AVIF file SHALL contain the ICC profile of its colors. The profiles of the color spaces SHALL
follow the ICC specification. A profile of the user SHALL be stored unchanged.

#### Scenario: Export for print lab
- **WHEN** a user exports as Adobe RGB TIFF with embedded profile
- **THEN** the output SHALL be tagged with the Adobe RGB ICC profile

#### Scenario: AVIF in a larger color space
- **WHEN** a user exports the same photo as AVIF in sRGB and in Display P3
- **THEN** both files SHALL have the same colors in another color-managed app, except for those
  that sRGB does not contain

#### Scenario: Profile of a print lab
- **WHEN** a user chooses the ICC file of a print lab and exports a photo
- **THEN** the photo SHALL be converted to this profile with the chosen intent
- **AND** the file SHALL contain the profile

#### Scenario: Printing press
- **WHEN** a user chooses a CMYK profile and exports a photo as JPEG or TIFF
- **THEN** the file SHALL contain the four inks and the profile

### Requirement: Unsuitable Export Profiles

The system SHALL refuse ICC files that are damaged, neither for RGB nor for CMYK, or without a
conversion to their colors when the user chooses them. If the file cannot be read when an export
starts, the system SHALL name it and SHALL NOT export any photo.

#### Scenario: Profile for gray
- **WHEN** a user chooses a profile for gray
- **THEN** the system SHALL explain that only RGB and CMYK profiles are supported
- **AND** the previous color space SHALL stay selected

#### Scenario: Profile was deleted
- **WHEN** a user starts an export and the chosen ICC file does not exist anymore
- **THEN** the system SHALL show an error with the path of the file

#### Scenario: Format without CMYK
- **WHEN** a user starts an export with a CMYK profile as PNG, WebP, or AVIF
- **THEN** the system SHALL tell to choose JPEG or TIFF, and SHALL NOT export any photo

## ADDED Requirements

### Requirement: Black Point Compensation

Exports with an ICC profile of the user SHALL have a switch for black point compensation, which is on
at first. With it, black SHALL become the darkest color of the printer, and white SHALL stay the same.

#### Scenario: Shadows on matte paper
- **WHEN** a user exports a photo with details in very dark shadows, and the switch is on
- **THEN** the details SHALL have different colors in the file
