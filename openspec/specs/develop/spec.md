# Develop Spec

## Purpose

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

The system SHALL provide white balance correction with a temperature and a tint
slider. For photos that are not RAW, both SHALL be relative to the photo as it was
taken. For RAW photos, the temperature SHALL be in Kelvin, with presets (Daylight,
Cloudy, Shade, Tungsten, Fluorescent, Flash, Custom). An eyedropper tool SHALL set the
white balance from a clicked pixel.

#### Scenario: Eyedropper WB
- **WHEN** a user clicks a neutral gray area with the WB eyedropper
- **THEN** the temperature and tint SHALL adjust to neutralize the clicked color

#### Scenario: Eyedropper on a dark area
- **WHEN** a user clicks an area that is too dark to have a visible color
- **THEN** the white balance SHALL NOT change
- **THEN** the user SHALL be asked to choose a brighter area

#### Scenario: Eyedropper on a burned out area
- **WHEN** a user clicks an area that is so bright that its color is lost
- **THEN** the white balance SHALL NOT change
- **THEN** the user SHALL be asked to choose a darker area

#### Scenario: Eyedropper with a camera profile
- **WHEN** a RAW photo uses a camera profile and a user clicks a neutral gray area
- **THEN** this area SHALL be gray in the photo as it is shown and exported

#### Scenario: Color at the pointer
- **WHEN** the eyedropper is active and the pointer is over the photo
- **THEN** the app SHALL show the color there with its red, green, and blue values, and whether it can be used

#### Scenario: Color that is not gray
- **WHEN** a user clicks a color that is too strong for the range of the sliders
- **THEN** the app SHALL say that the white balance is at its limit

### Requirement: Vibrance and Saturation

The system SHALL provide global vibrance and saturation controls. Vibrance SHALL
affect muted colors more strongly than already saturated colors.

#### Scenario: Increase vibrance
- **WHEN** a user increases vibrance
- **THEN** muted colors SHALL gain more saturation than saturated colors

### Requirement: Color Hints on Sliders

The bars of sliders that change colors SHALL show the colors that each direction leads to. This SHALL
include temperature, tint, vibrance, saturation, the color mixer, the colors of black and white, and
the hue and saturation of color grading, for the whole photo and for layers. If such a slider has a
neutral position between its ends, a mark SHALL show it.

#### Scenario: White balance
- **WHEN** a user looks at the temperature and tint sliders
- **THEN** the temperature SHALL go from blue to amber, and the tint from green to magenta

#### Scenario: Color mixer
- **WHEN** a user chooses another color in the color mixer
- **THEN** the hue slider SHALL show the colors next to it at its ends
- **THEN** the saturation and luminance sliders SHALL show the chosen color

### Requirement: Tone Curve

The system SHALL provide an editable tone curve with RGB and per-channel
(red, green, blue) modes, supporting point curves and parametric regions
(highlights, lights, darks, shadows). Each mode SHALL have its own points and regions, for the
whole photo and for every layer. The regions SHALL bend the curve that the points make.

#### Scenario: S-curve for contrast
- **WHEN** a user drags the tone curve into an S-shape
- **THEN** contrast SHALL increase while preserving endpoint anchoring

#### Scenario: Brighten a region
- **WHEN** a user moves the slider for the lights to the right
- **THEN** the lights SHALL become brighter, and the curve SHALL show it
- **THEN** black, white, light above white, and tones far from the lights SHALL stay the same

#### Scenario: Region of a channel
- **WHEN** a user chooses blue and moves the slider for the shadows to the right
- **THEN** only the blue of dark tones SHALL become stronger
- **THEN** the sliders of the other modes SHALL stay as they are

#### Scenario: Extreme regions
- **WHEN** the regions have any combination of values
- **THEN** a tone that was brighter than another one SHALL still be brighter

#### Scenario: Points and regions together
- **WHEN** a curve has regions, and a user adds or drags a point
- **THEN** the point SHALL be on the shown curve, below the pointer
- **THEN** the regions SHALL keep their values

#### Scenario: Edits from before the regions
- **WHEN** a photo was edited by a version without regions
- **THEN** it SHALL look the same as before

### Requirement: HSL / Color Mixer

The system SHALL provide per-color-channel adjustment of hue, saturation, and
luminance for 8 color ranges (red, orange, yellow, green, aqua, blue, purple,
magenta), for the whole photo and for every layer. It SHALL be applied before vibrance and
saturation.

#### Scenario: Shift sky hue
- **WHEN** a user shifts the aqua/blue hue slider
- **THEN** only pixels in that hue range SHALL be affected

#### Scenario: Colors between two ranges
- **WHEN** a color lies between two ranges
- **THEN** it SHALL get a smooth mix of the changes of both

#### Scenario: Grey
- **WHEN** any range is changed
- **THEN** grey pixels SHALL stay the same

#### Scenario: Pick a color
- **WHEN** a user picks a color in the photo
- **THEN** the range that changes this color the most SHALL be selected
- **THEN** the app SHALL say so if the photo is grey there

#### Scenario: Black and white
- **WHEN** the saturation of the photo is -100
- **THEN** the luminance of each range SHALL still change how bright its colors are

### Requirement: Color Grading

The system SHALL provide shadow/midtone/highlight color grading with hue,
saturation, and luminance control per tonal range, plus a global blending/luminance balance, for
the whole photo and for every layer. It SHALL be applied after all other changes to tone and
color.

#### Scenario: Teal and orange grade
- **WHEN** a user applies teal to shadows and orange to highlights
- **THEN** the tonal ranges SHALL be tinted independently with smooth transitions
- **THEN** the brightness SHALL stay the same, except where a color would be out of range

#### Scenario: Black
- **WHEN** a user adds a color to the shadows
- **THEN** black SHALL stay black

#### Scenario: Balance
- **WHEN** a user moves the balance towards the highlights
- **THEN** darker tones than before SHALL get the color of the highlights

### Requirement: Detail — Sharpening and Noise Reduction

The system SHALL provide sharpening with amount, radius, and a threshold that protects smooth
areas, and noise reduction for luminance and color with a setting that keeps detail. Both SHALL
be available for the whole photo and for every layer. Noise SHALL be reduced before the other
adjustments of a layer, and sharpening SHALL come after them.

#### Scenario: High-ISO noise reduction
- **WHEN** a user applies luminance noise reduction to a photo with a high ISO value
- **THEN** noise SHALL be reduced, while the detail setting preserves edges

#### Scenario: Color noise
- **WHEN** a user applies color noise reduction only
- **THEN** colored spots SHALL disappear, and the structure of the brightness SHALL stay

#### Scenario: Sharpening without noise
- **WHEN** a user sharpens a photo with a threshold
- **THEN** edges SHALL get steeper, and areas with less contrast SHALL not change

#### Scenario: Only a part of the photo
- **WHEN** a layer with sharpening or noise reduction has a mask
- **THEN** the photo SHALL change only where the mask allows it

#### Scenario: Zoom
- **WHEN** a photo is shown reduced
- **THEN** the effect SHALL be as strong as in a reduced export
- **WHEN** a photo is shown at 100% or larger
- **THEN** it SHALL show the same details as an export

#### Scenario: Unedited photos
- **WHEN** neither was used
- **THEN** every pixel SHALL stay the same

