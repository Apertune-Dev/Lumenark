## ADDED Requirements

### Requirement: Matching Renderers

The GPU and CPU renderers SHALL produce the same image from the same edit graph,
within 1/255 per channel in 8-bit sRGB output at full resolution, and within 2/255
in reduced previews.

#### Scenario: Export without a GPU
- **WHEN** the same edit is exported once on the GPU and once on the CPU
- **THEN** no channel of any pixel SHALL differ by more than 1/255 before encoding

### Requirement: Screen-Resolution Preview

Previews SHALL be rendered only for the visible part of the image, at the
resolution at which it is displayed.

#### Scenario: Zoom to 100%
- **WHEN** a user zooms a 50 MP image to 100%
- **THEN** the visible part SHALL be rendered from full-resolution pixels
- **THEN** parts outside the view SHALL NOT be rendered

## MODIFIED Requirements

### Requirement: CPU Fallback

When no compatible GPU is available or a GPU operation fails, the system SHALL
fall back to CPU-based processing on multiple threads.

#### Scenario: No GPU available
- **WHEN** no compatible GPU is detected, or only a software adapter
- **THEN** the system SHALL use CPU-based processing
- **THEN** a notification SHALL inform the user that GPU acceleration is unavailable
- **THEN** all features SHALL remain functional (at reduced performance)

#### Scenario: GPU failure during operation
- **WHEN** a GPU compute shader or memory allocation fails
- **THEN** the current operation SHALL complete on the CPU without data loss
- **THEN** the user SHALL be notified of the fallback

#### Scenario: GPU device lost
- **WHEN** the GPU device is lost while the application is running
- **THEN** all edits SHALL be saved to the catalog
- **THEN** the user SHALL be asked to restart, if the system can still show a dialog
