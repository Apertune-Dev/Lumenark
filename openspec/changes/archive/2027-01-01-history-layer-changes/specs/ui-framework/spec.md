# UI Framework Spec Changes

## MODIFIED Requirements

### Requirement: Names of History Steps

The history SHALL say what each step changed. For a step that changed one layer, it SHALL name the layer and what changed
about it: its adjustments with the same names as for the whole photo, its mask, opacity, blend mode, visibility, name, color
tag, or effect. More than two changes SHALL be counted instead of listed.

#### Scenario: Change the exposure
- **WHEN** a user changes the exposure of a photo
- **THEN** the new step SHALL be called "Exposure"

#### Scenario: Change the colors of a layer
- **WHEN** a user changes the saturation of the layer "Sky", which has a mask
- **THEN** the new step SHALL be called "“Sky”: Color"

#### Scenario: Paint on the mask of a layer
- **WHEN** a user paints on the mask of the layer "Sky"
- **THEN** the new step SHALL be called "“Sky”: Mask"

#### Scenario: Change a layer after undoing
- **WHEN** a user changes the color of a layer, undoes that, and changes its exposure
- **THEN** the new step SHALL only name the exposure

#### Scenario: Change a layer that came back
- **WHEN** a user deletes a layer, undoes that, and changes its color
- **THEN** the new step SHALL name the color of the layer, and SHALL NOT say that the layer was added

#### Scenario: Delete a layer
- **WHEN** a user adds a layer, and deletes it again
- **THEN** the new step SHALL say that the layer was deleted, although the photo was the same before, unless it has no edits
  then