### Requirement: AI Noise Removal

Users SHALL be able to remove the noise of a whole photo with a neural network, with an amount from 0 to 100. It SHALL come before
all other edits, and work for RAW photos and others. Light brighter than white SHALL stay. The app SHALL stay usable
meanwhile, and show the photo with its noise until the result is ready.

#### Scenario: Turn it on
- **WHEN** a user turns on AI noise removal
- **THEN** the app SHALL show its progress, and then the photo without noise
- **THEN** the noise reduction that the photo started with SHALL be turned off, unless the user changed it

#### Scenario: Change the amount
- **WHEN** a user changes the amount
- **THEN** the photo SHALL be shown with it, without running the network again

#### Scenario: Export before it is ready
- **WHEN** a photo is exported before its noise was removed, or without being open
- **THEN** the export SHALL remove the noise first

#### Scenario: Use it for several photos
- **WHEN** a user copies the edits of a photo with AI noise removal to others
- **THEN** their noise SHALL be removed as well when they are opened or exported

#### Scenario: Compare with the original
- **WHEN** a user compares the photo with its state before the edits
- **THEN** that SHALL be shown with its noise

### Requirement: AI Sharpening

Users SHALL be able to sharpen the whole photo, or what the mask of a layer selects, with a neural network and an amount from 0 to
100. It SHALL come after the removal of noise and before the other adjustments of the photo or layer, and work for RAW photos and
others. Light brighter than white SHALL stay. The edit graph SHALL contain only the amount and the network. The app SHALL stay usable
meanwhile, and show the photo without it until the result is ready.

#### Scenario: Whole photo
- **WHEN** a user turns on **AI sharpening** for the background
- **THEN** the app SHALL show its progress, and then a sharper photo
- **THEN** the sharpening that the photo started with SHALL be turned off, unless the user changed it, and come back when the user turns AI
  sharpening off

#### Scenario: Part of the photo
- **WHEN** a user turns it on in a layer with a mask
- **THEN** only what the mask selects SHALL become sharper, as much as the opacity of the layer allows

#### Scenario: Change the amount
- **WHEN** a user changes the amount, the mask, or another edit, or uses it in one more layer
- **THEN** the photo SHALL be shown with it, without running the network again

#### Scenario: Together with AI noise removal
- **WHEN** a photo also has AI noise removal
- **THEN** its noise SHALL be removed first, and the network SHALL NOT sharpen it
- **THEN** another amount of noise removal SHALL NOT run the sharpening network again

#### Scenario: Cropped, turned, and repaired photos
- **WHEN** a photo is cropped or turned, its lens is corrected, or a spot is repaired
- **THEN** the sharper details SHALL be where the photo has them, and a repaired spot SHALL stay repaired

#### Scenario: Export before it is ready
- **WHEN** a photo is exported or printed before it was sharpened, or without being open
- **THEN** it SHALL be sharpened first

#### Scenario: Use it for several photos
- **WHEN** a user copies the edits of such a photo to others, or saves them as a preset
- **THEN** the other photos SHALL be sharpened as well when they are opened or exported

#### Scenario: Take it back
- **WHEN** a user turns it off, undoes the step, or compares the photo with its state before the edits
- **THEN** the photo SHALL be shown as it was without it

#### Scenario: Network fails
- **WHEN** the network cannot run, or only a later version of the app knows it
- **THEN** the app SHALL say why, and show the photo without it

### Requirement: AI Enlargement in Develop

Users SHALL be able to enlarge a photo 2, 3, or 4 times in width and height with a neural network, as an edit. It SHALL come after all
other edits and the crop, and SHALL NOT move masks, repairs, or the crop. The edit graph SHALL contain only the factor and the
network. Develop SHALL show the new size, and the new details when the user is zoomed in closely enough to see them. The app SHALL
stay usable meanwhile, and show the photo without them until they are ready.

#### Scenario: Zoom in
- **WHEN** a user turns on **AI enlargement** and zooms in, so that the screen shows more pixels than the photo has
- **THEN** the app SHALL show its progress, and then the visible part with more details than interpolation gives
- **THEN** a zoom of 100% SHALL show the same pixels as an export without another size

#### Scenario: Too far away to see it
- **WHEN** the whole photo fits on the screen with fewer pixels than it has
- **THEN** the network SHALL NOT run, and the app SHALL say that zooming in shows the new details

#### Scenario: Change something meanwhile
- **WHEN** a user changes an edit or moves the view while the network runs
- **THEN** it SHALL stop, and start again when nothing has changed for a moment

#### Scenario: Leave the photo
- **WHEN** nothing shows the photo any more while the network runs, such as after going back to the grid
- **THEN** it SHALL stop

#### Scenario: Turn it off in a close view
- **WHEN** a user turns it off while zoomed in, or compares such a photo with another one
- **THEN** the same part SHALL stay visible in the same size, also if the other photo could not be seen so closely

#### Scenario: View at 100%
- **WHEN** the tab **Detail** shows a part of an enlarged photo at 100%
- **THEN** it SHALL show one pixel of the enlarged photo for each pixel of the screen, with the new details

#### Scenario: Network fails
- **WHEN** the network cannot run, or only a later version of the app knows it
- **THEN** the app SHALL say why, and every view SHALL keep the photo without the new details

#### Scenario: Take it back
- **WHEN** a user undoes the step, or turns it off
- **THEN** the photo SHALL have its size from before, and the history SHALL name the step

#### Scenario: Use it for several photos
- **WHEN** a user copies the edits of an enlarged photo to others
- **THEN** they SHALL be enlarged as well

#### Scenario: Compare with the original
- **WHEN** a user compares the photo with its state before the edits
- **THEN** that SHALL be shown without the new details

#### Scenario: Too large
- **WHEN** the enlarged photo would have more pixels than an export can have
- **THEN** Develop SHALL say so next to the size

### Requirement: Smooth Skin

The system SHALL provide smoothing of skin for the whole photo and for every layer, with settings for the amount, even
color, the texture that stays, and the size of the largest unevenness. The amount SHALL set how strongly differences in
brightness become weaker, and the texture SHALL set how much of the finest structure, such as pores, stays. It SHALL
look the same on the GPU and the CPU.

#### Scenario: Texture and edges stay
- **WHEN** a user smooths skin with the texture kept
- **THEN** unevenness up to the chosen size SHALL get weaker
- **THEN** finer structure, and strong edges such as eyelids, SHALL stay

#### Scenario: Amount without even color
- **WHEN** a user only raises the amount
- **THEN** differences in brightness SHALL get weaker
- **THEN** differences in color SHALL stay

#### Scenario: Red areas
- **WHEN** a user only raises "Even color"
- **THEN** differences in color SHALL get weaker, and the structure of the brightness SHALL stay

### Requirement: Lens Corrections

The system SHALL correct distortion, lateral color fringes, and vignetting with profiles from
the Lensfun database, and by hand. The GPU SHALL do this together with sampling the
photo. The CPU SHALL give the same result.

#### Scenario: Lens in the metadata
- **WHEN** the metadata of a photo contains a camera and a lens that match exactly one profile
- **THEN** the system SHALL offer this profile, and use it when the user turns it on
- **THEN** the correction SHALL fit the focal length and aperture of the photo

