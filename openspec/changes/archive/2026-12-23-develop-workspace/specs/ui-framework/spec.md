# UI Framework Spec Delta

## MODIFIED Requirements

### Requirement: Module Switcher

The UI SHALL provide a module switcher at the top right with Library, Develop, and
Export, in that order. The active module SHALL be highlighted with the accent color.
Layers SHALL be part of the Develop module. Photos SHALL be added in the Library module
only. If the library is not available, it SHALL offer to open single photos.

#### Scenario: Switch module
- **WHEN** a user selects a module
- **THEN** its tools SHALL be shown and the open image SHALL stay open

## ADDED Requirements

### Requirement: Develop Tool Bar

The Develop module SHALL show a bar above the photo with buttons for moving, cropping,
straightening, brush, linear gradient, radial gradient, brightness range, and subject, and for
showing the photo without edits, the mask, and the filmstrip. The active tool SHALL be
highlighted. The buttons SHALL show icons only if there is no room for their names.

#### Scenario: Tool for an area with the background selected
- **WHEN** the background is selected and a user drags with the linear gradient tool
- **THEN** a new layer with this gradient as mask SHALL be created and selected

#### Scenario: Tool for an area with a layer selected
- **WHEN** a layer is selected and a user drags with the linear gradient tool
- **THEN** the gradient SHALL be added to the mask of this layer

### Requirement: Filmstrip

The Develop module SHALL show the photos that the library shows, in the same order, in a
strip below the photo that scrolls sideways. It SHALL highlight the open photo, show its
position, and offer its rating, color label, and flag. Users SHALL be able to hide it (T).

#### Scenario: Next photo
- **WHEN** a user presses the right arrow key, or the button for the next photo
- **THEN** the edits of the open photo SHALL be saved and the next photo SHALL open

#### Scenario: Stepping quickly
- **WHEN** a user goes on to another photo while one is loading
- **THEN** only the last chosen photo SHALL be loaded afterwards
