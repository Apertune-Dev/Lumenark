# Masking Spec Delta

## ADDED Requirements

### Requirement: Similarity Brush

The system SHALL provide a brush that selects pixels by how similar their color is to
the color where a stroke starts, in the unedited photo. The mask SHALL select pixels
within the painted area whose color is similar; pixels outside the painted area SHALL
NOT be selected, however similar they are. Hue and saturation SHALL count more than
brightness, as in the color range mask. Strokes on similar colors SHALL share one
component of the mask, and a stroke on another color SHALL NOT change what earlier
strokes select, except in a component that intersects with others. Tolerance and smoothness SHALL stay adjustable after painting, and
the sampled colors SHALL be editable like the colors of a color range mask.

#### Scenario: Two colors in one stroke
- **WHEN** a user starts a stroke on a red jacket and paints over the grey background around it
- **THEN** only the pixels of the jacket within the stroke SHALL be selected

#### Scenario: Another color later
- **WHEN** the user then starts a stroke on the grey background elsewhere
- **THEN** the background within the first stroke SHALL stay unselected

#### Scenario: Back to an earlier color
- **WHEN** a user starts a stroke on a color that has a component already, after painting on others
- **THEN** the stroke SHALL belong to that component, unless a later component removes from it

#### Scenario: Paint and erase in turns
- **WHEN** a mask was painted only with the similarity brush, and a user erases a color that one component selects, and paints it again
- **THEN** both strokes SHALL belong to that component

#### Scenario: Light and shadow
- **WHEN** a user paints over the bright and the shaded side of the same colored object
- **THEN** both sides SHALL be selected, unless the shaded side is nearly black

#### Scenario: Tolerance changed later
- **WHEN** a user raises the tolerance after painting
- **THEN** more pixels within the painted area SHALL be selected, without new strokes

#### Scenario: Colors changed later
- **WHEN** a user adds a color with the eyedropper while holding Shift, or removes one
- **THEN** pixels within the painted area SHALL be selected by the new colors

#### Scenario: Same color in two places
- **WHEN** a photo shows the sampled color inside and outside the painted area
- **THEN** only the pixels inside the painted area SHALL be selected

#### Scenario: Erase
- **WHEN** a user holds Alt when starting a stroke with the similarity brush
- **THEN** the pixels within that stroke that are similar to the color where it starts SHALL be removed from the mask, also where another component of the mask selects them
- **THEN** the same stroke SHALL take back what it painted, with the tolerance that the component has

#### Scenario: Edits below the layer
- **WHEN** a user changes the exposure below a layer with a similarity brush component
- **THEN** the selected pixels SHALL NOT change
