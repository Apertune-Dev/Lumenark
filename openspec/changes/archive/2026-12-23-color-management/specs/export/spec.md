# Export Spec Changes

## ADDED Requirements

### Requirement: Color Profile in Exports

Every export SHALL contain the profile of its color space: sRGB, Display P3, Adobe RGB, or
ProPhoto RGB. The default SHALL be sRGB.

#### Scenario: Photo in Adobe RGB, export in sRGB
- **WHEN** a user exports a photo in Adobe RGB with the default settings
- **THEN** its colors SHALL be converted to sRGB and look the same

### Requirement: TIFF Export

The user SHALL be able to export TIFF files with 8 or 16 bits per channel, with metadata.

#### Scenario: 16-bit TIFF
- **WHEN** a user exports to a file with the extension `.tif`
- **THEN** it SHALL have the chosen bits per channel, the color profile, and the camera data
