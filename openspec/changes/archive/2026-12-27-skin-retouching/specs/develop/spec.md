# Develop Spec Delta

## ADDED Requirements

### Requirement: Smooth Skin

The system SHALL provide smoothing of skin for the whole photo and for every layer, with settings for smoothness, even
color, how much of the pores stays, and the size of the largest unevenness. It SHALL look the same on the GPU and the
CPU.

#### Scenario: Pores and edges stay
- **WHEN** a user smooths skin with the pores kept
- **THEN** unevenness up to the chosen size SHALL get weaker
- **THEN** finer structure, and strong edges such as eyelids, SHALL stay

#### Scenario: Red areas
- **WHEN** a user only raises "Even color"
- **THEN** differences in color SHALL get weaker, and the structure of the brightness SHALL stay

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
