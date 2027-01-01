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
with it, so that the region can be computed again. The place where a stroke starts SHALL decide
on which side of an edge it stays.

#### Scenario: Paint across a boundary
- **WHEN** a user paints with the edge-aware brush over the line between a bright sky and a dark roof
- **THEN** the region SHALL cover the sky part of the stroke and SHALL stop at the roof line
- **THEN** the part of the stroke over the roof SHALL NOT be selected

#### Scenario: Paint on the other side
- **WHEN** the same stroke starts on the roof instead
- **THEN** the region SHALL cover the roof part of the stroke and SHALL NOT cover the sky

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
- **THEN** the edge-limited region of that stroke SHALL be removed from the mask, also where another area of the mask selects it

#### Scenario: Settings changed later
- **WHEN** a user changes the edge settings of a finished edge-aware component
- **THEN** the region SHALL be computed again from its stored stroke

#### Scenario: Painting goes on
- **WHEN** the region of a stroke is not computed yet
- **THEN** the user SHALL be able to continue painting
- **THEN** one undo SHALL remove the whole stroke with its region

#### Scenario: Same edits for another photo
- **WHEN** a layer template with an edge-aware region is used in another photo
- **THEN** the system SHALL compute the region again from the stored stroke in that photo
