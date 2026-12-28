# UI Framework Spec Changes

## MODIFIED Requirements

### Requirement: Develop Tool Bar

The Develop module SHALL show a bar above the photo with buttons for moving, cropping,
straightening, picking a neutral gray, dodging and burning, brush, linear gradient, radial gradient, brightness range, and subject, and for
showing the photo without edits, the mask, and the filmstrip. The active tool SHALL be
highlighted with the accent color. What is shown SHALL be marked in another way, because several can be on. Related
buttons SHALL be in groups. The buttons SHALL show icons only if there is no room for their names, and the bar SHALL have
two rows if a narrow window has no room for one.

#### Scenario: Tool for an area with the background selected
- **WHEN** the background is selected and a user drags with the linear gradient tool
- **THEN** a new layer with this gradient as mask SHALL be created and selected

#### Scenario: Tool for an area with a layer selected
- **WHEN** a layer is selected and a user drags with the linear gradient tool
- **THEN** the gradient SHALL be added to the mask of this layer

#### Scenario: Pick a neutral gray
- **WHEN** a user clicks the button for gray, or presses its shortcut (W)
- **THEN** the tool SHALL become active, and the sliders of the white balance SHALL be shown
