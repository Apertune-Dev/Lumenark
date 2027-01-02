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

#### Scenario: Size in megapixels
- **WHEN** a user chooses megapixels, enters 2.5, and exports photos with different proportions
- **THEN** each photo SHALL have 2.5 million pixels, as close as whole pixels allow, and keep its proportions
- **THEN** photos with fewer pixels SHALL NOT be enlarged unless **Enlarge with AI** is on
- **THEN** export presets SHALL keep the size
