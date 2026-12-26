## MODIFIED Requirements

### Requirement: Node Graph View (Power User)

The system SHALL provide an alternative node-graph visualization of the edit
stack, where each layer is a node and masks are edges. The node view SHALL be
a representation of the same underlying data as the stack view — edits in one
view SHALL be reflected in the other. A mask SHALL have a node that shows its
kind, and the edge from there SHALL lead to its layer.

#### Scenario: Edit in node view
- **WHEN** a user reconnects a mask output to a different layer in node view
- **THEN** the layer stack view SHALL update to reflect the new mask assignment

#### Scenario: The other layer has a mask
- **WHEN** a user reconnects a mask to a layer that already has one
- **THEN** both layers SHALL exchange their masks
- **THEN** one undo step SHALL restore both

#### Scenario: Groups
- **WHEN** the stack contains a group
- **THEN** its node SHALL contain the nodes of its layers
