# Develop Spec Changes

## MODIFIED Requirements

### Requirement: Tone Curve

The system SHALL provide an editable tone curve with RGB and per-channel
(red, green, blue) modes, supporting point curves and parametric regions
(highlights, lights, darks, shadows). Each mode SHALL have its own points and regions, for the
whole photo and for every layer. The regions SHALL bend the curve that the points make.

#### Scenario: S-curve for contrast
- **WHEN** a user drags the tone curve into an S-shape
- **THEN** contrast SHALL increase while preserving endpoint anchoring

#### Scenario: Brighten a region
- **WHEN** a user moves the slider for the lights to the right
- **THEN** the lights SHALL become brighter, and the curve SHALL show it
- **THEN** black, white, light above white, and tones far from the lights SHALL stay the same

#### Scenario: Region of a channel
- **WHEN** a user chooses blue and moves the slider for the shadows to the right
- **THEN** only the blue of dark tones SHALL become stronger
- **THEN** the sliders of the other modes SHALL stay as they are

#### Scenario: Extreme regions
- **WHEN** the regions have any combination of values
- **THEN** a tone that was brighter than another one SHALL still be brighter

#### Scenario: Points and regions together
- **WHEN** a curve has regions, and a user adds or drags a point
- **THEN** the point SHALL be on the shown curve, below the pointer
- **THEN** the regions SHALL keep their values

#### Scenario: Edits from before the regions
- **WHEN** a photo was edited by a version without regions
- **THEN** it SHALL look the same as before
