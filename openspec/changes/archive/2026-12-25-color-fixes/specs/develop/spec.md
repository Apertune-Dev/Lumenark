# Develop Spec Changes

## MODIFIED Requirements

### Requirement: Soft Proofing

The system SHALL provide soft proofing with ICC profile simulation, gamut
warning, and rendering intent selection (perceptual, relative colorimetric).
The proof transform SHALL run on the CPU between rendering and display
conversion. It SHALL keep colors outside of sRGB that the printer can print.
Screen ICC profiles that use lookup tables SHALL be accepted.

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

#### Scenario: Colors outside of sRGB
- **WHEN** a photo has a green that sRGB does not contain
- **THEN** the gamut warning SHALL mark it only if the printer cannot print it

### Requirement: Colors on the Screen

Previews and thumbnails SHALL be converted to the color space or ICC profile that the user
chose for the screen. The default SHALL be sRGB. While the system converts colors for the
screen itself, the app SHALL use sRGB instead, and the settings SHALL explain it.

#### Scenario: Wide-gamut screen
- **WHEN** the user chooses Display P3 as the color space of the screen, and the system does not
  convert colors
- **THEN** colors in sRGB SHALL look the same as on an sRGB screen
- **THEN** more saturated colors SHALL be visible

#### Scenario: HDR on Windows
- **WHEN** the user has chosen an ICC profile for the screen and turns on HDR in Windows
- **THEN** the app SHALL show photos in sRGB within a few seconds
- **THEN** it SHALL use the profile again when HDR is off

#### Scenario: Mac
- **WHEN** the app runs on macOS
- **THEN** it SHALL show photos in sRGB, and the settings SHALL say that there is nothing to choose
