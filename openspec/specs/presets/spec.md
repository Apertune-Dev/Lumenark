# Presets Spec

Reusable edit presets, profiles, and layer stack templates.

## Requirements

### Requirement: Develop Presets

The system SHALL support saving any combination of develop settings (global
adjustments and/or layer stacks) as a named, reusable preset.

#### Scenario: Save preset
- **WHEN** a user saves the current edit state as preset "Warm Portrait"
- **THEN** the preset SHALL capture all develop settings and layer structure
- **THEN** the preset SHALL appear in the presets panel

### Requirement: Apply Preset

The system SHALL support applying presets to single images or batch selections.
Applying a preset SHALL be a single undoable operation.

#### Scenario: Batch apply preset
- **WHEN** a user selects 50 images and applies preset "Warm Portrait"
- **THEN** all 50 images SHALL receive the preset settings
- **THEN** the operation SHALL be undoable per-image or as a batch

### Requirement: Partial Presets

The system SHALL support creating presets that capture only a subset of
settings (e.g. only color grading, only sharpening). When applying a partial
preset, only the captured settings SHALL be modified.

#### Scenario: Color-only preset
- **WHEN** a user applies a preset that only contains color grading settings
- **THEN** exposure, geometry, and detail settings SHALL remain unchanged

### Requirement: Preset Categories and Organization

Presets SHALL be organizable into user-defined categories/folders and SHALL
support import and export as files for sharing.

#### Scenario: Export preset for sharing
- **WHEN** a user exports a preset as a `.lumpreset` file
- **THEN** another user SHALL be able to import it
- **THEN** compatible settings SHALL be applied; incompatible ones SHALL be
  reported

### Requirement: Layer Stack Templates

The system SHALL support saving entire layer stacks (including layer types,
order, masks, opacity, and blend modes) as templates that recreate the full
stack on another image.

#### Scenario: Apply stack template
- **WHEN** a user applies a layer stack template to a new image
- **THEN** the full layer hierarchy SHALL be recreated
- **THEN** masks SHALL be re-projected onto the new image or flagged for
  manual adjustment if projection fails

### Requirement: Camera/Input Profiles

The system SHALL support camera-specific input profiles that correct for
camera color response, applied at the base layer of the edit graph.

#### Scenario: Camera profile
- **WHEN** a user imports images from a supported camera
- **THEN** the matching input profile SHALL be applied automatically at the
  base layer

### Requirement: Creative Look Profiles

The system SHALL support creative look profiles (film emulations, stylistic
grades) that can be layered on top of technical corrections.

### Requirement: Preset Versioning

Presets SHALL support versioning. Updating a preset SHALL NOT retroactively
change images that already had the old version applied.

#### Scenario: Update preset
- **WHEN** a user updates preset "Warm Portrait" from v1 to v2
- **THEN** images edited with v1 SHALL retain v1 settings
- **THEN** newly applied instances SHALL use v2
