# Develop Spec Changes

## ADDED Requirements

### Requirement: Editing Precision

Photos SHALL be edited in linear light with at least 16-bit floating point precision per
channel. Light above white SHALL be kept between all steps, except where a control is
defined to clip it.

#### Scenario: Recover highlights
- **WHEN** a RAW photo has areas that are white, but at least one channel of the sensor is not
  at its limit there
- **THEN** lowering exposure or highlights SHALL show the recorded detail

#### Scenario: Highlights without any data
- **WHEN** all channels of the sensor are at their limit
- **THEN** the area SHALL be neutral, without a pink or other color cast

#### Scenario: Photo without edits
- **WHEN** a RAW photo has no edits
- **THEN** it SHALL have a natural brightness and contrast
