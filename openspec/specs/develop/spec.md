# Develop Spec

Global (full-image) non-destructive editing operations — the traditional
"develop module" adjustments that apply to the entire image or form the base
layer of the edit stack.

## Requirements

### Requirement: Non-Destructive Editing

All develop operations SHALL be non-destructive. The original file SHALL never
be modified. All adjustments SHALL be stored as parameters in the edit graph.

#### Scenario: Edit and reopen
- **WHEN** a user applies edits and later reopens the image
- **THEN** the original file SHALL be byte-identical to before editing
- **THEN** all edits SHALL be re-applied from the catalog

### Requirement: Exposure and Tone Adjustments

The system SHALL provide: exposure (EV), contrast, highlights, shadows,
whites, blacks, and brightness controls. Exposure SHALL range from -4 to +4 EV
and SHALL be computed in linear light, so that +1 EV doubles the amount of light.

#### Scenario: Exposure adjustment
- **WHEN** a user increases exposure by +1.0 EV
- **THEN** the preview SHALL brighten accordingly within 100 ms
- **THEN** highlight detail SHALL be preserved where recoverable from RAW data

#### Scenario: One stop down
- **WHEN** a user sets exposure to -1.0 EV on a white sRGB image (255)
- **THEN** the result SHALL be 50% light, which is 188 in sRGB

### Requirement: White Balance

The system SHALL provide white balance correction with presets (Daylight,
Cloudy, Shade, Tungsten, Fluorescent, Flash, Custom), a Kelvin temperature
slider, and a tint slider. An eyedropper tool SHALL set WB from a clicked pixel.

#### Scenario: Eyedropper WB
- **WHEN** a user clicks a neutral gray area with the WB eyedropper
- **THEN** the temperature and tint SHALL adjust to neutralize the clicked color

### Requirement: Vibrance and Saturation

The system SHALL provide global vibrance and saturation controls. Vibrance SHALL
affect muted colors more strongly than already saturated colors.

#### Scenario: Increase vibrance
- **WHEN** a user increases vibrance
- **THEN** muted colors SHALL gain more saturation than saturated colors

### Requirement: Tone Curve

The system SHALL provide an editable tone curve with RGB and per-channel
(red, green, blue) modes, supporting point curves and parametric regions
(highlights, lights, darks, shadows).

#### Scenario: S-curve for contrast
- **WHEN** a user drags the tone curve into an S-shape
- **THEN** contrast SHALL increase while preserving endpoint anchoring

### Requirement: HSL / Color Mixer

The system SHALL provide per-color-channel adjustment of hue, saturation, and
luminance for 8 color ranges (red, orange, yellow, green, aqua, blue, purple,
magenta).

#### Scenario: Shift sky hue
- **WHEN** a user shifts the aqua/blue hue slider
- **THEN** only pixels in that hue range SHALL be affected

### Requirement: Color Grading

The system SHALL provide shadow/midtone/highlight color grading with hue and
saturation control per tonal range, plus a global blending/luminance balance.

#### Scenario: Teal and orange grade
- **WHEN** a user applies teal to shadows and orange to highlights
- **THEN** the tonal ranges SHALL be tinted independently with smooth transitions

### Requirement: Detail — Sharpening and Noise Reduction

The system SHALL provide amount/radius/detail masking for sharpening and
luminance/color noise reduction controls.

#### Scenario: High-ISO noise reduction
- **WHEN** a user applies luminance NR to a high-ISO image
- **THEN** noise SHALL be reduced while the detail slider preserves edges

### Requirement: Lens Corrections

The system SHALL provide automatic and manual correction for distortion,
chromatic aberration, and vignetting using the Lensfun database. Lens
corrections SHALL be GPU-accelerated (see `gpu-compute` spec).

#### Scenario: Auto lens detection from EXIF
- **WHEN** an image is imported with camera and lens model in EXIF metadata
- **THEN** the system SHALL automatically match the camera+lens combination
  against the Lensfun database
- **THEN** the matching lens profile SHALL be applied automatically (if enabled
  in settings or as a per-image toggle)
- **THEN** the correction SHALL account for the focal length and aperture
  used when the photo was taken (corrections vary across the zoom range)

