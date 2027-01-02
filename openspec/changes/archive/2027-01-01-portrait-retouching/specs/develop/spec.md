# Delta: Develop

## MODIFIED Requirements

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

## ADDED Requirements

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
