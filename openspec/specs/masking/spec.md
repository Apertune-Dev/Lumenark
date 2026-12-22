# Masking Spec

Manual and AI-assisted masking tools for local adjustments. Complements the
Layers spec — masks are attached to layers but defined here.

## Requirements

### Requirement: Brush Mask

The system SHALL provide a paintbrush mask tool with adjustable size, feather,
flow, and density. The brush SHALL support add and erase modes and pressure
sensitivity on tablet input devices.

#### Scenario: Paint mask
- **WHEN** a user paints with the brush mask tool
- **THEN** the masked region SHALL be updated in real time
- **THEN** feathering SHALL create a soft edge transition

### Requirement: Linear Gradient Mask

The system SHALL provide a linear gradient mask draggable across the image with
adjustable angle, position, and feathering.

#### Scenario: Darken sky with gradient
- **WHEN** a user drags a linear gradient from the top of the image downward
  on an exposure layer
- **THEN** the exposure adjustment SHALL fade smoothly from full at the top
  to zero at the gradient endpoint

### Requirement: Radial Gradient Mask

The system SHALL provide a radial (elliptical) gradient mask with adjustable
center, size, rotation, and feathering.

#### Scenario: Vignette with radial mask
- **WHEN** a user creates an inverted radial gradient mask on a darkening layer
- **THEN** the corners SHALL darken with a smooth circular falloff

### Requirement: Luminance Range Mask

The system SHALL provide a luminance range mask that selects pixels within a
specified brightness range, with adjustable range bounds and smoothness.

#### Scenario: Isolate highlights
- **WHEN** a user sets a luminance range mask to select only the brightest 10%
  of pixels
- **THEN** the attached layer SHALL only affect those highlight pixels

### Requirement: Color Range Mask

The system SHALL provide a color range mask using an eyedropper to sample a
color, with adjustable tolerance, and a refine slider.

#### Scenario: Select skin tones
- **WHEN** a user samples a skin tone with the color range eyedropper and
  adjusts tolerance
- **THEN** pixels within the tolerance SHALL be selected for the mask

### Requirement: Mask Boolean Operations

The system SHALL support combining masks with add, subtract, and intersect
operations, allowing complex mask constructions from simple primitives.

#### Scenario: Subtract from mask
- **WHEN** a user has a radial gradient mask and subtracts a brush stroke
- **THEN** the brushed area SHALL be removed from the mask

### Requirement: Mask Refinement

The system SHALL provide feather, edge smoothness, and density/opacity controls
for refining any mask after creation.

#### Scenario: Feather a mask edge
- **WHEN** a user increases the feather slider on a brush mask
- **THEN** the mask edge SHALL become progressively softer

### Requirement: AI Subject Masking

The system SHALL provide AI-powered subject detection that generates a mask
around detected people or prominent subjects. This SHALL route through the
AI provider system (see `ai-integration` spec).

#### Scenario: Auto-detect subject
- **WHEN** a user clicks "Select Subject" on a portrait photo
- **THEN** an AI provider SHALL generate a subject mask
- **THEN** the mask SHALL be editable like any manual mask
- **THEN** the provider used SHALL be logged in the operation history

### Requirement: AI Sky Masking

The system SHALL provide AI-powered sky detection that generates a mask covering
sky regions in landscape photos.

#### Scenario: Replace sky
- **WHEN** a user clicks "Select Sky" on a landscape photo
- **THEN** an AI provider SHALL generate a sky mask
- **THEN** the mask SHALL be refinable with brush add/subtract

### Requirement: AI Background Masking

The system SHALL provide AI-powered background detection that generates a mask
covering everything except the main subject.

### Requirement: Mask as Layer Attachment

Masks SHALL NOT exist independently — every mask SHALL be attached to exactly
one layer. Deleting a layer SHALL also delete its mask (with undo support).

#### Scenario: Delete layer with mask
- **WHEN** a user deletes a layer that has a complex mask
- **THEN** both the layer and its mask SHALL be removed
- **THEN** the operation SHALL be undoable as a single step

### Requirement: Resolution-Independent Masks

Masks SHALL be defined relative to the full image, so that previews and exports
show the same masked area at any size.

#### Scenario: Export a masked edit
- **WHEN** a user exports an image with a linear gradient mask
- **THEN** the gradient SHALL cover the same part of the image as in the preview

### Requirement: Stable Range Masks

Luminance and color range masks SHALL be calculated from the unedited image.

#### Scenario: Edit below a range mask
- **WHEN** a user changes the base exposure below a luminance-masked layer
- **THEN** the area selected by the mask SHALL NOT change
