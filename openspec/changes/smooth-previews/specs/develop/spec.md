# Develop Spec Delta

## MODIFIED Requirements

### Requirement: Histogram

The system SHALL display a live-updating histogram reflecting all current edits, with clipping
indicators for shadows and highlights. It SHALL have two styles: red, green, blue, and brightness
on top of each other, or a single curve of the brightness from shadows to highlights. Users SHALL
be able to switch between them at the histogram, and the app SHALL remember the choice.

#### Scenario: Clipping warning
- **WHEN** highlights are clipped in the current edit
- **THEN** the histogram SHALL display a highlight clipping warning indicator

#### Scenario: Only brightness
- **WHEN** a user chooses the style for brightness
- **THEN** the histogram SHALL show one curve without colors
- **THEN** the clipping indicators SHALL stay the same
