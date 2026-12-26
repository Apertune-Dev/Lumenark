# Develop Spec Delta

## MODIFIED Requirements

### Requirement: White Balance

The system SHALL provide white balance correction with a temperature and a tint
slider. For photos that are not RAW, both SHALL be relative to the photo as it was
taken. For RAW photos, the temperature SHALL be in Kelvin, with presets (Daylight,
Cloudy, Shade, Tungsten, Fluorescent, Flash, Custom). An eyedropper tool SHALL set the
white balance from a clicked pixel.

#### Scenario: Eyedropper WB
- **WHEN** a user clicks a neutral gray area with the WB eyedropper
- **THEN** the temperature and tint SHALL adjust to neutralize the clicked color

#### Scenario: Eyedropper on a dark area
- **WHEN** a user clicks an area that is too dark to have a visible color
- **THEN** the white balance SHALL NOT change
- **THEN** the user SHALL be asked to choose a brighter area

## ADDED Requirements

### Requirement: Tones Keep Their Order

Exposure, contrast, brightness, highlights, shadows, whites, and blacks SHALL NOT
make a brighter tone darker than a darker one, in any combination.

#### Scenario: Extreme settings
- **WHEN** a user moves all of these sliders to either end
- **THEN** a smooth gradient SHALL not reverse anywhere

### Requirement: Highlights Above White

Reducing highlights SHALL bring back detail that a higher exposure in the same or a
lower layer pushed above white.

#### Scenario: Brighten and recover
- **WHEN** a user sets exposure to +1.0 EV and highlights to -100
- **THEN** areas that were not white in the photo SHALL still show differences
