# Masking Spec Delta

## ADDED Requirements

### Requirement: Drawing Gradients

Users SHALL place gradients by dragging on the photo. A linear gradient SHALL go from the
start to the end of the drag. A radial gradient SHALL have its center at the start.

#### Scenario: Gradient for the sky
- **WHEN** a user drags from the top of the photo to the horizon with the linear gradient tool
- **THEN** the layer SHALL have its full effect at the top and none below the horizon

### Requirement: Subject Selection by Color

The system SHALL find a subject in a box that the user draws, on the user's machine and
without a trained model. It SHALL compare the colors inside and outside of the box.
Nothing outside of the box SHALL be selected, except for a soft edge. This does not replace
AI Subject Masking.

#### Scenario: Subject with its own colors
- **WHEN** a user draws a box around a rocket in front of the sky
- **THEN** the mask SHALL cover the rocket

#### Scenario: Incomplete selection
- **WHEN** a part of the subject is missing
- **THEN** the user SHALL be able to add another box or brush strokes to the same mask

#### Scenario: Nothing stands out
- **WHEN** the colors in the box do not differ from those around it
- **THEN** the system SHALL say so and leave the layers unchanged
