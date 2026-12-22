## MODIFIED Requirements

### Requirement: Layer Opacity and Blend Modes

Each layer SHALL have an opacity slider (0–100%) and a blend mode selector
including at minimum: Normal, Multiply, Screen, Overlay, Soft Light, Hard Light,
Color, Luminosity, Hue, Saturation, Difference, and Lighter/Darker Color.
Normal SHALL blend in linear light. All other modes SHALL blend sRGB-encoded values.

#### Scenario: Reduce layer opacity
- **WHEN** a user sets a color grade layer to 50% opacity
- **THEN** the effect SHALL be blended 50% with the layers below

#### Scenario: Neutral Multiply
- **WHEN** a Multiply layer's adjusted result is pure white
- **THEN** the layers below SHALL be unchanged, within the 0-1 range
