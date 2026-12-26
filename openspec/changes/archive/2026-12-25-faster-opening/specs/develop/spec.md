# Spec Changes: Develop

## ADDED Requirements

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
