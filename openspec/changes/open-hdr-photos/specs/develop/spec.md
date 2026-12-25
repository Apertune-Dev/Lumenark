# Develop Spec Changes

## ADDED Requirements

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
