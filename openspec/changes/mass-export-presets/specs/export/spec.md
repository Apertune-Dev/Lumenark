# Delta: Export Spec

## MODIFIED Requirements

### Requirement: Export Formats

The system SHALL support exporting to: JPEG, TIFF (8/16-bit), PNG, WebP, AVIF,
DNG, and the original RAW format (copy). JPEG SHALL support quality 1–100 and
progressive encoding. WebP SHALL support lossy quality 1–100 and lossless mode.
DNG export SHALL copy the original RAW file when the source is a RAW format.

#### Scenario: Export WebP
- **WHEN** a user exports an image as WebP at quality 80
- **THEN** the edit graph SHALL be rendered at full resolution
- **THEN** the output SHALL be encoded as a lossy WebP file

#### Scenario: Export DNG from RAW source
- **WHEN** a user exports a RAW photo as DNG
- **THEN** the original RAW file SHALL be copied to the destination with a .dng extension
- **THEN** the file content SHALL be identical to the original

#### Scenario: Export DNG from non-RAW source
- **WHEN** a user exports a JPEG photo as DNG
- **THEN** the export SHALL fail with an error explaining that DNG requires a RAW source

### Requirement: Export Presets

The system SHALL provide built-in export presets combining format, quality,
resize, and color space settings for common use cases. Presets SHALL include
at minimum: Instagram (1080px JPEG q80 sRGB), Web (2048px JPEG q85 sRGB),
Web WebP (2048px WebP q80 sRGB), Print (full-res TIFF 16-bit Adobe RGB),
and Email (1024px JPEG q75 sRGB).

#### Scenario: Apply Instagram preset
- **WHEN** a user selects the "Instagram" export preset
- **THEN** the export SHALL use JPEG format at quality 80
- **THEN** the output SHALL be resized to 1080px on the long edge
- **THEN** the color space SHALL be sRGB

### Requirement: Export Resize

The system SHALL support resizing on export by: dimensions (width/height/long
edge/short edge), megapixels, percentage, or preset sizes. Resampling
algorithms SHALL include at minimum: Lanczos, Bicubic, Bilinear, and Nearest.
Resize SHALL be applied in linear light before color space conversion.

#### Scenario: Resize for web
- **WHEN** a user exports with "2048px long edge" and Lanczos resampling
- **THEN** the output SHALL have its longest side at exactly 2048 pixels

### Requirement: Batch Export

The system SHALL support exporting multiple selected photos from the Library
module to a chosen destination folder using a selected preset. Each photo
SHALL be exported as a background task with progress reporting.

#### Scenario: Mass export selected photos
- **WHEN** a user selects 10 photos in the Library and chooses Export with
  the "Web" preset to a folder
- **THEN** all 10 photos SHALL be exported as 2048px JPEG q85 sRGB files
- **THEN** progress SHALL be visible in the status bar
- **THEN** existing files SHALL be handled according to the overwrite policy
