# Image Import Spec Changes

## ADDED Requirements

### Requirement: Photos with a High Dynamic Range

The system SHALL keep the brighter highlights of JPEG photos that contain a gain map, in the formats
Ultra HDR, ISO 21496-1, and that of iPhones. The original file SHALL NOT change.

#### Scenario: Photo of a phone
- **WHEN** a user opens a JPEG photo with a gain map
- **THEN** the photo SHALL look the same as before while HDR is off
- **THEN** the information about the photo SHALL say how many stops above white it can get

#### Scenario: Damaged gain map
- **WHEN** the gain map is damaged, or is not understood
- **THEN** the photo SHALL open without its brighter highlights

#### Scenario: Turned photo
- **WHEN** the camera stored the photo sideways
- **THEN** the brighter highlights SHALL be at the right place in the upright photo
