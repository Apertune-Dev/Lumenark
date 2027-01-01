# Delta: Develop

## MODIFIED Requirements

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
