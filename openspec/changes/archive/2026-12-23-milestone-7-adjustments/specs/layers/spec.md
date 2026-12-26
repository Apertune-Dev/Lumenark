# Layers Spec Delta

## MODIFIED Requirements

### Requirement: Layer Stack

The system SHALL organize all edits as an ordered stack of layers above the
background. Each layer SHALL contain any number of different adjustments of its own, an
optional mask, an opacity value, and a blend mode. The adjustments of a layer SHALL
be independent of other layers and of the background. A layer SHALL contain each
kind of adjustment at most once.

#### Scenario: Add adjustment layer
- **WHEN** a user adds a new "Light" layer above the background
- **THEN** the layer SHALL appear in the layer stack
- **THEN** it SHALL contain only this adjustment
- **THEN** its settings SHALL default to neutral (no visible change)

#### Scenario: Combine adjustments in a layer
- **WHEN** a user adds "White Balance" to a masked layer with "Light"
- **THEN** both SHALL apply through the same mask, opacity, and blend mode
- **THEN** other layers SHALL NOT change

#### Scenario: Remove an adjustment from a layer
- **WHEN** a user removes one of several adjustments
- **THEN** the others SHALL keep their values

#### Scenario: Reorder layers
- **WHEN** a user drags a layer to a new position in the stack
- **THEN** the render order SHALL update immediately
- **THEN** the visual result SHALL reflect the new order