#### Scenario: Unclear lens
- **WHEN** the lens is missing in the metadata or matches several profiles
- **THEN** the system SHALL not choose one
- **THEN** the user SHALL be able to search the database, and to enter focal length and aperture

#### Scenario: Distortion
- **WHEN** distortion is corrected
- **THEN** straight lines SHALL be straight, and no empty border SHALL be visible
- **THEN** the amount SHALL be adjustable from 0 to 200% of the profile

#### Scenario: Vignetting
- **WHEN** vignetting is corrected
- **THEN** the amount SHALL be adjustable from 0 to 200% of the profile

#### Scenario: Not measured
- **WHEN** a profile lacks one kind of correction, or the aperture is unknown
- **THEN** its control SHALL be disabled

#### Scenario: Compare
- **WHEN** a user turns the lens correction off and on again
- **THEN** the photo SHALL be shown without and with it, and the settings SHALL be kept

#### Scenario: Saved values
- **WHEN** a photo with a profile is opened with a newer version of the database
- **THEN** it SHALL look the same as before, because the values are saved with its edits

#### Scenario: Masks
- **WHEN** a mask is drawn on a photo with a corrected lens
- **THEN** it SHALL apply to the area where it was drawn

### Requirement: Geometry — Crop, Straighten, Perspective

The system SHALL provide crop with aspect ratio presets, straighten, rotate, flip, and
perspective correction: vertical and horizontal by hand, by lines found in the photo (level,
vertical, full), and by lines that the user draws. The crop SHALL never contain areas outside the
photo.

#### Scenario: Upright perspective correction
- **WHEN** a user applies "Vertical" to a photo of a building
- **THEN** converging verticals SHALL be corrected automatically

#### Scenario: No clear lines
- **WHEN** a user applies an automatic correction to a photo without enough clear lines
- **THEN** the photo SHALL stay as it is
- **THEN** the user SHALL be told why

#### Scenario: Guided by drawn lines
- **WHEN** a user draws two lines along edges that should be vertical
- **THEN** both edges SHALL be vertical in the result

#### Scenario: Masks and repairs follow
- **WHEN** the perspective changes after a mask or repair was made
- **THEN** it SHALL stay on the same part of the photo

### Requirement: Effects — Vignetting and Grain

The system SHALL provide post-crop vignetting (amount, midpoint, roundness, feather) and film
grain (amount, size, roughness), for the whole photo and for layers.

#### Scenario: Add grain
- **WHEN** a user increases grain amount
- **THEN** luminance noise SHALL be added with the specified character

#### Scenario: Vignette follows the crop
- **WHEN** a user crops a photo that has a vignette
- **THEN** the vignette SHALL be centered in the crop

### Requirement: Black and White Conversion

The system SHALL provide a dedicated B&W mode with a brightness slider for each of the 8 colors of
the color mixer, and presets for them that simulate colored filters in traditional B&W
photography. Color grading SHALL still be available for toning.

#### Scenario: Red filter effect
- **WHEN** a user chooses the red filter in B&W mode
- **THEN** reds SHALL lighten and blues SHALL darken, simulating a red filter

#### Scenario: Change a single color
- **WHEN** a user increases the red slider in B&W mode
- **THEN** reds SHALL lighten
- **THEN** grey areas SHALL stay as they are

### Requirement: Split Toning

The system SHALL provide separate hue/saturation controls for highlights and
shadows with a balance slider.

#### Scenario: Two tones
- **WHEN** a user chooses one color for the shadows and another for the highlights
- **THEN** dark and bright areas SHALL be tinted with their own color
- **THEN** the balance SHALL decide which tones count as shadows and which as highlights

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
The proof transform SHALL run on the CPU between rendering and display
conversion. It SHALL keep colors outside of sRGB that the printer can print.
Screen ICC profiles that use lookup tables SHALL be accepted.

#### Scenario: Proof for print
- **WHEN** a user enables soft proofing with a printer ICC profile
- **THEN** the preview SHALL simulate the print output
- **THEN** out-of-gamut colors SHALL be highlighted on demand

#### Scenario: Relative colorimetric intent
- **WHEN** a user selects relative colorimetric as the rendering intent
- **THEN** in-gamut colors SHALL be reproduced exactly and out-of-gamut colors SHALL be clipped

#### Scenario: Table-based screen profile
- **WHEN** a user selects a screen ICC profile that uses lookup tables
- **THEN** the profile SHALL be accepted and previews SHALL be converted through it

#### Scenario: Colors outside of sRGB
- **WHEN** a photo has a green that sRGB does not contain
- **THEN** the gamut warning SHALL mark it only if the printer cannot print it

### Requirement: Histogram

The system SHALL display a live-updating histogram reflecting all current edits, with clipping
indicators for shadows and highlights. It SHALL have two styles: red, green, blue, and brightness
on top of each other, or a single curve of the brightness from shadows to highlights. Users SHALL
be able to switch between them at the histogram, and the app SHALL remember the choice.

#### Scenario: Clipping warning
- **WHEN** highlights are clipped in the current edit
- **THEN** the histogram SHALL display a highlight clipping warning indicator

#### Scenario: Only brightness
- **WHEN** a user chooses the style for brightness
- **THEN** the histogram SHALL show one curve without colors
- **THEN** the clipping indicators SHALL stay the same

### Requirement: Camera AF Point Display

The system SHALL optionally display the camera's autofocus point(s) as an overlay on the image, using
metadata recorded at capture time. This helps photographers verify where the camera focused and evaluate
focus accuracy during culling and editing. The overlay SHALL be available in Develop and in the loupe
view of the Library.

#### Scenario: Show AF point overlay
- **WHEN** a user enables "Focus points" from the toolbar
- **THEN** the AF point position(s) SHALL be drawn as an overlay on the image
- **THEN** the overlay SHALL follow zoom, pan, crop, rotation, and perspective

#### Scenario: Single AF point
- **WHEN** the metadata contains a single AF point
- **THEN** a rectangle SHALL be drawn at the focused area, or a cross if its size is not known
- **THEN** the overlay SHALL be visually distinct from the image content
  (e.g. semi-transparent accent color)

#### Scenario: Multiple AF points
- **WHEN** the metadata contains multiple active AF points (e.g. zone AF)
- **THEN** all active AF points SHALL be displayed
- **THEN** the primary/selected AF point SHALL be visually distinguished from secondary points

#### Scenario: No AF data available
- **WHEN** the image has no AF point data (e.g. manual focus, scanned film, older camera), or another
  application cropped it
- **THEN** the overlay SHALL NOT be displayed
- **THEN** the "Focus points" toggle SHALL be disabled with an explanatory tooltip

#### Scenario: Toggle AF point overlay
- **WHEN** a user presses the AF point toggle shortcut (default: Ctrl+Alt+F)
- **THEN** the overlay SHALL toggle on and off
- **THEN** the toggle state SHALL persist per image during the session

#### Scenario: Focus area and distance
- **WHEN** the camera stored how it chose the AF point, or the distance to the subject
- **THEN** the photo info in the History tab SHALL show them

### Requirement: Undo and Redo

The system SHALL undo and redo edits of the open photo step by step. Everything
between pressing and releasing the mouse button SHALL be one step. Steps SHALL be
kept while the photo is open. This is a first part of the history stack.

