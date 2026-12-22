# Layers Spec

Capture One-style layer-based editing — the primary differentiating paradigm
for Lumenark. Layers are stackable, maskable, groupable, and non-destructive.

## Requirements

### Requirement: Layer Stack

The system SHALL organize all edits as an ordered stack of layers. Each layer
SHALL contain exactly one adjustment operation, an optional mask, an opacity
value, and a blend mode.

#### Scenario: Add adjustment layer
- **WHEN** a user adds a new "Exposure" layer above the background
- **THEN** the layer SHALL appear in the layer stack
- **THEN** its settings SHALL default to neutral (no visible change)

#### Scenario: Reorder layers
- **WHEN** a user drags a layer to a new position in the stack
- **THEN** the render order SHALL update immediately
- **THEN** the visual result SHALL reflect the new order

### Requirement: Layer Types

The system SHALL support the following layer types:

- **Fill layer** — applies an adjustment to the entire image (equivalent to a
  global develop operation, but as a layer)
- **Adjustment layer** — applies an adjustment through a mask
- **Clone/Heal layer** — content-aware clone or heal through a mask
- **Image layer** — overlays another image (for compositing)
- **Text layer** — overlays text (for watermarking workflows)

#### Scenario: Adjustment layer with mask
- **WHEN** a user creates an exposure adjustment layer and paints a brush mask
- **THEN** the exposure adjustment SHALL only affect the painted region

### Requirement: Layer Opacity and Blend Modes

Each layer SHALL have an opacity slider (0–100%) and a blend mode selector
including at minimum: Normal, Multiply, Screen, Overlay, Soft Light, Hard Light,
Color, Luminosity, Hue, Saturation, Difference, and Lighter/Darker Color.
Normal SHALL blend in linear light. All other modes SHALL blend sRGB-encoded values.

#### Scenario: Reduce layer opacity
- **WHEN** a user sets a color grade layer to 50% opacity
- **THEN** the effect SHALL be blended 50% with the layers below

#### Scenario: Neutral Multiply
- **WHEN** a Multiply layer's adjusted result is pure white
- **THEN** the layers below SHALL be unchanged, within the 0-1 range

### Requirement: Layer Groups

The system SHALL support grouping layers into named, collapsible folders.
Groups SHALL have their own opacity and blend mode, applied to the composited
result of their children.

#### Scenario: Group retouching layers
- **WHEN** a user groups three retouching layers into "Portrait Retouch"
- **THEN** the group SHALL be collapsible in the stack
- **THEN** the group opacity SHALL affect all children uniformly

### Requirement: Layer Visibility Toggle

Each layer and group SHALL have a visibility toggle (eye icon) that
non-destructively enables/disables its contribution to the render.

#### Scenario: Toggle layer off
- **WHEN** a user clicks the visibility icon on a layer
- **THEN** the layer SHALL be excluded from rendering
- **THEN** the toggle state SHALL persist in the catalog

### Requirement: Layer Masking

Each layer SHALL support an attached mask that controls where the layer's
adjustment is applied. Mask types SHALL include: brush, linear gradient,
radial gradient, luminance range, color range, and AI-generated masks.
Masks SHALL support add/subtract/intersect boolean operations, inversion,
feathering, and density adjustment.

#### Scenario: Brush mask on layer
- **WHEN** a user paints a brush mask on a sharpening layer
- **THEN** sharpening SHALL only apply where the brush painted white
- **THEN** painting with black SHALL erase the mask in that area

#### Scenario: Invert mask
- **WHEN** a user inverts a layer's mask
- **THEN** the adjustment SHALL apply everywhere the mask was previously absent

### Requirement: Mask Overlay Visualization

The system SHALL provide a mask overlay mode (typically a red or user-chosen
color at adjustable opacity) showing exactly where a mask is active on the image.

#### Scenario: View mask overlay
- **WHEN** a user holds the mask overlay shortcut while a layer is selected
- **THEN** the mask SHALL be displayed as a colored overlay on the image

### Requirement: Background Layer

Every edit graph SHALL have exactly one immutable base layer representing the
RAW decode and base development (default develop settings). This layer SHALL
NOT be deletable but its base settings SHALL be editable.

#### Scenario: Edit base development
- **WHEN** a user changes the base white balance
- **THEN** the change SHALL affect the background layer
- **THEN** all layers above SHALL re-render against the new base

### Requirement: Layer Presets and Templates

The system SHALL support saving individual layers or entire layer stacks as
reusable presets/templates that can be applied to other images.

#### Scenario: Save layer stack as template
- **WHEN** a user saves a 5-layer portrait retouching stack as "Portrait Pro"
- **THEN** applying "Portrait Pro" to another image SHALL recreate the full
  stack with all masks (masks SHALL be re-projected or re-generated)

### Requirement: Layer Rename and Color Coding

Layers SHALL be user-renameable and support color coding for visual
organization in the stack.

#### Scenario: Rename layer
- **WHEN** a user renames a layer from "Layer 3" to "Sky darkening"
- **THEN** the new name SHALL persist and be displayed in the stack

### Requirement: Node Graph View (Power User)

The system SHALL provide an alternative node-graph visualization of the edit
stack, where each layer is a node and masks are edges. The node view SHALL be
a representation of the same underlying data as the stack view — edits in one
view SHALL be reflected in the other.

#### Scenario: Edit in node view
- **WHEN** a user reconnects a mask output to a different layer in node view
- **THEN** the layer stack view SHALL update to reflect the new mask assignment

### Requirement: Non-Destructive Guarantee for Layers

No layer operation SHALL ever modify the original image file. All layer data
SHALL be stored in the catalog and optionally in XMP sidecars.

#### Scenario: Original file integrity
- **WHEN** a user creates 20 layers with complex masks and exports the image
- **THEN** the original RAW file SHALL remain byte-identical
