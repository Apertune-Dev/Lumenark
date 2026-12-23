# Develop Spec Changes

## MODIFIED Requirements

### Requirement: Soft Proofing

The system SHALL provide soft proofing with ICC profile simulation, gamut
warning, and rendering intent selection (perceptual, relative colorimetric).
The proof transform SHALL run on the CPU between rendering and display
conversion. Screen ICC profiles that use lookup tables SHALL be accepted.

#### Scenario: Proof for print
- **WHEN** a user enables soft proofing with a printer ICC profile
- **THEN** the preview SHALL simulate the print output
- **THEN** out-of-gamut colors SHALL be highlighted on demand

#### Scenario: Relative colorimetric intent
- **WHEN** a user selects relative colorimetric as the rendering intent
- **THEN** in-gamut colors SHALL be reproduced exactly and out-of-gamut colors SHALL be clipped

#### Scenario: Table-based screen profile
- **WHEN** a user selects a screen ICC profile that uses lookup tables
- **THEN** the profile SHALL be accepted and previews SHALL be converted through it
