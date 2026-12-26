# Layers Spec

## Purpose

Capture One-style layer-based editing — the primary differentiating paradigm
for Lumenark. Layers are stackable, maskable, groupable, and non-destructive.

## Requirements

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
- **Image layer** — overlays another image (for compositing)
- **Text layer** — overlays text (for watermarking workflows)

Clone and heal SHALL NOT be layers. They repair the photo below all layers.

#### Scenario: Adjustment layer with mask
- **WHEN** a user creates a layer, paints a brush mask, and changes its exposure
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
The overlay SHALL come from the same calculation as the rendered mask, and SHALL
also be visible on overexposed areas.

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

The system SHALL support saving individual layers or entire layer stacks as reusable templates that
can be applied to other images. Applying one SHALL add its layers above the existing ones as a single
step that can be undone.

#### Scenario: Save layer stack as template
- **WHEN** a user saves a 5-layer portrait retouching stack as "Portrait Pro"
- **THEN** applying "Portrait Pro" to another image SHALL recreate the full
  stack with all masks (masks SHALL be re-projected or re-generated)

#### Scenario: Save some layers
- **WHEN** a user selects layers and saves only these as a template
- **THEN** the template SHALL contain them with their masks, and groups with their content

#### Scenario: Several photos
- **WHEN** a user applies a template to several selected photos in the Library
- **THEN** its layers SHALL be added to each of them, as a step of its history
- **THEN** the system SHALL tell how many photos have masks to check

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

### Requirement: Non-Destructive Guarantee for Layers

No layer operation SHALL ever modify the original image file. All layer data
SHALL be stored in the catalog and optionally in XMP sidecars.

#### Scenario: Original file integrity
- **WHEN** a user creates 20 layers with complex masks and exports the image
- **THEN** the original RAW file SHALL remain byte-identical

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

### Requirement: Visible Area of New Layers

The system SHALL show the mask of the selected layer while the layer has no changes,
because its area could not be seen otherwise.

#### Scenario: Paint on a new layer
- **WHEN** a user paints on a layer without any changes
- **THEN** the painted area SHALL be colored
- **THEN** the color SHALL disappear with the first adjustment, unless the user turned on the
  mask overlay
