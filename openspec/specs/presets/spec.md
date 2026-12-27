# Presets Spec

## Purpose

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

### Requirement: Camera/Input Profiles

The system SHALL support camera-specific input profiles that correct for
camera color response, applied to RAW photos before all other edits. It SHALL
offer built-in profiles with different contrast, the profile that is stored in
a photo, and imported DNG camera profiles (`.dcp`).

#### Scenario: Camera profile
- **WHEN** a user imports images from a supported camera
- **THEN** the matching input profile SHALL be applied automatically at the
  base layer

#### Scenario: Import a profile
- **WHEN** a user imports a profile for a camera that has no default yet
- **THEN** it SHALL become the default for new photos of this camera, and photos in the library SHALL NOT change

#### Scenario: Choose the default
- **WHEN** a user chooses a profile and turns on its use for new photos
- **THEN** new photos of the same camera SHALL start with it, however they are added

#### Scenario: Another camera
- **WHEN** a photo is from a camera that an imported profile is not made for
- **THEN** the profile SHALL NOT be offered

#### Scenario: Highlights
- **WHEN** a profile is used for a photo with light above white
- **THEN** lower exposure SHALL still show details there

### Requirement: Camera Profiles from a Color Chart

The system SHALL make a DNG camera profile (`.dcp`) from a RAW photo of a color chart with the 24 classic patches, such
as the one in the Calibrite ColorChecker Passport Photo 2.

#### Scenario: Find the chart
- **WHEN** a user starts the tool with a photo of a chart
- **THEN** the system SHALL look for the chart in the background and show its patches on the photo

#### Scenario: Not found
- **WHEN** no chart is found, or in the wrong place
- **THEN** the user SHALL be able to move its corners, starting at any corner of the chart

#### Scenario: Colors that cannot be used
- **WHEN** patches are too bright or too dark, or are not those of a chart
- **THEN** the system SHALL say why and SHALL NOT make a profile

#### Scenario: Differences
- **WHEN** the chart was measured
- **THEN** the system SHALL show the average color difference that the photo has without and with the profile, and warn if the white
  balance of the camera makes the profile less exact

#### Scenario: Make the profile
- **WHEN** the user makes the profile
- **THEN** it SHALL be stored with the imported ones and used for the photo in one step that can be undone, and new photos SHALL
  NOT use it unless the user chooses that

#### Scenario: White balance and exposure
- **WHEN** the user chose to set them
- **THEN** the gray patches SHALL become gray and get the light that they reflect

### Requirement: Creative Look Profiles

The system SHALL support creative look profiles (film emulations, stylistic
grades) that can be layered on top of technical corrections. It SHALL come
with looks for color, film, cinema, and black and white, and import color
tables (`.cube`).

#### Scenario: Choose a look
- **WHEN** a user opens the looks
- **THEN** the system SHALL show the open photo with each of them, including its other edits
- **WHEN** the user chooses one
- **THEN** all other edits SHALL stay as they are, and undo SHALL remove the look

#### Scenario: Amount
- **WHEN** a user changes the amount of a look
- **THEN** the photo SHALL be mixed with the one without the look

#### Scenario: Copy
- **WHEN** a user copies adjustments or saves a preset of a photo with a look
- **THEN** the look SHALL be included

#### Scenario: Unusable file
- **WHEN** a file is damaged or has an unsupported format
- **THEN** it SHALL NOT be imported, and the user SHALL see the reason

#### Scenario: Missing file
- **WHEN** a photo needs an imported file that does not exist
- **THEN** it SHALL be shown without it and with a warning, and exporting it SHALL fail with the reason

#### Scenario: Remove
- **WHEN** a user removes an imported look or profile from the list
- **THEN** photos that use it SHALL stay as they are

### Requirement: Preset Versioning

Presets SHALL support versioning. Updating a preset SHALL NOT retroactively
change images that already had the old version applied.

#### Scenario: Update preset
- **WHEN** a user updates preset "Warm Portrait" from v1 to v2
- **THEN** images edited with v1 SHALL retain v1 settings
- **THEN** newly applied instances SHALL use v2

