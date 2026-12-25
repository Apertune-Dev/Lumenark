# Image Import Spec Delta

## ADDED Requirements

### Requirement: Hot Pixels

The system SHALL find single pixels of the sensor that are much too bright, and replace them with
their surroundings when it decodes a RAW file. The file SHALL not change.

#### Scenario: Long exposure
- **WHEN** a RAW photo has colored dots from hot pixels
- **THEN** they SHALL not be visible in Develop and in exports

#### Scenario: Stars
- **WHEN** a small light covers more than one pixel
- **THEN** it SHALL stay
