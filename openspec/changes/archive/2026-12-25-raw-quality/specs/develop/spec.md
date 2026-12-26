# Develop Spec Delta

## ADDED Requirements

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
