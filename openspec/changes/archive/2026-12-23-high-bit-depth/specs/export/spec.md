# Export Spec Changes

## ADDED Requirements

### Requirement: Bits per Channel

The user SHALL be able to choose between 8 and 16 bits per channel for PNG files. JPEG
files have 8.

#### Scenario: Export 16-bit PNG
- **WHEN** a user exports a PNG file with 16 bits
- **THEN** the file SHALL contain tones between those that 8 bits can store
