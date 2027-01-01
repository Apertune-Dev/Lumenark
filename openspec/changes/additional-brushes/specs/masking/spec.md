# Masking Spec Delta

## ADDED Requirements

### Requirement: Similarity Brush

The system SHALL provide a brush that selects pixels by how similar their color is to
the colors under the stroke. While painting, the brush SHALL sample the colors under
it in the unedited photo. The mask SHALL select pixels within the painted area whose
color is similar to a sampled color; pixels outside the painted area SHALL NOT be
selected, however similar they are. Hue and saturation SHALL count more than
brightness, as in the color range mask. Tolerance and smoothness SHALL stay adjustable
after painting, and the sampled colors SHALL be editable like the colors of a color
range mask.

#### Scenario: Two colors in one stroke
- **WHEN** a user paints over a red jacket and the grey background around it
- **THEN** only the pixels of the jacket within the stroke SHALL be selected

#### Scenario: Light and shadow
- **WHEN** a user paints over the bright and the shaded side of the same colored object
- **THEN** both sides SHALL be selected, unless the shaded side is nearly black

#### Scenario: Tolerance changed later
- **WHEN** a user raises the tolerance after painting
- **THEN** more pixels within the painted area SHALL be selected, without new strokes

#### Scenario: Same color in two places
- **WHEN** a photo shows the sampled color inside and outside the painted area
- **THEN** only the pixels inside the painted area SHALL be selected

#### Scenario: Erase
- **WHEN** a user holds Alt when starting a stroke with the similarity brush
- **THEN** the similar pixels within that stroke SHALL be removed from the mask

#### Scenario: Edits below the layer
- **WHEN** a user changes the exposure below a layer with a similarity brush component
- **THEN** the selected pixels SHALL NOT change
