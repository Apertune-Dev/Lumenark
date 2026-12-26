## MODIFIED Requirements

### Requirement: Effects — Vignetting and Grain

The system SHALL provide post-crop vignetting (amount, midpoint, roundness, feather) and film
grain (amount, size, roughness), for the whole photo and for layers.

#### Scenario: Add grain
- **WHEN** a user increases grain amount
- **THEN** luminance noise SHALL be added with the specified character

#### Scenario: Vignette follows the crop
- **WHEN** a user crops a photo that has a vignette
- **THEN** the vignette SHALL be centered in the crop

### Requirement: Black and White Conversion

The system SHALL provide a dedicated B&W mode with a brightness slider for each of the 8 colors of
the color mixer, and presets for them that simulate colored filters in traditional B&W
photography. Color grading SHALL still be available for toning.

#### Scenario: Red filter effect
- **WHEN** a user chooses the red filter in B&W mode
- **THEN** reds SHALL lighten and blues SHALL darken, simulating a red filter

#### Scenario: Change a single color
- **WHEN** a user increases the red slider in B&W mode
- **THEN** reds SHALL lighten
- **THEN** grey areas SHALL stay as they are