#### Scenario: Undo a slider drag
- **WHEN** a user drags a slider and then presses Ctrl+Z (Cmd+Z on macOS)
- **THEN** the slider SHALL return to where it was before the drag

#### Scenario: Undo deleting a layer
- **WHEN** a user deletes a masked layer and undoes that
- **THEN** the layer SHALL be back at its place, including its mask

### Requirement: Tones Keep Their Order

Exposure, contrast, brightness, highlights, shadows, whites, and blacks SHALL NOT
make a brighter tone darker than a darker one, in any combination.

#### Scenario: Extreme settings
- **WHEN** a user moves all of these sliders to either end
- **THEN** a smooth gradient SHALL not reverse anywhere

### Requirement: Highlights Above White

Reducing highlights SHALL bring back detail that a higher exposure in the same or a
lower layer pushed above white.

#### Scenario: Brighten and recover
- **WHEN** a user sets exposure to +1.0 EV and highlights to -100
- **THEN** areas that were not white in the photo SHALL still show differences

### Requirement: Editing Precision

Photos SHALL be edited in linear light with at least 16-bit floating point precision per
channel. Light above white SHALL be kept between all steps, except where a control is
defined to clip it.

#### Scenario: Recover highlights
- **WHEN** a RAW photo has areas that are white, but at least one channel of the sensor is not
  at its limit there
- **THEN** lowering exposure or highlights SHALL show the recorded detail

#### Scenario: Highlights without any data
- **WHEN** all channels of the sensor are at their limit
- **THEN** the area SHALL be neutral, without a pink or other color cast

#### Scenario: Photo without edits
- **WHEN** a RAW photo has no edits
- **THEN** it SHALL have a natural brightness and contrast

### Requirement: Light above White in Every Step

Curves and all blend modes SHALL keep light above white. Only a curve that is flat at white
SHALL cut it off.

#### Scenario: Recover highlights below a blend mode
- **WHEN** a layer with the blend mode Screen brightens a photo beyond white, and a layer above
  lowers the exposure
- **THEN** the detail SHALL be visible again

### Requirement: Colors on the Screen

Previews and thumbnails SHALL be converted to the colors of the screen that shows most of their
window. By default, the system SHALL use the ICC profile that is set for this screen in the
operating system, or sRGB if there is none or if it cannot be used. The user SHALL be able to
choose another color space or ICC profile for each screen. While the operating system converts
colors for the screen itself, the app SHALL use the color space that it expects instead, and the
settings SHALL explain it.

#### Scenario: Screen with a profile
- **WHEN** a profile is set for the screen in the operating system, and the user chose nothing
- **THEN** photos SHALL be converted to this profile
- **THEN** the settings SHALL say that the profile of the system is used

#### Scenario: Moving the window
- **WHEN** the user moves the window to a screen with another profile
- **THEN** photos SHALL be shown with this profile within a few seconds of using the window there

#### Scenario: Second window
- **WHEN** the second window is on another screen than the main window
- **THEN** the photo SHALL be converted to the colors of the own screen in each of them

#### Scenario: Own choice
- **WHEN** the user chooses a color space for one screen
- **THEN** it SHALL be used on this screen instead of the profile of the system, also after a restart
- **THEN** other screens SHALL stay as they are

#### Scenario: Wide-gamut screen
- **WHEN** the colors of the screen contain more than sRGB, and the operating system does not
  convert colors
- **THEN** colors in sRGB SHALL look the same as on an sRGB screen
- **THEN** more saturated colors SHALL be visible

#### Scenario: HDR on Windows
- **WHEN** the user turns on HDR in Windows
- **THEN** the app SHALL show photos in sRGB within a few seconds
- **THEN** it SHALL use the profile or the choice of the user again when HDR is off

#### Scenario: Mac
- **WHEN** the app runs on macOS
- **THEN** it SHALL show photos in Display P3, and the settings SHALL say that there is nothing to
  choose

### Requirement: Crop and Straighten

The system SHALL provide a crop tool with handles, aspect ratios, rotation from -45° to 45°,
turning by 90°, and flipping. The result SHALL never contain areas outside of the
photo. Masks SHALL stay on the same part of the photo. The original file SHALL not change.
Perspective correction is specified in "Geometry — Crop, Straighten, Perspective".

#### Scenario: Straighten with a line
- **WHEN** a user draws a line along a tilted horizon with the straighten tool
- **THEN** the photo SHALL be rotated so that the horizon is level
- **THEN** the crop SHALL be reduced as far as needed to leave no empty corners

#### Scenario: Rotate back
- **WHEN** a user rotates a photo and then resets the angle
- **THEN** the crop SHALL have the size that the user chose before

#### Scenario: Keep a ratio
- **WHEN** a user chooses 3 : 2 and drags a corner
- **THEN** the crop SHALL keep this ratio

#### Scenario: Keep the ratio with Shift
- **WHEN** a user holds Shift while dragging a corner or side of the crop, and no ratio is chosen
- **THEN** the crop SHALL keep the ratio that it had before the drag
- **THEN** pressing or releasing Shift during the drag SHALL change the crop at once

#### Scenario: Export
- **WHEN** a user exports a cropped photo
- **THEN** the file SHALL contain only the crop, at full resolution

### Requirement: White Balance of Layers

Picking a grey for a layer SHALL set what is missing after the white balance of the background.

#### Scenario: Second light source
- **WHEN** a user picks a grey in the area of a layer
- **THEN** that spot SHALL become neutral if the background and this layer are the only changes

#### Scenario: Layer without a white balance
- **WHEN** a group or an effect is selected and a user picks a grey
- **THEN** the white balance of the background SHALL change

### Requirement: Lens Database

The app SHALL contain the lens database. Later, users SHALL be able to update it and to import
their own profiles.

#### Scenario: Without internet
- **WHEN** the computer has no connection
- **THEN** all profiles SHALL be available

### Requirement: Spot Removal

The system SHALL replace small areas of a photo with other parts of the same photo. Healing SHALL
use the structure of the other part, with the color and brightness around the area. Cloning SHALL
copy it unchanged. The original file SHALL NOT be modified.

#### Scenario: Remove dust
- **WHEN** a user clicks on a spot in the sky
- **THEN** a fitting part of the photo SHALL be chosen automatically
- **THEN** the spot SHALL disappear, and the gradient of the sky SHALL continue

#### Scenario: Remove a thin line
- **WHEN** a user paints along a line
- **THEN** the whole painted area SHALL be one repair

#### Scenario: No room
- **WHEN** no other part of the photo is large enough
- **THEN** nothing SHALL change, and the user SHALL be told

### Requirement: Repairs before Other Edits

Repairs SHALL be applied before the lens correction and all adjustments and layers.

#### Scenario: Later adjustments
- **WHEN** a user changes the exposure after a repair
- **THEN** the repaired area SHALL change like its surroundings

#### Scenario: Lens correction
- **WHEN** a user changes the lens correction after a repair
- **THEN** the repair SHALL stay on the same part of the photo

#### Scenario: Presets
- **WHEN** a user applies a preset or pastes adjustments
- **THEN** the repairs of the photo SHALL stay as they are

### Requirement: Everything Sees Repairs

Subject selection, color pickers, and layer thumbnails SHALL use the photo with its repairs.

