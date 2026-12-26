# Develop Spec Delta

## MODIFIED Requirements

### Requirement: HSL / Color Mixer

The system SHALL provide per-color-channel adjustment of hue, saturation, and
luminance for 8 color ranges (red, orange, yellow, green, aqua, blue, purple,
magenta), for the whole photo and for every layer. It SHALL be applied before vibrance and
saturation.

#### Scenario: Shift sky hue
- **WHEN** a user shifts the aqua/blue hue slider
- **THEN** only pixels in that hue range SHALL be affected

#### Scenario: Colors between two ranges
- **WHEN** a color lies between two ranges
- **THEN** it SHALL get a smooth mix of the changes of both

#### Scenario: Grey
- **WHEN** any range is changed
- **THEN** grey pixels SHALL stay the same

#### Scenario: Pick a color
- **WHEN** a user picks a color in the photo
- **THEN** the range that changes this color the most SHALL be selected
- **THEN** the app SHALL say so if the photo is grey there

#### Scenario: Black and white
- **WHEN** the saturation of the photo is -100
- **THEN** the luminance of each range SHALL still change how bright its colors are

### Requirement: Color Grading

The system SHALL provide shadow/midtone/highlight color grading with hue,
saturation, and luminance control per tonal range, plus a global blending/luminance balance, for
the whole photo and for every layer. It SHALL be applied after all other changes to tone and
color.

#### Scenario: Teal and orange grade
- **WHEN** a user applies teal to shadows and orange to highlights
- **THEN** the tonal ranges SHALL be tinted independently with smooth transitions
- **THEN** the brightness SHALL stay the same, except where a color would be out of range

#### Scenario: Black
- **WHEN** a user adds a color to the shadows
- **THEN** black SHALL stay black

#### Scenario: Balance
- **WHEN** a user moves the balance towards the highlights
- **THEN** darker tones than before SHALL get the color of the highlights
