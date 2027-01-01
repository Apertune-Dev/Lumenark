# Masking Spec

## Purpose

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

### Requirement: Edge-Aware Brush

The system SHALL provide a brush whose painted region stops at strong edges of the
unedited photo. The region SHALL NOT cross a place where brightness or color changes
strongly, and SHALL NOT reach beyond the area the round brush would cover. How strong
a change must be to stop the brush SHALL be adjustable, and so SHALL how gradually the
region ends at an edge. The brush SHALL work on the user's machine, without a network
connection, a download, or a provider that the user has to configure. The region SHALL
be computed from the unedited photo, and the stroke and its settings SHALL be stored
with it, so that the region can be computed again. The place where a stroke starts SHALL decide
on which side of an edge it stays.

#### Scenario: Paint across a boundary
- **WHEN** a user paints with the edge-aware brush over the line between a bright sky and a dark roof
- **THEN** the region SHALL cover the sky part of the stroke and SHALL stop at the roof line
- **THEN** the part of the stroke over the roof SHALL NOT be selected

#### Scenario: Paint on the other side
- **WHEN** the same stroke starts on the roof instead
- **THEN** the region SHALL cover the roof part of the stroke and SHALL NOT cover the sky

#### Scenario: No edge nearby
- **WHEN** a user paints where the photo has no strong edges
- **THEN** the region SHALL be the area of the round brush

#### Scenario: Weaker edges stop the brush
- **WHEN** a user lowers the strength of change that stops the brush
- **THEN** weaker edges SHALL stop the region as well

#### Scenario: Edits below the layer
- **WHEN** a user changes the exposure below a layer with an edge-aware region
- **THEN** the region SHALL NOT change

#### Scenario: Erase
- **WHEN** a user holds Alt when starting a stroke with the edge-aware brush
- **THEN** the edge-limited region of that stroke SHALL be removed from the mask, also where another area of the mask selects it

#### Scenario: Settings changed later
- **WHEN** a user changes the edge settings of a finished edge-aware component
- **THEN** the region SHALL be computed again from its stored stroke

#### Scenario: Painting goes on
- **WHEN** the region of a stroke is not computed yet
- **THEN** the user SHALL be able to continue painting
- **THEN** one undo SHALL remove the whole stroke with its region

#### Scenario: Same edits for another photo
- **WHEN** a layer template with an edge-aware region is used in another photo
- **THEN** the system SHALL compute the region again from the stored stroke in that photo

### Requirement: Similarity Brush

The system SHALL provide a brush that selects pixels by how similar their color is to
the color where a stroke starts, in the unedited photo. The mask SHALL select pixels
within the painted area whose color is similar; pixels outside the painted area SHALL
NOT be selected, however similar they are. Hue and saturation SHALL count more than
brightness, as in the color range mask. Strokes on similar colors SHALL share one
component of the mask, and a stroke on another color SHALL NOT change what earlier
strokes select, except in a component that intersects with others. Tolerance and smoothness SHALL stay adjustable after painting, and
the sampled colors SHALL be editable like the colors of a color range mask.

#### Scenario: Two colors in one stroke
- **WHEN** a user starts a stroke on a red jacket and paints over the grey background around it
- **THEN** only the pixels of the jacket within the stroke SHALL be selected

#### Scenario: Another color later
- **WHEN** the user then starts a stroke on the grey background elsewhere
- **THEN** the background within the first stroke SHALL stay unselected

#### Scenario: Back to an earlier color
- **WHEN** a user starts a stroke on a color that has a component already, after painting on others
- **THEN** the stroke SHALL belong to that component, unless a later component removes from it

#### Scenario: Paint and erase in turns
- **WHEN** a mask was painted only with the similarity brush, and a user erases a color that one component selects, and paints it again
- **THEN** both strokes SHALL belong to that component

#### Scenario: Light and shadow
- **WHEN** a user paints over the bright and the shaded side of the same colored object
- **THEN** both sides SHALL be selected, unless the shaded side is nearly black

#### Scenario: Tolerance changed later
- **WHEN** a user raises the tolerance after painting
- **THEN** more pixels within the painted area SHALL be selected, without new strokes

#### Scenario: Colors changed later
- **WHEN** a user adds a color with the eyedropper while holding Shift, or removes one
- **THEN** pixels within the painted area SHALL be selected by the new colors

#### Scenario: Same color in two places
- **WHEN** a photo shows the sampled color inside and outside the painted area
- **THEN** only the pixels inside the painted area SHALL be selected