### Requirement: Copy and Paste Adjustments

The system SHALL support copying develop adjustments from one photo and
pasting them onto another photo or a batch of selected photos. Users SHALL
be able to copy all adjustments or select specific categories (white
balance, light, curves, color, sharpening, noise reduction). Pasting SHALL
be a single undoable operation per photo.

#### Scenario: Copy and paste all adjustments
- **WHEN** a user presses Ctrl+C on a photo with edited adjustments
- **THEN** the non-neutral adjustment categories SHALL be copied
- **WHEN** the user opens another photo and presses Ctrl+V
- **THEN** the copied adjustments SHALL be applied to that photo's base
- **THEN** the change SHALL be saved to the catalog

#### Scenario: Partial copy
- **WHEN** a user copies only the Color and Light categories
- **THEN** only those categories SHALL be stored in the clipboard
- **WHEN** the user pastes onto another photo
- **THEN** only color and light SHALL change; other settings SHALL remain

#### Scenario: Batch paste in Library
- **WHEN** a user selects 10 photos in the Library and chooses "Paste
  adjustments"
- **THEN** all 10 photos SHALL receive the copied adjustments
- **THEN** each photo's edit graph SHALL be saved to the catalog

### Requirement: Develop Preset Storage

The system SHALL support saving the current base adjustments as a named
preset, stored persistently as JSON. Presets SHALL capture selected
adjustment categories and their values.

#### Scenario: Save preset
- **WHEN** a user saves the current adjustments as preset "Warm Portrait"
- **THEN** the preset SHALL capture all non-neutral adjustment categories
- **THEN** the preset SHALL persist across application restarts

#### Scenario: Apply preset
- **WHEN** a user applies preset "Warm Portrait" to a photo
- **THEN** only the categories captured in the preset SHALL be modified
- **THEN** the change SHALL be a single undoable operation

#### Scenario: Delete preset
- **WHEN** a user deletes preset "Warm Portrait"
- **THEN** the preset SHALL be removed from persistent storage
- **THEN** photos already edited with it SHALL retain their settings

### Requirement: Presets of Older Versions

Presets SHALL stay usable when the app gets new adjustments. Settings that a preset does not
contain SHALL count as not captured.

#### Scenario: New adjustments
- **WHEN** a preset was saved before the color mixer and color grading existed
- **THEN** it SHALL be listed and applied as before, and SHALL not change these two

### Requirement: Edits of Several Photos

Users SHALL be able to copy the edits of a photo, and to paste edits, use a preset, or reset the edits of all selected
photos in the Library. Each change SHALL be a step in the history of the photo.

#### Scenario: Paste into three photos
- **WHEN** a user copies the edits of one photo, selects three others, and chooses "Paste edits"
- **THEN** all three SHALL get the copied adjustments

#### Scenario: Reset
- **WHEN** a user chooses to reset the edits of selected photos
- **THEN** the application SHALL ask first
- **THEN** the earlier edits SHALL stay in the history of each photo

### Requirement: Rename Develop Presets

Users SHALL be able to rename a develop preset. Import presets that use it SHALL keep using it.

#### Scenario: Rename
- **WHEN** a user renames a preset that new photos get when importing
- **THEN** new photos SHALL get the preset with its new name

### Requirement: Camera Profiles of Several Photos

Copied edits SHALL contain the camera profile of the photo, unless it is the standard one. Users
SHALL be able to choose a camera profile for all selected photos in the Library. Each change SHALL
be one step in the history of the photo.

Only photos that can use a profile SHALL get it. The application SHALL say how many photos cannot
use it, and SHALL still paste all other edits into them.

#### Scenario: Paste a camera profile
- **WHEN** a user copies the edits of a RAW photo with the profile "Flat", and pastes them into
  two RAW photos and a JPEG
- **THEN** both RAW photos SHALL have the profile "Flat"
- **THEN** the JPEG SHALL get the other edits, and the application SHALL say that one photo cannot
  use the camera profile

#### Scenario: Profile for another camera
- **WHEN** a user chooses an imported profile for photos of two cameras
- **THEN** only the photos from the camera of the profile SHALL change

