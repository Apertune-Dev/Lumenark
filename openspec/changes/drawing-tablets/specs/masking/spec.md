## ADDED Requirements

### Requirement: Brush Pressure

The pressure of a pen SHALL change the size of the brush, its strength, both, or nothing, as the user
chooses. The response to pressure SHALL be adjustable.

#### Scenario: Paint with pressure
- **WHEN** a user presses harder during a stroke, and pressure changes the strength
- **THEN** the mask SHALL become stronger along the stroke without visible steps
- **THEN** preview, export, CPU, and GPU SHALL show the same mask

#### Scenario: Settings changed later
- **WHEN** a user changes the pressure settings after painting
- **THEN** finished strokes SHALL stay as they are

#### Scenario: Eraser of the pen
- **WHEN** a user turns the pen around and paints with its eraser
- **THEN** the stroke SHALL be removed from the mask
- **THEN** the tip SHALL paint with the tool that was used before

#### Scenario: Strokes of older versions
- **WHEN** a photo with strokes from an older version is opened
- **THEN** its masks SHALL look the same as before