#### Scenario: Erase
- **WHEN** a user holds Alt when starting a stroke with the similarity brush
- **THEN** the pixels within that stroke that are similar to the color where it starts SHALL be removed from the mask, also where another component of the mask selects them
- **THEN** the same stroke SHALL take back what it painted, with the tolerance that the component has

#### Scenario: Edits below the layer
- **WHEN** a user changes the exposure below a layer with a similarity brush component
- **THEN** the selected pixels SHALL NOT change

### Requirement: Dodging and Burning

The system SHALL offer a tool that makes parts of the photo lighter (dodge) or darker (burn) by painting, for all tones, or only for
shadows, midtones, or highlights. The first stroke SHALL create a normal layer for the chosen direction and tones, and later ones SHALL
use the same layer. Each stroke SHALL add to earlier ones, up to the full strength of the layer. One stroke SHALL be even, also where it
crosses itself. The tool SHALL keep its own brush settings. Strokes of other masks SHALL NOT add up.

#### Scenario: Painting a place several times
- **WHEN** a user dodges the same place with several weak strokes
- **THEN** it SHALL become lighter with each of them

#### Scenario: Only shadows
- **WHEN** a user burns shadows with a stroke over dark and bright parts
- **THEN** only parts that are dark in the unedited photo SHALL become darker

#### Scenario: Another choice
- **WHEN** a user changes the direction or the tones
- **THEN** new strokes SHALL go to another layer, and earlier ones SHALL stay as they are

#### Scenario: Removing some of it
- **WHEN** a user holds Alt when starting a stroke
- **THEN** the stroke SHALL make the change weaker there

#### Scenario: Continue later
- **WHEN** a user opens the photo again and chooses the tool
- **THEN** it SHALL continue on the layer for the same choice, unless the user renamed it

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

The system SHALL provide a color range mask using an eyedropper to sample one or more colors, with
adjustable tolerance and smoothness. Hue and saturation SHALL count more than brightness.

#### Scenario: Select skin tones
- **WHEN** a user samples a skin tone with the color range eyedropper and
  adjusts tolerance
- **THEN** pixels within the tolerance SHALL be selected for the mask

#### Scenario: Object in light and shadow
- **WHEN** a user samples the bright side of a colored object
- **THEN** its shaded side SHALL be selected as well, unless it is nearly black

#### Scenario: Add a color
- **WHEN** a user clicks on another color while holding Shift
- **THEN** pixels similar to either color SHALL be selected

### Requirement: Color Wheel Mask

The system SHALL provide a mask for a part of a color wheel, with a range of hues and a range of saturation. The colors
in the wheel SHALL look like those that are selected in the unedited photo. Brightness SHALL NOT matter.

#### Scenario: Select strong blues
- **WHEN** a user turns the range to blue, and moves its inner curve outwards
- **THEN** only saturated blue parts of the photo SHALL be selected, in light and in shadow

#### Scenario: Change the width
- **WHEN** a user drags one side of the range in the wheel
- **THEN** more or fewer hues SHALL be selected, and the other side SHALL stay where it is

#### Scenario: Range around red
- **WHEN** a range contains the hues on both sides of 0 degrees
- **THEN** it SHALL be one range without a gap

#### Scenario: Pick from the photo
- **WHEN** a user clicks on a color in the photo while the tool is active
- **THEN** the range SHALL move to its hue and SHALL include its saturation
- **THEN** a grey place SHALL NOT change the range, and the system SHALL say why

### Requirement: Mask Boolean Operations

The system SHALL support combining masks with add, subtract, and intersect
operations, allowing complex mask constructions from simple primitives.

#### Scenario: Subtract from mask
- **WHEN** a user has a radial gradient mask and subtracts a brush stroke
- **THEN** the brushed area SHALL be removed from the mask

### Requirement: Mask Refinement

The system SHALL provide feather and density/opacity controls for refining any mask after creation,
and edge smoothness for masks with luminance or color ranges.

#### Scenario: Feather a mask edge
- **WHEN** a user increases the feather slider on a brush mask
- **THEN** the mask edge SHALL become progressively softer

#### Scenario: Range in a noisy photo
- **WHEN** a user increases the edge smoothness of a mask with a color range
- **THEN** noise and fine texture SHALL no longer make holes in the mask
- **THEN** the photo itself SHALL NOT become smoother

### Requirement: AI Subject Masking

The system SHALL provide AI-powered subject detection that generates a mask
around detected people or prominent subjects. This SHALL route through the
AI provider system (see `ai-integration` spec).

#### Scenario: Auto-detect subject
- **WHEN** a user clicks "Select Subject" on a portrait photo
- **THEN** an AI provider SHALL generate a subject mask
- **THEN** the mask SHALL be editable like any manual mask
- **THEN** the provider used SHALL be logged in the operation history