#### Scenario: Photo with the standard profile
- **WHEN** a user copies the edits of a photo with the standard profile
- **THEN** the photos that they are pasted into SHALL keep their profile

#### Scenario: No RAW photo
- **WHEN** no RAW photo is selected
- **THEN** the choice of a camera profile SHALL be disabled, with an explanation

### Requirement: Layer Template File Export

The system SHALL export one or all saved layer templates to a versioned `.lumtemplate` file. Export SHALL validate every included template, fit the serialized size limit accepted by import, and write the complete file atomically.

#### Scenario: Export one template
- **WHEN** a user chooses **Export…** for one saved template
- **THEN** the file SHALL contain that template in the shared envelope

#### Scenario: Export all templates
- **WHEN** a user chooses **Export all…**
- **THEN** the file SHALL contain every saved template in insertion order

#### Scenario: Export fails
- **WHEN** validation, serialized size, or writing fails and the destination already exists
- **THEN** the previous destination SHALL NOT be truncated or partially replaced
- **THEN** the error SHALL be reported

### Requirement: Layer Template File Import

The system SHALL import one file containing one or many layer templates, including when the local store is empty. The complete file SHALL be validated before any local template changes.

#### Scenario: Import shared templates
- **WHEN** a user imports a valid `.lumtemplate` file
- **THEN** all its templates SHALL be added to the local store
- **THEN** they SHALL be available in Develop and the Library like locally saved templates

#### Scenario: Import is invalid
- **WHEN** any template or the envelope is invalid
- **THEN** no imported template SHALL be added
- **THEN** existing templates SHALL remain unchanged and the error SHALL identify the problem

### Requirement: Template Import Name Conflicts

Import SHALL NOT silently replace an existing template. Exact name conflicts with the local store or another imported template SHALL receive the first free `Name 2`, `Name 3`, and so on.

#### Scenario: Name already exists
- **WHEN** an imported template has the same name as a local template
- **THEN** the local template SHALL remain unchanged
- **THEN** the imported template SHALL be added with a free numbered name and the result SHALL be reported

### Requirement: Template File Validation

Template files SHALL have the supported format and outer version. Input size and expanded mask data SHALL be bounded. Inner edit graphs SHALL be parsed and validated eagerly, including their layers-only shape and mask data.

#### Scenario: Unsupported file
- **WHEN** the format or outer version is unsupported, including version 0 or a newer version
- **THEN** the file SHALL be rejected without changing the local store

#### Scenario: Excessive input
- **WHEN** the input or expanded mask data exceeds its documented limit
- **THEN** the file SHALL be rejected before the excessive data is processed

#### Scenario: Unsupported inner graph
- **WHEN** an inner edit graph cannot be upgraded or validated
- **THEN** the complete import SHALL fail and identify the affected template

### Requirement: Imported Template Mask Review

Importing SHALL preserve existing mask reprojection and review behavior. When imported templates contain painted or subject masks, the result SHALL tell the user to check their masks after application.

#### Scenario: Apply an imported template with painted masks
- **WHEN** a user applies an imported template containing painted or subject masks
- **THEN** the existing ⚠ review markers SHALL appear as for a local template
- **THEN** no original photo file SHALL be modified

### Requirement: Custom Metadata Template Presets

The system SHALL allow multiple named metadata templates, and import presets SHALL be able to
reference stable template and field IDs. Renaming a field or template SHALL NOT break those
references.

#### Scenario: Import preset template
- **WHEN** the user imports photos, watches a folder, or shoots tethered with a template, chosen directly or by a preset
- **THEN** imported variants SHALL receive only template values that are currently unknown
- **THEN** existing and intentionally cleared values SHALL be preserved

#### Scenario: Template rename
- **WHEN** a metadata template is renamed
- **THEN** import presets SHALL continue to reference its stable template ID

#### Scenario: Deleted template
- **WHEN** the template of a preset or of an interrupted import does not exist any more
- **THEN** photos SHALL be imported without it, and the choice SHALL say that the template was deleted
