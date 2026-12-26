# Export Spec Changes

## MODIFIED Requirements

### Requirement: Watermarking

The system SHALL support text and image watermarks with adjustable position
(9-grid + custom offset), opacity, scale, and font selection for text.

This change implements the text-watermark portion: a bundled Roboto Regular
font (Apache-2.0), 9-grid position, scale relative to image width, opacity,
and white/black color. Image watermarks, custom offsets, and font selection
remain deferred.

#### Scenario: Text watermark
- **WHEN** a user applies a "© 2025 Name" text watermark at bottom-right
- **THEN** the watermark SHALL be rendered onto the exported image
- **THEN** the original and the catalog edit SHALL NOT include the watermark

#### Scenario: Project watermark on export
- **WHEN** a user exports while a place inside a project is selected, and the
  project has a watermark configured
- **THEN** the watermark SHALL be rendered onto the exported image
- **THEN** exports outside any project SHALL have no watermark

#### Scenario: Watermark configuration
- **WHEN** a user edits a project's watermark in the project settings dialog
- **THEN** they SHALL be able to set the text, 9-grid position, scale,
  opacity, and color (white or black)