#### Scenario: Manual lens selection
- **WHEN** EXIF lens data is missing, incorrect, or unrecognized
- **THEN** the user SHALL be able to manually select the camera and lens from
  a searchable list of Lensfun profiles
- **THEN** the selected profile SHALL be applied and saved with the image

#### Scenario: Distortion correction
- **WHEN** lens distortion correction is enabled
- **THEN** barrel distortion (wide-angle) and pincushion distortion (telephoto)
  SHALL be corrected using the lens profile's polynomial coefficients
- **THEN** the correction SHALL be applied at the specific focal length used
- **THEN** edge stretching from correction SHALL be handled (auto-crop or
  scale-to-fit option)

#### Scenario: Chromatic aberration correction
- **WHEN** chromatic aberration correction is enabled
- **THEN** lateral CA (color fringing at edges) SHALL be corrected per-channel
  using the lens profile's CA coefficients
- **THEN** longitudinal CA (purple/green fringing) SHALL be correctable via
  manual defringe controls (since Lensfun primarily covers lateral CA)

#### Scenario: Vignetting correction
- **WHEN** vignetting correction is enabled
- **THEN** the lens profile's vignetting model SHALL be applied
- **THEN** the correction SHALL account for aperture (vignetting is stronger
  wide open) and focal length
- **THEN** the correction amount SHALL be adjustable (0-200% of profile value)

#### Scenario: Lens profile database management
- **WHEN** the application starts
- **THEN** it SHALL check for Lensfun database updates
- **THEN** users SHALL be able to update the database from settings
- **THEN** users SHALL be able to import custom lens profiles (XML format)
- **THEN** the database version SHALL be displayed in settings

#### Scenario: Lens correction on GPU
- **WHEN** lens corrections are applied
- **THEN** distortion correction SHALL execute as a GPU compute shader
  (inverse mapping with bilinear interpolation)
- **THEN** CA correction SHALL execute as a per-channel GPU shader pass
- **THEN** vignetting correction SHALL execute as a GPU shader pass
- **THEN** all three SHALL chain in a single GPU pipeline without CPU round-trips

#### Scenario: Before/after lens correction comparison
- **WHEN** a user toggles lens corrections on/off
- **THEN** the before/after comparison SHALL clearly show the correction effect
- **THEN** a split-view mode SHALL be available for side-by-side comparison

#### Scenario: Lens corrections in edit graph
- **WHEN** lens corrections are applied
- **THEN** they SHALL be stored as a layer in the edit graph (not baked in)
- **THEN** the lens profile used SHALL be recorded in the layer metadata
- **THEN** the correction SHALL be non-destructive and toggleable

### Requirement: Geometry — Crop, Straighten, Perspective

The system SHALL provide crop with aspect ratio presets, straighten, rotate,
flip, and perspective correction (upright: auto, level, vertical, full, guided).

#### Scenario: Upright perspective correction
- **WHEN** a user applies "Upright Auto" to a photo of a building
- **THEN** converging verticals SHALL be corrected automatically

### Requirement: Effects — Vignetting and Grain

The system SHALL provide post-crop vignetting (amount, midpoint, roundness,
feather) and film grain (amount, size, roughness).

#### Scenario: Add grain
- **WHEN** a user increases grain amount
- **THEN** luminance noise SHALL be added with the specified character

### Requirement: Black and White Conversion

The system SHALL provide a dedicated B&W mode with per-color-channel mixer
sliders (equivalent to colored filters in traditional B&W photography).

#### Scenario: Red filter effect
- **WHEN** a user increases the red channel slider in B&W mode
- **THEN** reds SHALL lighten and blues SHALL darken, simulating a red filter

### Requirement: Split Toning

The system SHALL provide separate hue/saturation controls for highlights and
shadows with a balance slider.

### Requirement: Presets and Profiles

The system SHALL support saving any combination of develop settings as a
reusable preset, and SHALL support camera/input profiles and creative look
profiles.

#### Scenario: Apply preset
- **WHEN** a user applies a preset to one or more images
- **THEN** all settings in the preset SHALL be applied to the edit graph
- **THEN** the operation SHALL be undoable as a single step

### Requirement: Before / After View

