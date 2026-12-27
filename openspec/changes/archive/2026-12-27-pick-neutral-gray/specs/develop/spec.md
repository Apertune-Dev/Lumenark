# Develop Delta

## MODIFIED Requirements

### Requirement: White Balance

The system SHALL provide white balance correction with a temperature and a tint
slider. For photos that are not RAW, both SHALL be relative to the photo as it was
taken. For RAW photos, the temperature SHALL be in Kelvin, with presets (Daylight,
Cloudy, Shade, Tungsten, Fluorescent, Flash, Custom). An eyedropper tool SHALL set the
white balance from a clicked pixel.

#### Scenario: Eyedropper WB
- **WHEN** a user clicks a neutral gray area with the WB eyedropper
- **THEN** the temperature and tint SHALL adjust to neutralize the clicked color

#### Scenario: Eyedropper on a dark area
- **WHEN** a user clicks an area that is too dark to have a visible color
- **THEN** the white balance SHALL NOT change
- **THEN** the user SHALL be asked to choose a brighter area

#### Scenario: Eyedropper on a burned out area
- **WHEN** a user clicks an area that is so bright that its color is lost
- **THEN** the white balance SHALL NOT change
- **THEN** the user SHALL be asked to choose a darker area

#### Scenario: Eyedropper with a camera profile
- **WHEN** a RAW photo uses a camera profile and a user clicks a neutral gray area
- **THEN** this area SHALL be gray in the photo as it is shown and exported

#### Scenario: Color at the pointer
- **WHEN** the eyedropper is active and the pointer is over the photo
- **THEN** the app SHALL show the color there with its red, green, and blue values, and whether it can be used

#### Scenario: Color that is not gray
- **WHEN** a user clicks a color that is too strong for the range of the sliders
- **THEN** the app SHALL say that the white balance is at its limit

### Requirement: White Balance of Layers

Picking a grey for a layer SHALL set what is missing after the white balance of the background.

#### Scenario: Second light source
- **WHEN** a user picks a grey in the area of a layer
- **THEN** that spot SHALL become neutral if the background and this layer are the only changes

#### Scenario: Layer without a white balance
- **WHEN** a group or an effect is selected and a user picks a grey
- **THEN** the white balance of the background SHALL change
