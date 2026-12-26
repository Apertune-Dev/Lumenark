## ADDED Requirements

### Requirement: Masks Follow the Lens Correction

Masks SHALL stay on the same part of the photo when the lens correction changes.

#### Scenario: Correcting the lens after drawing a mask
- **WHEN** a photo has layers with gradients, brush strokes, or subjects
- **WHEN** the user turns on a lens profile or changes the distortion
- **THEN** each mask SHALL cover the same part of the photo as before
- **THEN** linear gradients SHALL stay straight

#### Scenario: Comparing with and without correction
- **WHEN** the user turns the lens correction off and on again without other changes
- **THEN** all masks SHALL be exactly as before

#### Scenario: Moving a slider
- **WHEN** the user moves a distortion slider over many values
- **THEN** masks SHALL be the same as after one change to the final value

#### Scenario: Corrections that move nothing
- **WHEN** the user changes only the brightness of corners or color fringes
- **THEN** masks SHALL NOT change

#### Scenario: Undo
- **WHEN** the user undoes a change of the lens correction
- **THEN** the correction and the masks SHALL go back in one step
- **THEN** the history SHALL call the step "Lens correction"