#### Scenario: Pick a color
- **WHEN** a user picks the white balance or a color on a repaired spot
- **THEN** the color of the repaired photo SHALL be used

### Requirement: Dust Detection

The system SHALL find small dark round spots on smooth areas and repair them. The original file
SHALL NOT be modified.

#### Scenario: Dust in the sky
- **WHEN** a user looks for dust
- **THEN** a repair SHALL be added for each spot that is not repaired yet
- **THEN** all of them SHALL be one step that can be undone

#### Scenario: Texture
- **WHEN** a dark spot is part of a structure, or has another color than its surroundings
- **THEN** it SHOULD NOT be repaired

### Requirement: Retouching Portraits

The system SHALL offer to smooth skin, brighten eyes, and whiten teeth with one click each. Each SHALL add a layer with a mask
for that part of all people, and with settings that fit the size of the faces. The user SHALL be able to change
everything about these layers.

#### Scenario: Smooth skin
- **WHEN** a user chooses "Smooth skin" for a portrait
- **THEN** a layer SHALL change the skin only, and SHALL leave eyes, eyebrows, lips, and hair as they are

#### Scenario: No teeth are visible
- **WHEN** a user chooses "Whiten teeth" and all mouths are closed
- **THEN** the system SHALL say so, and SHALL NOT add a layer

### Requirement: Blemish Detection

The system SHALL find pimples and small spots on the skin of faces, and SHALL add a repair for each. The user SHALL
be able to choose the sensitivity, and to change or delete every repair.

#### Scenario: Spots on a face
- **WHEN** a user removes blemishes of a portrait
- **THEN** spots that are small, round, and darker than the skin around them SHALL be repaired
- **THEN** dark moles, eyes, lips, and nostrils SHALL stay

#### Scenario: No faces
- **WHEN** a photo has no faces
- **THEN** the system SHALL say so, and SHALL NOT change the photo

### Requirement: Contouring

The system SHALL offer to contour the faces of a photo with one click: parts of a face SHALL become lighter or darker,
so that the shape of the face looks different. Nothing SHALL be moved or reshaped. Each contouring SHALL add normal
layers with masks, and the user SHALL be able to change everything about them.

#### Scenario: Light and shadow
- **WHEN** a user contours a portrait
- **THEN** parts of the face SHALL become lighter or darker, such as the cheekbones lighter and their hollows darker
- **THEN** the outline of the face SHALL stay where it is
- **THEN** bright skin SHALL change less, and skin that is almost white SHALL stay, so that no gray or green spots appear

#### Scenario: Only the face
- **WHEN** a user contours a portrait
- **THEN** hair, clothes, and the background SHALL stay as they are

#### Scenario: Normal layers
- **WHEN** a user contours a portrait
- **THEN** every part of the change SHALL be a normal layer that the user can change or delete like any other layer

#### Scenario: No faces
- **WHEN** a user contours a photo without faces
- **THEN** the system SHALL say so, and SHALL NOT change the photo

### Requirement: Dark Circles

The system SHALL offer to remove dark circles below the eyes with one click. It SHALL add a layer with a mask for the
skin below the eyes of all people, and with settings that fit the size of the faces. The user SHALL be able to change
everything about these layers.

#### Scenario: Skin below the eyes
- **WHEN** a user chooses "Remove dark circles" for a portrait
- **THEN** a layer SHALL make the skin below the eyes brighter and more even
- **THEN** the eyes, the eyelids, and the hair SHALL stay as they are, and so SHALL skin that is almost white

#### Scenario: No faces
- **WHEN** a user chooses "Remove dark circles" and the photo has no faces
- **THEN** the system SHALL say so, and SHALL NOT add a layer

### Requirement: Stray Hair

The system SHALL find single hairs that stick out from the hair of a head, and SHALL add a repair for each. The user
SHALL be able to choose the sensitivity, and to change or delete every repair.

#### Scenario: Hairs around a head
- **WHEN** a user removes stray hairs of a portrait
- **THEN** single hairs outside the outline of the hair SHALL be repaired
- **THEN** the hair itself SHALL stay

#### Scenario: Thin lines that are not hairs
- **WHEN** a thin line is part of the hair or of another structure, such as leaves, bricks, or an edge
- **THEN** it SHOULD NOT be repaired
- **THEN** a straight hair MAY stay, because it looks like an edge

#### Scenario: Hairs in front of skin
- **WHEN** a hair lies on the face, other skin, or clothes
- **THEN** it SHALL stay, because wrinkles and folds look the same

#### Scenario: No people
- **WHEN** a photo has no people
- **THEN** the system SHALL say so, and SHALL NOT change the photo

### Requirement: Red Eyes

The system SHALL correct pupils that are red from a flash, at places that a user clicks on, and automatically for all
faces. It SHALL only change red pixels. The user SHALL be able to move, change, and delete each correction.

#### Scenario: A click on an eye
- **WHEN** a user chooses "Red eye" in the repair tool and clicks on a red pupil
- **THEN** the pupil SHALL become dark and neutral
- **THEN** the skin, the eyelids, and the bright reflection in the eye SHALL stay

#### Scenario: Find them
- **WHEN** a user removes red eyes of a photo with several people
- **THEN** every eye that is clearly red SHALL get a correction, and other eyes SHALL NOT change

#### Scenario: No red eyes
- **WHEN** no eye is red
- **THEN** the system SHALL say so, and SHALL NOT change the photo

#### Scenario: Copy repairs
- **WHEN** a user copies the repairs of a photo to others
- **THEN** corrections of red eyes SHALL be left out

### Requirement: Copying Repairs

The system SHALL copy repairs to other photos, at the same place of the camera sensor. A fitting
source SHALL be chosen for each photo again.

#### Scenario: Camera held differently
- **WHEN** repairs of a landscape photo are pasted into a portrait photo of the same camera
- **THEN** they SHALL cover the same dust

#### Scenario: Paste again
- **WHEN** a photo already has a repair at that place
- **THEN** it SHALL NOT get another one

#### Scenario: Photo that is not open
- **WHEN** repairs are pasted into photos of the Library
- **THEN** they SHALL be saved as a step in the history of each photo

### Requirement: Starting Values of RAW Photos

New RAW photos SHALL start with sharpening and noise reduction. The noise reduction SHALL depend
on the ISO value. Users SHALL be able to turn this off for photos that are added later. The
starting values SHALL not count as an edit.

#### Scenario: High ISO value
- **WHEN** a RAW photo with a high ISO value is added
- **THEN** it SHALL start with more noise reduction than one with a low ISO value

#### Scenario: Other photos
- **WHEN** a JPEG photo is added, or a RAW photo was in the library already
- **THEN** its sharpening and noise reduction SHALL not change

#### Scenario: Reset
- **WHEN** a user resets sharpening, noise reduction, or all edits of a photo
- **THEN** they SHALL have the values that the photo started with

#### Scenario: Copy edits
- **WHEN** a user copies the edits of a photo or saves them as a preset
- **THEN** sharpening and noise reduction SHALL be included only if the user changed them

### Requirement: Purple and Green Fringes

The system SHALL remove the color of purple and of green fringes near strong edges, each with its
own strength from 0 to 100. It SHALL keep their brightness. The correction SHALL belong to the
lens correction and be turned off together with it.

