# UI Framework Spec Delta

## ADDED Requirements

### Requirement: Color Wheels

The Color tab SHALL show one color wheel each for shadows, midtones, and highlights. The
direction from the center SHALL be the hue, and the distance the saturation.

#### Scenario: Add a color
- **WHEN** a user clicks or drags in a wheel
- **THEN** the color SHALL follow the pointer, and the preview SHALL show it
- **THEN** the sliders below SHALL show the values of this wheel

#### Scenario: Outside the wheel
- **WHEN** a user drags beyond the edge
- **THEN** the hue SHALL still follow, at full saturation

#### Scenario: Remove a color
- **WHEN** a user double-clicks a wheel
- **THEN** its color SHALL be removed

### Requirement: Color Mixer Swatches

The Color tab SHALL show a swatch for each range of the color mixer, and sliders for the selected
one. Changed ranges SHALL be marked.
