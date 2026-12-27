# UI Framework Delta

## ADDED Requirements

### Requirement: Sections and Sliders

Groups of settings in Develop SHALL have a title over the whole width that hides or shows them with a click. A group
SHALL show a mark and a button to reset it only if it contains changes. Sliders SHALL use the width of the panel, and
SHALL be filled from the value that changes nothing.

#### Scenario: Reset a group
- **WHEN** a user changes the temperature
- **THEN** the title of the white balance SHALL show a mark and "Reset"
- **THEN** both SHALL disappear after a click on "Reset"

### Requirement: Size at the Start

The window SHALL start with room for the tool bar of Develop in one row. It SHALL fill the screen if it does not fit.

#### Scenario: Small screen
- **WHEN** the app starts on a screen with 1920 x 1080 pixels and a scaling of 150%
- **THEN** the window SHALL be maximized

## MODIFIED Requirements

### Requirement: Dockable Panel Layout

The UI SHALL provide dockable, resizable, and collapsible panels arranged in a
workspace similar to Lightroom/Capture One (library panel left, tools right,
filmstrip bottom, image canvas center).

#### Scenario: Rearrange panels
- **WHEN** a user drags a panel tab to a new dock position
- **THEN** the layout SHALL update and persist across sessions

#### Scenario: Collapse panel
- **WHEN** a user collapses a panel
- **THEN** the image canvas SHALL expand to fill the freed space

#### Scenario: Click on a title
- **WHEN** a user clicks on the title of a panel that is not on top of another one
- **THEN** the panel SHALL collapse, or open again

### Requirement: Switches

Settings that are on or off SHALL be shown as switches with a knob that is on the right if the setting is on. The state
SHALL be visible without relying on color. A click on the text SHALL change the setting as well, and the keyboard SHALL
work like for a check box. Below each other, the switches SHALL be at the end of the row, with the text at the start.
A choice between a few short values SHALL be shown as one bar with all of them.

#### Scenario: Turn a setting on
- **WHEN** a user clicks on a switch that is off, or on its text
- **THEN** the knob SHALL move to the right, and the switch SHALL get the accent color of the theme

#### Scenario: Different values
- **WHEN** several photos are selected, and only some of them are in a folder
- **THEN** the knob of the switch for this folder SHALL be in the middle

### Requirement: Develop Tool Bar

The Develop module SHALL show a bar above the photo with buttons for moving, cropping,
straightening, picking a neutral gray, brush, linear gradient, radial gradient, brightness range, and subject, and for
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
