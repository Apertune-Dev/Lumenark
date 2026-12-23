# Image Import Spec Changes

## ADDED Requirements

### Requirement: Color Profiles of Photos

The ICC profile of a photo SHALL be applied when it is opened. Photos without a
profile, or with a damaged one, SHALL count as sRGB.

#### Scenario: Photo from a phone
- **WHEN** a user opens a JPEG file with a Display P3 profile
- **THEN** its colors SHALL not look paler than in other apps