#### Scenario: Branches in front of a bright sky
- **WHEN** a user increases the strength for purple
- **THEN** purple fringes next to the edges SHALL become gray

#### Scenario: Purple flower
- **WHEN** a purple area is not near a strong edge
- **THEN** its color SHALL stay

#### Scenario: Other hue
- **WHEN** only the strength for purple is above 0
- **THEN** green pixels SHALL not change

### Requirement: Reading Photos in Advance

While a photo is open in Develop or the loupe view, the application SHALL read the next and the
previous photo of the library in the background. It SHALL limit the memory for this, and SHALL
offer a setting to turn it off.

#### Scenario: Next photo
- **WHEN** a user opens the next photo after it was read
- **THEN** it SHALL be shown without decoding the file again, with its current edits

#### Scenario: Going back
- **WHEN** a user returns to the photo that was open before
- **THEN** it SHALL open as fast as the next one

#### Scenario: Changed file
- **WHEN** another application changed a file after it was read
- **THEN** the application SHALL read it again when it is opened

#### Scenario: Very large photos
- **WHEN** the photos next to the open one do not fit into the memory limit
- **THEN** the application SHALL only read those that fit

### Requirement: Thumbnail While Loading

If loading a photo of the library takes longer than a moment, the application SHALL show its
thumbnail until it is ready.

#### Scenario: Photo from the grid
- **WHEN** a user opens a photo in the grid of the Library
- **THEN** Develop SHALL show its thumbnail before it is loaded

#### Scenario: Editing too early
- **WHEN** the thumbnail is shown instead of the photo
- **THEN** panels, tools, and shortcuts SHALL NOT change the photo that was open before

#### Scenario: Photo cannot be opened
- **WHEN** loading fails
- **THEN** the application SHALL show the error and return to what was visible before

### Requirement: Soft Proof Matches the Export

A soft proof SHALL convert photos to the RGB or CMYK profile of the printer in the same way as an
export with this profile, intent, and black point compensation. It SHALL show the colors that the
profile tells for paper, relative to its white.

#### Scenario: Export after a soft proof
- **WHEN** a user exports a photo with the same settings as the soft proof
- **THEN** the file SHALL look like the soft proof in another color-managed app

#### Scenario: Black on matte paper
- **WHEN** a soft proof shows a black area for a paper on which black is dark gray
- **THEN** the area SHALL be dark gray

#### Scenario: Gamut warning
- **WHEN** the gamut warning is on
- **THEN** the same colors SHALL be marked for every intent

### Requirement: High Dynamic Range on the Screen

The user SHALL be able to turn on HDR, which shows highlights brighter than white if the screen of a
window can do that. It SHALL work on Linux with Wayland, on Windows, and on macOS. HDR SHALL be off
at first and SHALL NOT change edits.

#### Scenario: HDR screen
- **WHEN** HDR is on in the operating system and in the app, and a RAW photo has highlights that are
  brighter than white
- **THEN** they SHALL be brighter than the white of the user interface, up to what the screen can show
- **THEN** parts that are not bright, and the user interface, SHALL look the same as without HDR
- **THEN** colors outside of sRGB SHALL be visible

#### Scenario: Ordinary screen
- **WHEN** the screen has no HDR, or it is off in the operating system
- **THEN** the button SHALL be disabled and SHALL explain why
- **THEN** photos SHALL look as if HDR were off in the app

#### Scenario: Turning HDR off in the system
- **WHEN** HDR is turned off in the operating system while the app shows it
- **THEN** the app SHALL show ordinary previews within a few seconds of using the window

#### Scenario: Unknown brightness
- **WHEN** the desktop does not know how bright the screen gets
- **THEN** the user SHALL be able to choose it in the settings

#### Scenario: Soft proof
- **WHEN** a soft proof is shown
- **THEN** nothing SHALL be brighter than white, because paper is not either

### Requirement: Masks Follow the Lens Correction

Masks SHALL stay on the same part of the photo when the lens correction changes.

#### Scenario: Correcting the lens after drawing a mask
- **WHEN** a photo has layers with gradients, brush strokes, or subjects
- **WHEN** the user turns on a lens profile or changes the distortion
- **THEN** each mask SHALL cover the same part of the photo as before
- **THEN** linear gradients SHALL stay straight

#### Scenario: Comparing with and without correction
- **WHEN** the user turns the lens correction off and on again without other changes
- **THEN** all masks SHALL be exactly as before

#### Scenario: Moving a slider
- **WHEN** the user moves a distortion slider over many values
- **THEN** masks SHALL be the same as after one change to the final value

#### Scenario: Corrections that move nothing
- **WHEN** the user changes only the brightness of corners or color fringes
- **THEN** masks SHALL NOT change

#### Scenario: Undo
- **WHEN** the user undoes a change of the lens correction
- **THEN** the correction and the masks SHALL go back in one step
- **THEN** the history SHALL call the step "Lens correction"

### Requirement: Brighter Highlights of Photos

While HDR is on, photos with a gain map SHALL show their highlights brighter than white, after all
edits. HDR exports SHALL contain them.

#### Scenario: Edited photo
- **WHEN** the photo is cropped, straightened, or its lens is corrected
- **THEN** the brighter highlights SHALL stay on the same parts of the photo

#### Scenario: Removed light
- **WHEN** a user repairs a part of the photo that is brighter than white
- **THEN** it SHALL be as bright as the part that replaces it

#### Scenario: Black and white
- **WHEN** a user turns the photo to black and white
- **THEN** the brighter highlights SHALL have no color

#### Scenario: Darker screen
- **WHEN** the screen cannot get as bright as the photo
- **THEN** the highlights SHALL be reduced to what it can show

### Requirement: Histogram above White

While HDR is on in the main window, the histogram SHALL also show light above white, for all kinds
of photos. A line SHALL mark white.

#### Scenario: Bright highlights
- **WHEN** parts of the photo are brighter than white
- **THEN** the histogram SHALL show them to the right of the line, up to three stops above white
- **THEN** the number for highlights SHALL be the part of the photo that is brighter than the screen
  can show

#### Scenario: HDR is off, or a soft proof is shown
- **WHEN** nothing on the screen is brighter than white
- **THEN** the histogram SHALL end at white

### Requirement: Custom Lens Profile Import

The system SHALL import one or more user-selected Lensfun XML or gzip-compressed XML files containing usable lens profiles. The complete file SHALL be validated before any profile from it is published or persisted.

#### Scenario: Import a custom profile
- **WHEN** a user chooses **Import…** in the Lens tab and selects a valid XML file
- **THEN** every usable lens in the file SHALL become available for manual selection
- **THEN** the import SHALL NOT automatically enable correction on the open photo

#### Scenario: Import compressed profiles
- **WHEN** a user selects a valid `.xml.gz` file, including one split across gzip members
- **THEN** all members SHALL be decoded and the combined XML SHALL be validated like plain XML

#### Scenario: Reject an invalid file
- **WHEN** the XML, required fields, calibration values, or supported models are invalid
- **THEN** no part of that file SHALL be added
- **THEN** the error SHALL identify the file and the existing library SHALL remain unchanged

