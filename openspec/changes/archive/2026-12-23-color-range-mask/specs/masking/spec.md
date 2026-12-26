## MODIFIED Requirements

### Requirement: Color Range Mask

The system SHALL provide a color range mask using an eyedropper to sample one or more colors, with
adjustable tolerance and smoothness. Hue and saturation SHALL count more than brightness.

#### Scenario: Select skin tones
- **WHEN** a user samples a skin tone with the color range eyedropper and
  adjusts tolerance
- **THEN** pixels within the tolerance SHALL be selected for the mask

#### Scenario: Object in light and shadow
- **WHEN** a user samples the bright side of a colored object
- **THEN** its shaded side SHALL be selected as well, unless it is nearly black

#### Scenario: Add a color
- **WHEN** a user clicks on another color while holding Shift
- **THEN** pixels similar to either color SHALL be selected

### Requirement: Mask Refinement

The system SHALL provide feather and density/opacity controls for refining any mask after creation,
and edge smoothness for masks with luminance or color ranges.

#### Scenario: Feather a mask edge
- **WHEN** a user increases the feather slider on a brush mask
- **THEN** the mask edge SHALL become progressively softer

#### Scenario: Range in a noisy photo
- **WHEN** a user increases the edge smoothness of a mask with a color range
- **THEN** noise and fine texture SHALL no longer make holes in the mask
- **THEN** the photo itself SHALL NOT become smoother
