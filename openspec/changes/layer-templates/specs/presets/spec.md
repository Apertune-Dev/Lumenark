## MODIFIED Requirements

### Requirement: Layer Stack Templates

The system SHALL support saving entire layer stacks (including layer types,
order, masks, opacity, and blend modes) as templates that recreate the full
stack on another image. Templates SHALL be renameable, deletable, and part of backups.

#### Scenario: Apply stack template
- **WHEN** a user applies a layer stack template to a new image
- **THEN** the full layer hierarchy SHALL be recreated
- **THEN** masks SHALL be re-projected onto the new image or flagged for
  manual adjustment if projection fails

#### Scenario: Photo with another shape
- **WHEN** a template with a radial gradient is applied to a photo with another shape, or one that was turned
- **THEN** the gradient SHALL be at the same part of the photo as the user sees it
- **THEN** it SHALL keep its proportions

#### Scenario: Painted masks
- **WHEN** a layer of the template has a painted mask
- **THEN** the layer SHALL be marked, so that the user checks whether the mask fits

#### Scenario: Subjects
- **WHEN** a layer of the template has a subject mask
- **THEN** the system SHALL search for the subject again in the new photo, and mark the layer
- **THEN** the layer SHALL be hidden if there is none
