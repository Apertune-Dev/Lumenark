# Develop Spec Delta

## ADDED Requirements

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
