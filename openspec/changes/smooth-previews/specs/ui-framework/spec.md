# UI Framework Spec Delta

## ADDED Requirements

### Requirement: Previews Without a Graphics Card

Previews, histograms, and thumbnails of layers that the CPU calculates SHALL not block the window.
The earlier picture of the same photo SHALL stay visible until the new one is ready.

#### Scenario: Move a slider
- **WHEN** a user moves a slider and rendering takes long
- **THEN** the slider SHALL follow the pointer without waiting
- **THEN** a coarse preview SHALL follow the changes, and a sharp one SHALL replace it afterwards

#### Scenario: Zoom
- **WHEN** a user zooms before a new preview is ready
- **THEN** the earlier picture SHALL be enlarged or reduced at once

#### Scenario: Open another photo
- **WHEN** another photo is opened
- **THEN** the picture of the photo before SHALL not be shown for it
