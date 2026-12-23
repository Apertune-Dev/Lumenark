# Layers Spec Delta

## MODIFIED Requirements

### Requirement: Layer Stack

The system SHALL organize all edits as an ordered stack of layers. Each layer SHALL
contain all adjustments that the background has, an optional mask, an opacity value,
and a blend mode.

#### Scenario: Add a layer
- **WHEN** a user adds a layer
- **THEN** they SHALL choose its area: the whole photo, brush, linear gradient, radial gradient,
  brightness range, or subject
- **THEN** all its adjustments SHALL be neutral (no visible change)

#### Scenario: Several adjustments in one layer
- **WHEN** a user changes exposure, white balance, and a curve of the selected layer
- **THEN** all of them SHALL apply to the area of this layer only

#### Scenario: Reorder layers
- **WHEN** a user drags a layer to a new position in the stack
- **THEN** the render order SHALL update immediately
- **THEN** the visual result SHALL reflect the new order

### Requirement: Layer Types

The system SHALL support the following layer types:

- **Adjustment layer** — applies its adjustments to the entire image, or through a mask
- **Clone/Heal layer** — content-aware clone or heal through a mask
- **Image layer** — overlays another image (for compositing)
- **Text layer** — overlays text (for watermarking workflows)

#### Scenario: Adjustment layer with mask
- **WHEN** a user creates a layer, paints a brush mask, and changes its exposure
- **THEN** the exposure adjustment SHALL only affect the painted region

## ADDED Requirements

### Requirement: Visible Area of New Layers

The system SHALL show the mask of the selected layer while the layer has no changes,
because its area could not be seen otherwise.

#### Scenario: Paint on a new layer
- **WHEN** a user paints on a layer without any changes
- **THEN** the painted area SHALL be colored
- **THEN** the color SHALL disappear with the first adjustment, unless the user turned on the
  mask overlay
