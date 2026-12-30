# Library Spec Changes

## ADDED Requirements

### Requirement: Shot Details of the Selected Photo

The Library SHALL show how one selected photo was taken without opening it: the capture time, the
camera, the lens, the focal length, the aperture, the ISO value, the shutter speed, the format, the
size, and the name of the place at its location. A value that is not known SHALL NOT be shown as an
empty row. Finding the name of the place SHALL NOT send the location to another computer.

Reading the file SHALL NOT block the window, and SHALL NOT start for photos that are selected only
briefly.

#### Scenario: Photo with camera data
- **WHEN** a user selects one photo whose file contains the camera, the lens, and the exposure
- **THEN** the Library SHALL show them next to the grid, without opening the photo in Develop

#### Scenario: Moving through many photos
- **WHEN** a user moves through photos quickly with the arrow keys
- **THEN** the Library SHALL read only the file of a photo that stays selected

#### Scenario: File is not available
- **WHEN** the file of the selected photo is missing or only on another computer
- **THEN** the Library SHALL show what the catalog knows, such as the camera and the lens
- **THEN** it SHALL omit the exposure

#### Scenario: Location was changed
- **WHEN** a user changes or removes the location of a photo in the Library
- **THEN** the name of the place SHALL be that of the new location, or SHALL be omitted
