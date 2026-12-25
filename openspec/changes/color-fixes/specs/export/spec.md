# Export Spec Changes

## MODIFIED Requirements

### Requirement: Color Space Conversion

The system SHALL support exporting in sRGB, Display P3, Adobe RGB (1998), and ProPhoto RGB. Every
exported JPEG, PNG, TIFF, WebP, and AVIF file SHALL contain the ICC profile of its color space. The
profile SHALL follow the ICC specification.

#### Scenario: Export for print lab
- **WHEN** a user exports as Adobe RGB TIFF with embedded profile
- **THEN** the output SHALL be tagged with the Adobe RGB ICC profile

#### Scenario: AVIF in a larger color space
- **WHEN** a user exports the same photo as AVIF in sRGB and in Display P3
- **THEN** both files SHALL have the same colors in another color-managed app, except for those
  that sRGB does not contain
