# Masking Spec Changes

## ADDED Requirements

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
