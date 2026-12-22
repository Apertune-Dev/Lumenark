# Layers Spec Delta

## ADDED Requirements

### Requirement: Edits Inside Groups

Every layer operation SHALL work the same way for layers inside groups: change
settings, rename, move, duplicate, delete, group, and ungroup.

#### Scenario: Move a layer into a group
- **WHEN** a user drags a layer onto a layer inside a group
- **THEN** the layer SHALL move into the group, next to that layer

#### Scenario: Duplicate a group
- **WHEN** a user duplicates a group and changes a layer in the copy
- **THEN** the layers in the original group SHALL be unchanged

#### Scenario: Group layers that are not adjacent
- **WHEN** a user groups several selected layers
- **THEN** the group SHALL take the place of the topmost one
- **THEN** the layers SHALL keep their order

## MODIFIED Requirements

### Requirement: Mask Overlay Visualization

The system SHALL provide a mask overlay mode (typically a red or user-chosen
color at adjustable opacity) showing exactly where a mask is active on the image.
The overlay SHALL come from the same calculation as the rendered mask, and SHALL
also be visible on overexposed areas.

#### Scenario: View mask overlay
- **WHEN** a user holds the mask overlay shortcut while a layer is selected
- **THEN** the mask SHALL be displayed as a colored overlay on the image