#### Scenario: Incomplete gzip data
- **WHEN** a gzip member is malformed or non-gzip trailing data follows the members
- **THEN** the complete file SHALL be rejected rather than importing a valid-looking prefix

### Requirement: Custom Lens Profile Validation Limits

The system SHALL reject input above 16 MiB, decoded XML above 64 MiB, or an XML DOM above 250,000 nodes. A library SHALL contain at most 1,024 files and 256 MiB of decoded XML. Only implemented calibration models and finite correction values SHALL be used.

#### Scenario: Excessive input
- **WHEN** an input, decoded document, DOM node count, or library total exceeds its limit
- **THEN** the excess SHALL be rejected without changing the profile library or unbounded buffering

#### Scenario: Unsupported calibration
- **WHEN** a file contains an unsupported calibration model or a non-finite or overflowing numeric value
- **THEN** the complete file SHALL be rejected rather than silently applying a partial profile

#### Scenario: Overflow during correction
- **WHEN** photo metadata, sensor scaling, or actual slider settings make any calculation or intermediate value in the continuous sampling domain non-finite or outside the supported numeric range, including at an interior pixel or outside-photo filter margin, or make the gain negative or non-finite
- **THEN** the profile SHALL NOT be applied or rendered, non-finite f16 output SHALL NOT be returned, and the user SHALL be told
- **THEN** the GPU SHALL report an invalid actual f32 sample through its error readback rather than clamping it into a seemingly valid result
- **THEN** lens-driven mask updates and HDR gain-map rendering SHALL propagate the error without partially changing masks or returning an image

#### Scenario: Finite positive highlight clipping
- **WHEN** a valid correction produces finite positive color values above the f16 output range
- **THEN** the output SHALL be clipped to the finite f16 range rather than rejected solely for exceeding an arbitrary gain ceiling

#### Scenario: Invalid saved correction
- **WHEN** an older or damaged saved edit graph contains a correction outside the supported numeric range
- **THEN** opening, rendering, using a related tool, or creating a background preview SHALL return a visible error rather than silently disabling the correction, substituting identity coordinates, or showing only a generic placeholder

### Requirement: Imported Lens Selection and Matching

Imported lenses SHALL appear in the searchable lens list with an imported indicator. They SHALL participate in conservative EXIF lens, camera, mount, crop-factor, focal-length, and aperture matching. Uncertain or equal matches SHALL NOT be selected automatically.

#### Scenario: Choose an imported lens
- **WHEN** a user selects an imported lens from the list
- **THEN** the existing correction pipeline SHALL calculate and save its `LensProfile` values with the photo's edits

#### Scenario: Detect an imported lens
- **WHEN** photo metadata uniquely matches an imported lens
- **THEN** the lens SHALL be offered through the existing detection state
- **THEN** correction SHALL remain disabled until the user enables it

#### Scenario: Ambiguous metadata
- **WHEN** profiles or camera records with different mounts or crop factors match equally well
- **THEN** no lens SHALL be selected automatically

#### Scenario: Missing adapter information
- **WHEN** a known camera has no adapter record for its mount
- **THEN** lenses on unrelated mounts SHALL NOT match through that camera

#### Scenario: Imported fixed mount
- **WHEN** an imported camera or lens uses a lowercase fixed-lens mount
- **THEN** the bundled fixed-lens shortcut SHALL NOT bypass lens-name and ambiguity checks

#### Scenario: Import during a pending read
- **WHEN** profiles are imported after a photo is read but before its session opens
- **THEN** detection SHALL use the registry at session opening, not a cached read-ahead result

### Requirement: Custom Lens Profile Name Conflicts

Import SHALL NOT silently replace an existing profile. A display-name conflict SHALL receive the first free `Name 2`, `Name 3`, and so on. Same-name entries MAY share a resolved name only when they are exact duplicates or differ by sensor crop factor.

#### Scenario: Name already exists
- **WHEN** an imported lens name conflicts with a bundled or previously imported name
- **THEN** the existing profile SHALL remain unchanged
- **THEN** the imported group SHALL receive a free numbered name and the rename SHALL be reported

#### Scenario: Conflicting same-sensor measurements
- **WHEN** one file contains different measurements for the same lens name and crop factor
- **THEN** the complete file SHALL be rejected as ambiguous

### Requirement: Custom Lens Profile Persistence

Validated profiles SHALL be stored as normalized XML with contiguous sequence-prefixed content hashes. Files SHALL be written through a temporary file without overwriting an existing destination. Loading SHALL be all-or-nothing so damage cannot renumber remaining profiles.

#### Scenario: Restart after import
- **WHEN** the application restarts after a successful import
- **THEN** the imported lenses and their resolved names SHALL still be available
- **THEN** the bundled Lensfun database SHALL remain separate and unchanged

#### Scenario: Import the same content again
- **WHEN** a user imports XML identical to an already stored profile file
- **THEN** no duplicate lenses SHALL be added
- **THEN** every missing stored sequence containing that content SHALL be recreated and the result SHALL report the existing content

#### Scenario: Stored file is damaged or missing
- **WHEN** a stored file fails validation, its hash differs from its filename, or a sequence gap exists
- **THEN** the reload SHALL leave the previous imported collection unchanged and log the problem
- **THEN** bundled profiles and saved edits SHALL remain usable

#### Scenario: Fresh load is only partially readable
- **WHEN** a fresh load reads a valid earlier file before finding a later damaged file and the user reimports the earlier content
- **THEN** the import SHALL fail because the library is unreadable and SHALL NOT report the content as already imported

### Requirement: Custom Lens Profile Backup and Edit Independence

Catalog backups SHALL include a complete valid imported library as exact validated byte snapshots and restore it within the same file and decoded-size limits without overwriting existing files. Saved edit graphs SHALL retain their evaluated lens values independently of later profile-file availability.

#### Scenario: Restore a backup
- **WHEN** a backup containing imported lens profiles is restored
- **THEN** valid missing profile files SHALL be restored and published if the resulting library is valid
- **THEN** unsafe filenames, hash mismatches, invalid XML, excessive totals, and write failures SHALL be reported
- **THEN** an unreadable partial restore SHALL be cleaned up without replacing the previous library

#### Scenario: Identical content under different sequences
- **WHEN** a valid library or backup contains identical XML under different contiguous sequence names
- **THEN** backup and restore SHALL preserve every sequence name and the resolved conflict-name order

#### Scenario: Profile file is later unavailable
- **WHEN** a photo with a saved imported lens correction is reopened without its source XML file
- **THEN** its saved correction SHALL remain unchanged
- **THEN** no original image file SHALL be modified

### Requirement: Lens Profiles in Photos

The system SHALL correct distortion, color fringes, and vignetting with the values that a RAW photo
contains, as far as their meaning is known.

#### Scenario: Lens is missing in the database
- **WHEN** the user turns on **Use lens profile** for a photo with a lens that the database does not know
- **THEN** the values in the photo SHALL be used, and the panel SHALL say so

#### Scenario: Both are known
- **WHEN** the database knows the lens, and the photo also contains values
- **THEN** the database SHALL be used first, and the user SHALL be able to choose the other one

#### Scenario: Some values are missing
- **WHEN** the photo does not contain one kind of correction, or its meaning is not confirmed
- **THEN** its control SHALL be disabled

