# Export Spec

Rendering and exporting edited images to various formats, sizes, and destinations.

## Requirements

### Requirement: Export Formats

The system SHALL support exporting to: JPEG, TIFF (8/16-bit), PNG, WebP, AVIF,
DNG, and the original RAW format (copy). JPEG SHALL support quality 1–100 and
progressive encoding.

#### Scenario: Export JPEG
- **WHEN** a user exports an image as JPEG at quality 90
- **THEN** the edit graph SHALL be rendered at full resolution
- **THEN** the output SHALL be encoded as a baseline or progressive JPEG

#### Scenario: Export 16-bit TIFF
- **WHEN** a user exports as 16-bit TIFF
- **THEN** the full dynamic range of the edit SHALL be preserved

### Requirement: Export Resize

The system SHALL support resizing on export by: dimensions (width/height/long
edge/short edge), megapixels, percentage, or preset sizes (e.g. "2048px long
edge for web"). Resampling algorithms SHALL include at minimum: Lanczos,
Bicubic, Bilinear, and Nearest.

#### Scenario: Resize for web
- **WHEN** a user exports with "2048px long edge" and Lanczos resampling
- **THEN** the output SHALL have its longest side at exactly 2048 pixels

### Requirement: Output Sharpening

The system SHALL provide output sharpening applied after resizing, with
presets for "Screen" and "Print" (glossy/matte) and an amount control.

#### Scenario: Sharpen for screen
- **WHEN** a user exports with "Sharpen for Screen" at low amount
- **THEN** the resized image SHALL receive appropriate output sharpening

### Requirement: Color Space Conversion

The system SHALL support exporting in sRGB, Adobe RGB (1998), and ProPhoto RGB
color spaces, with optional ICC profile embedding.

#### Scenario: Export for print lab
- **WHEN** a user exports as Adobe RGB TIFF with embedded profile
- **THEN** the output SHALL be tagged with the Adobe RGB ICC profile

### Requirement: Watermarking

The system SHALL support text and image watermarks with adjustable position
(9-grid + custom offset), opacity, scale, and font selection for text.

#### Scenario: Text watermark
- **WHEN** a user applies a "© 2025 Name" text watermark at bottom-right
- **THEN** the watermark SHALL be rendered onto the exported image
- **THEN** the original and the catalog edit SHALL NOT include the watermark

### Requirement: Metadata Control

The system SHALL allow controlling which metadata is included in exports:
all, none, or custom selection (EXIF, IPTC, XMP, GPS, camera info, etc.).

#### Scenario: Strip GPS on export
- **WHEN** a user exports with "exclude GPS" enabled
- **THEN** the output file SHALL contain no GPS coordinates

### Requirement: Export Presets

The system SHALL support saving export configurations (format, size, quality,
color space, watermark, metadata, destination) as named reusable presets.

#### Scenario: Apply export preset
- **WHEN** a user selects the "Web Gallery" export preset
- **THEN** all associated settings SHALL be applied to the export dialog

### Requirement: Batch Export Queue

Export operations SHALL run as background jobs in a persistent queue with
progress reporting, cancellation, and retry-on-failure.

#### Scenario: Batch export 200 images
- **WHEN** a user exports 200 images with a preset
- **THEN** a queue job SHALL be created
- **THEN** progress SHALL be visible in a status panel
- **THEN** the queue SHALL survive application restart

### Requirement: Export Destination

The system SHALL support exporting to: a chosen folder, a subfolder hierarchy
mirroring the catalog structure, or the same folder as the original.

### Requirement: Non-Destructive Export

Export SHALL NEVER overwrite original files. If an export path collides with
an existing file, the user SHALL be prompted to rename, skip, or overwrite
(the overwrite SHALL only ever target previously exported files, never
originals tracked in the catalog).

#### Scenario: Collision with original
- **WHEN** an export path would overwrite an original image tracked in the catalog
- **THEN** the export SHALL be blocked with an error message
