## ADDED Requirements

### Requirement: Resolution-Independent Masks

Masks SHALL be defined relative to the full image, so that previews and exports
show the same masked area at any size.

#### Scenario: Export a masked edit
- **WHEN** a user exports an image with a linear gradient mask
- **THEN** the gradient SHALL cover the same part of the image as in the preview

### Requirement: Stable Range Masks

Luminance and color range masks SHALL be calculated from the unedited image.

#### Scenario: Edit below a range mask
- **WHEN** a user changes the base exposure below a luminance-masked layer
- **THEN** the area selected by the mask SHALL NOT change