#### Scenario: Corrected already
- **WHEN** decoding a photo corrects the lens already, or only the preview of the camera can be shown
- **THEN** the values in the photo SHALL not be offered
### Requirement: Process-2012 Tone and White-Balance Mapping

Mapping version 1 SHALL map finite, in-range `crs:Exposure2012`, `crs:Contrast2012`, `crs:Highlights2012`, `crs:Shadows2012`, `crs:Whites2012`, `crs:Blacks2012`, `crs:Temperature`, and `crs:Tint` values into the corresponding base adjustments. Values outside Lumenark's representable ranges SHALL be reported and skipped rather than silently clamped.

#### Scenario: Independent golden tone mapping
- **WHEN** a golden fixture contains known Process-2012 tone and white-balance values
- **THEN** the resulting base adjustments SHALL equal independently calculated expected values
- **THEN** absent properties SHALL retain their starting values and present neutral values SHALL be applied intentionally

#### Scenario: Unrepresentable white balance
- **WHEN** a Camera Raw temperature or tint is outside Lumenark's representable adjustment range
- **THEN** that property SHALL remain unapplied and be reported
- **THEN** other valid supported properties SHALL remain eligible for mapping

### Requirement: Process-2012 Color and Detail Mapping

Mapping version 1 SHALL map finite, in-range `crs:Vibrance`, `crs:Saturation`, `crs:Sharpness`, `crs:SharpenRadius`, `crs:LuminanceNoiseReduction`, `crs:LuminanceNoiseReductionDetail`, and `crs:ColorNoiseReduction` values into the corresponding base adjustments. Invalid, duplicate, and out-of-range values SHALL be reported per property and skipped.

#### Scenario: Independent golden color and detail mapping
- **WHEN** a golden fixture contains known Process-2012 color, sharpening, and noise-reduction values
- **THEN** the resulting base adjustments SHALL equal independently calculated expected values

#### Scenario: Invalid and duplicate values
- **WHEN** a recognized property is non-numeric, non-finite, out of range, or duplicated across RDF descriptions
- **THEN** that property SHALL NOT be applied
- **THEN** the report SHALL identify the property and issue while other valid supported fields remain eligible for mapping

### Requirement: Unsupported Develop Semantics

Geometry, local masks, curves, named white-balance presets, color mixer/grading, darktable history, and unknown develop properties SHALL NOT be applied by mapping version 1. Each unsupported property SHALL be reported and preserved in the source XMP.

#### Scenario: Unsupported develop semantics
- **WHEN** a sidecar contains geometry, local masks, curves, named white-balance presets, color mixer/grading, darktable history, or unknown develop properties
- **THEN** those settings SHALL NOT be applied by mapping version 1
- **THEN** each unsupported property SHALL be reported and preserved in the source XMP

### Requirement: Mapping Does Not Claim Pixel Identity

Third-party parameter mappings SHALL be presented as compatibility mappings, not as guaranteed pixel-identical rendering. White-balance Kelvin conversion SHALL use Lumenark's existing representation and SHALL reject values that would require clamping.

#### Scenario: Approximation is explicit
- **WHEN** a user reviews a foreign develop compatibility report
- **THEN** the report SHALL identify the mapping version and any assumptions or unsupported fields
- **THEN** the report SHALL NOT claim that different applications render identically

### Requirement: Merge Photos to HDR
The system SHALL merge two to nine RAW photos of the same camera with different exposures into one photo that has the
light of all of them. Each part of the result SHALL come from the photos that recorded it best: bright parts from short
exposures, and dark parts from long ones, where noise is weakest. The brightness of the result SHALL be that of the photo with the
middle exposure. Photos that cannot be merged SHALL be refused with the reason before anything is written.

#### Scenario: More contrast than one photo can have
- **WHEN** the user merges a dark, a normal, and a bright photo of a room with a window
- **THEN** the result looks as bright as the normal photo
- **AND** a lower exposure shows what is outside of the window, and the shadows slider shows dark corners with less noise than
  in the normal photo

#### Scenario: Photos that do not fit
- **WHEN** the photos are from different cameras, have different sizes, have all the same exposure, are not RAW photos, or
  show something else
- **THEN** nothing is written, and the user reads which of these is the reason

### Requirement: Alignment of Merged Photos
The system SHALL move, turn, and distort photos so that they fit to each other before it merges them, unless the user turns this
off. If a photo has too little structure for that, merging SHALL use it as it is and tell the user.

#### Scenario: Taken by hand
- **WHEN** the camera moved a little between the photos
- **THEN** edges in the result are as sharp as in the photos

### Requirement: Movement in Merged Photos
The system SHALL use only the photo with the middle exposure where something moved between the photos, unless the user
turns this off, as far as that photo is not white there.

#### Scenario: Somebody walks through the picture
- **WHEN** a person is in a different place in each photo
- **THEN** the result shows the person once

### Requirement: Merge Photos to a Panorama
The system SHALL merge 2 to 40 overlapping RAW photos of the same camera into one wide photo, in one row or several, up to a full
circle, and in every order. It SHALL find the direction of the camera, the focal length, and the distortion of the lens from the photos
themselves. Photos that do not overlap enough, that were not taken from the same place, or that have different focal
lengths SHALL be refused with the reason, and with the name of the photo if it is a single one.

#### Scenario: Several photos side by side
- **WHEN** the user merges photos that each overlap with the next one
- **THEN** the result shows all of them with a level horizon, and edges are as sharp as in the photos

#### Scenario: A photo that does not belong to the others
- **WHEN** one of the photos shows something else
- **THEN** nothing is written, and the user reads which photo it is

### Requirement: Invisible Seams
The system SHALL balance the brightness of the photos and of the corners of the lens, let seams run where the photos look the same, and
spread the differences that are left. The brightness of the result SHALL be that of the photo in the middle.

#### Scenario: Automatic exposure
- **WHEN** the camera exposed each photo differently
- **THEN** the sky has no steps where one photo ends

#### Scenario: Somebody walks through the picture
- **WHEN** a person is in the part that two photos share, but in different places
- **THEN** the seam does not cut the person

### Requirement: Shape of a Panorama
The system SHALL offer a perspective, a cylinder, and a sphere as the projection, and choose one of them by how much the photos show unless
the user does. It SHALL leave out the empty parts at the edges, unless the user turns this off. A panorama SHALL have at most 200
megapixels and 60,000 pixels on a side, and be made smaller if it would have more.

#### Scenario: Wide view
- **WHEN** the photos show half of the horizon, and the projection is automatic
- **THEN** the result is a cylinder, in which upright lines stay straight

### Requirement: Merged Photos Are Edited like RAW Photos
The system SHALL write the result as a new DNG file with the light of the scene in the colors of the camera, with more than 16
stops of range, and with the camera, lens, and capture time of the photo with the middle exposure, or in the middle of a panorama. Profiles for lenses SHALL NOT be used for
panoramas, because their lens is corrected already. It SHALL never replace a file, and never
change the originals. If merging fails or is stopped, no file SHALL stay behind.

#### Scenario: Edit the result
- **WHEN** the user opens a merged photo
- **THEN** white balance, camera profiles for this camera, lens profiles, and highlights work as for a RAW photo

#### Scenario: Merge the same photos again
- **WHEN** a merged photo with this name exists
- **THEN** the new one gets another name
