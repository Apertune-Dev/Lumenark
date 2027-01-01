# Delta: UI Framework

## MODIFIED Requirements

### Requirement: Info Panel Shot Data

The History tab of the Develop module SHALL show what is known about the photo
below the snapshots and steps: its file, size, and capture time, the camera and
lens data, and the ISO and the shutter speed when its metadata contains them.
A value that the metadata does not contain SHALL NOT be shown as an empty row.

#### Scenario: ISO and shutter speed
- **WHEN** a user opens the History tab of a photo whose metadata contains ISO 400 and a shutter speed of 1/250 s
- **THEN** the panel SHALL show the ISO and the shutter speed next to the camera and lens data

#### Scenario: Missing values
- **WHEN** the metadata of a photo does not contain an ISO or a shutter speed
- **THEN** the panel SHALL omit the row of the missing value

#### Scenario: Long history
- **WHEN** a photo has more steps than fit into the panel
- **THEN** the user SHALL reach the photo info by scrolling, or by closing the list of steps

#### Scenario: Locked photo
- **WHEN** a user may not change a photo of a shared project
- **THEN** the photo info SHALL stay readable, and the history SHALL NOT change the photo

### Requirement: Develop Tabs

The Develop module SHALL group its settings beside the photo into tabs, each with an icon and
a name: Looks, Light, Color, Detail, Mask, Lens, Crop, and History. A mark SHALL show which tabs contain
changes. The app SHALL remember the tab.

#### Scenario: Tabs for layers
- **WHEN** Light, Color, or Mask is open
- **THEN** the layer stack SHALL be visible and the settings SHALL belong to the selected layer

#### Scenario: Crop
- **WHEN** a user opens the Crop tab or chooses the crop tool
- **THEN** both SHALL be active, and closing one SHALL close the other
- **THEN** the previous tab SHALL be shown afterwards

#### Scenario: Paint a mask
- **WHEN** a user chooses the brush
- **THEN** the Mask tab with the settings of the brush SHALL open

#### Scenario: Looks and presets
- **WHEN** a user opens the Looks tab
- **THEN** the camera profile, the looks, and the presets SHALL be shown, without the layer stack
- **THEN** the other tabs SHALL NOT show them

#### Scenario: Tool with settings in a tab
- **WHEN** the tool for cropping, repairs, picking a color, or color charts is active, and the user opens another tab
- **THEN** the tool SHALL end, because its settings are in the tab that closes
- **THEN** the brush SHALL stay active, so that the user can paint while changing the light of a layer

#### Scenario: Tab of an older version
- **WHEN** the Info tab of an older version was open last
- **THEN** the History tab SHALL open, which has its content