### Requirement: Masks of the Sky

The system SHALL find the sky above the horizon with one click, and SHALL select it as the mask of a layer. It SHALL
work without a network connection, a download, or a provider that the user has to configure.

#### Scenario: Darken the sky
- **WHEN** a user clicks "Sky" on a landscape photo
- **THEN** the mask SHALL cover the sky with its clouds, and SHALL leave out what stands in front of it
- **THEN** the mask SHALL be editable with other areas, such as a brush

#### Scenario: Reflection in a lake
- **WHEN** a photo shows the sky and its reflection in water
- **THEN** the mask SHALL cover the sky above the horizon, and SHALL NOT cover the reflection

#### Scenario: Photo that was turned
- **WHEN** a user turned a photo by 90 degrees to make it upright
- **THEN** the system SHALL search for the sky at the top of the upright photo

#### Scenario: No sky
- **WHEN** a user clicks "Sky" for a photo without sky
- **THEN** the system SHALL say so, and SHALL NOT change the layers

#### Scenario: Same edits for another landscape
- **WHEN** a layer template with a mask of the sky is used in another photo
- **THEN** the system SHALL search for the sky in that photo
- **THEN** the layer SHALL be hidden if there is none

### Requirement: AI Background Masking

The system SHALL provide AI-powered background detection that generates a mask
covering everything except the main subject.

#### Scenario: Select the background
- **WHEN** a user selects the background of a photo with a clear subject
- **THEN** the mask SHALL cover the photo without the subject
- **THEN** the mask SHALL be editable like any manual mask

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

### Requirement: Mask Editing on the Photo

Gradients SHALL be editable with handles on the photo, and brush masks by
painting on it. This SHALL apply to every component of a mask, one at a time.
Handles and strokes SHALL be able to go beyond the edges of the photo. The rest
of the photo SHALL still be movable and zoomable.

#### Scenario: Fast drag
- **WHEN** a user drags a handle faster than the display is updated
- **THEN** the handle SHALL stay grabbed until the button is released

#### Scenario: Erase
- **WHEN** a user holds Alt when starting a brush stroke
- **THEN** the whole stroke SHALL remove from the mask

#### Scenario: Pick a brightness
- **WHEN** a user picks a point on the photo for a luminance range mask
- **THEN** the range SHALL be centered on the brightness of the photo there

### Requirement: Drawing Gradients

Users SHALL place gradients by dragging on the photo. A linear gradient SHALL go from the
start to the end of the drag. A radial gradient SHALL have its center at the start.

#### Scenario: Gradient for the sky
- **WHEN** a user drags from the top of the photo to the horizon with the linear gradient tool
- **THEN** the layer SHALL have its full effect at the top and none below the horizon

### Requirement: Subject Selection by Color

The system SHALL find a subject in a box that the user draws, on the user's machine and
without a trained model. It SHALL compare the colors inside and outside of the box.
Nothing outside of the box SHALL be selected, except for a soft edge. This does not replace
AI Subject Masking.

#### Scenario: Subject with its own colors
- **WHEN** a user draws a box around a rocket in front of the sky
- **THEN** the mask SHALL cover the rocket

#### Scenario: Incomplete selection
- **WHEN** a part of the subject is missing
- **THEN** the user SHALL be able to add another box or brush strokes to the same mask

#### Scenario: Nothing stands out
- **WHEN** the colors in the box do not differ from those around it
- **THEN** the system SHALL say so and leave the layers unchanged

### Requirement: Masks of People

The system SHALL find people in a photo, and SHALL select the whole person, head, hair, clothes, face skin, body skin,
eyes, irises, eyebrows, lips, or teeth as the mask of a layer. It SHALL work without a network connection, a
download, or a provider that the user has to configure. The system SHALL NOT recognize who somebody is.

#### Scenario: Smooth the skin of a face
- **WHEN** a user chooses "Face skin" for a portrait
- **THEN** the mask SHALL cover the face without eyes, eyebrows, and the mouth
- **THEN** the mask SHALL be editable with other areas, such as a brush

#### Scenario: Only one person
- **WHEN** a photo shows several people, and the user clicks on one of the faces that were found
- **THEN** the mask SHALL be limited to that person

#### Scenario: Nothing found
- **WHEN** a user chooses a part that the photo does not have
- **THEN** the system SHALL say so, and SHALL NOT change the layers

#### Scenario: Same edits for another portrait
- **WHEN** a layer template with a mask of hair is used in another photo
- **THEN** the system SHALL search for hair in that photo
- **THEN** the layer SHALL be hidden if there is none
