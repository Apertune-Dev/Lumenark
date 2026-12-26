# Image Import Spec Changes

## ADDED Requirements

### Requirement: Precision of Opened Files

Files SHALL be opened with all bits per channel that they contain, as far as 16-bit floating
point numbers in linear light can store them.

#### Scenario: Open a 16-bit PNG
- **WHEN** a user opens a PNG file with 16 bits per channel
- **THEN** it SHALL NOT be reduced to 8 bits
