# Export Spec Changes

## MODIFIED Requirements

### Requirement: Watermarking

The system SHALL support text and image watermarks with adjustable position
(9-grid + custom offset), opacity, scale, and font selection for text.

This change adds a global watermark in the application Settings, applied to
every export. A project watermark overrides the global one.

#### Scenario: Global watermark
- **WHEN** a user enables a global watermark in Settings and exports a photo
- **THEN** the watermark SHALL be rendered onto the exported image

#### Scenario: Project overrides global
- **WHEN** a user exports within a project that has its own watermark, and a
  global watermark is also configured
- **THEN** the project watermark SHALL be rendered, not the global one

#### Scenario: No watermark
- **WHEN** a user exports and neither the project nor the global settings
  have a watermark enabled
- **THEN** the exported image SHALL have no watermark
