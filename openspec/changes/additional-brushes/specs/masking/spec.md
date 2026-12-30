# Masking Spec Delta

## ADDED Requirements

### Requirement: Edge-Aware Brush

The system SHALL provide a brush whose painted region stops at strong edges of the
unedited photo. The region SHALL NOT cross a place where brightness or color changes
strongly, and SHALL NOT reach beyond the area the round brush would cover. How strong
a change must be to stop the brush SHALL be adjustable, and so SHALL how gradually the
region ends at an edge. The brush SHALL work on the user's machine, without a network
connection, a download, or a provider that the user has to configure. The region SHALL
be computed from the unedited photo, and the stroke and its settings SHALL be stored
with it, so that the region can be computed again.

#### Scenario: Paint across a boundary
- **WHEN** a user paints with the edge-aware brush over the line between a bright sky and a dark roof
- **THEN** the region SHALL cover the sky part of the stroke and SHALL stop at the roof line
- **THEN** the part of the stroke over the roof SHALL NOT be selected

#### Scenario: No edge nearby
- **WHEN** a user paints where the photo has no strong edges
- **THEN** the region SHALL be the area of the round brush

#### Scenario: Weaker edges stop the brush
- **WHEN** a user lowers the strength of change that stops the brush
- **THEN** weaker edges SHALL stop the region as well

#### Scenario: Edits below the layer
- **WHEN** a user changes the exposure below a layer with an edge-aware region
- **THEN** the region SHALL NOT change

#### Scenario: Erase
- **WHEN** a user holds Alt when starting a stroke with the edge-aware brush
- **THEN** the edge-limited region of that stroke SHALL be removed from the mask

#### Scenario: Settings changed later
- **WHEN** a user changes the edge settings of a finished edge-aware component
- **THEN** the region SHALL be computed again from its stored stroke

#### Scenario: Same edits for another photo
- **WHEN** a layer template with an edge-aware region is used in another photo
- **THEN** the system SHALL compute the region again from the stored stroke in that photo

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
