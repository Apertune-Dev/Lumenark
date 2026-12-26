## MODIFIED Requirements

### Requirement: Geometry — Crop, Straighten, Perspective

The system SHALL provide crop with aspect ratio presets, straighten, rotate, flip, and
perspective correction: vertical and horizontal by hand, by lines found in the photo (level,
vertical, full), and by lines that the user draws. The crop SHALL never contain areas outside the
photo.

#### Scenario: Upright perspective correction
- **WHEN** a user applies "Vertical" to a photo of a building
- **THEN** converging verticals SHALL be corrected automatically

#### Scenario: No clear lines
- **WHEN** a user applies an automatic correction to a photo without enough clear lines
- **THEN** the photo SHALL stay as it is
- **THEN** the user SHALL be told why

#### Scenario: Guided by drawn lines
- **WHEN** a user draws two lines along edges that should be vertical
- **THEN** both edges SHALL be vertical in the result

#### Scenario: Masks and repairs follow
- **WHEN** the perspective changes after a mask or repair was made
- **THEN** it SHALL stay on the same part of the photo
