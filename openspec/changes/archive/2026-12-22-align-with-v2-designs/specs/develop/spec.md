## ADDED Requirements

### Requirement: Vibrance and Saturation

The system SHALL provide global vibrance and saturation controls. Vibrance SHALL
affect muted colors more strongly than already saturated colors.

#### Scenario: Increase vibrance
- **WHEN** a user increases vibrance
- **THEN** muted colors SHALL gain more saturation than saturated colors

## MODIFIED Requirements

### Requirement: Exposure and Tone Adjustments

The system SHALL provide: exposure (EV), contrast, highlights, shadows,
whites, blacks, and brightness controls. Exposure SHALL range from -4 to +4 EV
and SHALL be computed in linear light, so that +1 EV doubles the amount of light.

#### Scenario: Exposure adjustment
- **WHEN** a user increases exposure by +1.0 EV
- **THEN** the preview SHALL brighten accordingly within 100 ms
- **THEN** highlight detail SHALL be preserved where recoverable from RAW data

#### Scenario: One stop down
- **WHEN** a user sets exposure to -1.0 EV on a white sRGB image (255)
- **THEN** the result SHALL be 50% light, which is 188 in sRGB
