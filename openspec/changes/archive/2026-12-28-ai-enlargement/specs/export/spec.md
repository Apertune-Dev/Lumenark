# Export Spec Changes

## MODIFIED Requirements

### Requirement: Export Resize

The system SHALL support resizing on export by: dimensions (width/height/long
edge/short edge), megapixels, percentage, or preset sizes. Resampling
algorithms SHALL include at minimum: Lanczos, Bicubic, Bilinear, and Nearest.
Resize SHALL be applied in linear light before color space conversion.

#### Scenario: Resize for web
- **WHEN** a user exports with "2048px long edge" and Lanczos resampling
- **THEN** the output SHALL have its longest side at exactly 2048 pixels

#### Scenario: Own size
- **WHEN** a user chooses the long edge, the width, the height, or a percentage, and enters a number
- **THEN** photos SHALL be exported with that size and their proportions, and smaller ones SHALL NOT be enlarged unless **Enlarge with AI** is on
- **THEN** export presets SHALL keep the size

## ADDED Requirements

### Requirement: Enlargement in Exports

The system SHALL offer to enlarge exported photos that are smaller than the chosen size with a neural network, to at most four times
the width and height. It SHALL be off by default. It SHALL happen after all edits and the crop, and before output sharpening and the watermark. It SHALL
NOT change the edits, the original, or the library. Export presets SHALL keep the choice.

#### Scenario: Twice the size
- **WHEN** a user turns on **Enlarge with AI**, chooses 200%, and exports a photo
- **THEN** the file SHALL have twice the width and height of the edited photo, with more details than interpolation gives

#### Scenario: Photo that is large enough
- **WHEN** the edited photo is at least as large as the chosen size
- **THEN** it SHALL be exported like without **Enlarge with AI**

#### Scenario: Too large
- **WHEN** the enlarged photo would have more than 400 million pixels, or a side that is too long for the file format
- **THEN** the export of this photo SHALL fail with a message about its size before the enlargement starts

#### Scenario: Stopping
- **WHEN** a user cancels the export while a photo is enlarged
- **THEN** the export SHALL stop soon without a file for this photo, which SHALL be shown as not exported
