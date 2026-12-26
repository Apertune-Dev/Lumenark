# UI Framework Spec Delta

## ADDED Requirements

### Requirement: Develop Tabs

The Develop module SHALL group its settings beside the photo into tabs, each with an icon and
a name: Light, Color, Mask, Lens, Crop, and Info. A mark SHALL show which tabs contain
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