The system SHALL provide a before/after comparison mode showing the original
(or snapshot) alongside the current edit, with a draggable divider.

#### Scenario: Split view
- **WHEN** a user enables before/after split view
- **THEN** the left side SHALL show the unedited image and the right side the
  edited image, with a draggable divider

### Requirement: History Stack and Snapshots

The system SHALL maintain a per-image history stack of edit states, stored in
the catalog, and allow the user to create named snapshots and revert to any
previous state. Every finished edit step SHALL be appended to the history when
the edits are saved. The history SHALL survive closing and reopening the photo,
and undo and redo SHALL work across sessions. Named snapshots SHALL NOT be
pruned; plain steps SHALL be discarded, oldest first, when the unnamed history
of an image exceeds its byte budget or its step cap. Reverting to an entry SHALL append the reverted state as a new entry and SHALL
NOT remove later entries. Each virtual copy SHALL have its own history.

#### Scenario: Revert to snapshot
- **WHEN** a user creates a snapshot "Before retouching" and later reverts to it
- **THEN** the edit graph SHALL return to the exact snapshot state

#### Scenario: Undo after reopening
- **WHEN** a user edits a photo, closes it, and reopens it later
- **THEN** the history SHALL still contain the steps and undo SHALL revert the last edit

#### Scenario: Redo after reopening
- **WHEN** a user undoes an edit, closes the photo, and reopens it later
- **THEN** redo SHALL reapply the undone edit

#### Scenario: Snapshot survives pruning
- **WHEN** the plain steps of an image exceed its byte budget or step cap
- **THEN** the oldest plain steps SHALL be discarded and named snapshots SHALL be kept

#### Scenario: Revert keeps later steps
- **WHEN** a user reverts to an earlier state
- **THEN** the entries after the reverted one SHALL still be in the history

#### Scenario: Virtual copies have separate histories
- **WHEN** a user switches between virtual copies of a photo
- **THEN** each copy SHALL show its own history stack

### Requirement: Soft Proofing

The system SHALL provide soft proofing with ICC profile simulation, gamut
warning, and rendering intent selection (perceptual, relative colorimetric).

#### Scenario: Proof for print
- **WHEN** a user enables soft proofing with a printer ICC profile
- **THEN** the preview SHALL simulate the print output
- **THEN** out-of-gamut colors SHALL be highlighted on demand

### Requirement: Histogram

The system SHALL display a live-updating RGB and luminosity histogram
reflecting all current edits, with clipping indicators for shadows and
highlights.

#### Scenario: Clipping warning
- **WHEN** highlights are clipped in the current edit
- **THEN** the histogram SHALL display a highlight clipping warning indicator

### Requirement: Camera AF Point Display

The system SHALL optionally display the camera's autofocus point(s) as an
overlay on the image, using EXIF metadata recorded at capture time. This
helps photographers verify where the camera focused and evaluate focus
accuracy during culling and editing.

#### Scenario: Show AF point overlay
- **WHEN** a user enables "Show AF Points" from the view menu or toolbar
- **THEN** the AF point position(s) SHALL be drawn as an overlay on the image
- **THEN** the overlay SHALL scale and pan with the image zoom

#### Scenario: Single AF point
- **WHEN** the EXIF data contains a single AF point
- **THEN** a rectangle or crosshair SHALL be drawn at the focused area
- **THEN** the overlay SHALL be visually distinct from the image content
  (e.g. semi-transparent accent color)

#### Scenario: Multiple AF points
- **WHEN** the EXIF data contains multiple active AF points (e.g. zone AF)
- **THEN** all active AF points SHALL be displayed
- **THEN** the primary/selected AF point SHALL be visually distinguished
  from secondary points

#### Scenario: No AF data available
- **WHEN** the image has no AF point EXIF data (e.g. manual focus, scanned
  film, older camera)
- **THEN** the overlay SHALL NOT be displayed
- **THEN** the "Show AF Points" toggle SHALL be disabled with an explanatory
  tooltip

#### Scenario: Toggle AF point overlay
- **WHEN** a user presses the AF point toggle shortcut (default: Ctrl+Alt+F)
- **THEN** the overlay SHALL toggle on and off
- **THEN** the toggle state SHALL persist per-image during the session
