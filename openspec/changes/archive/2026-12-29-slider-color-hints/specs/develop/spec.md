## ADDED Requirements

### Requirement: Color Hints on Sliders

The bars of sliders that change colors SHALL show the colors that each direction leads to. This SHALL
include temperature, tint, vibrance, saturation, the color mixer, the colors of black and white, and
the hue and saturation of color grading, for the whole photo and for layers. If such a slider has a
neutral position between its ends, a mark SHALL show it.

#### Scenario: White balance
- **WHEN** a user looks at the temperature and tint sliders
- **THEN** the temperature SHALL go from blue to amber, and the tint from green to magenta

#### Scenario: Color mixer
- **WHEN** a user chooses another color in the color mixer
- **THEN** the hue slider SHALL show the colors next to it at its ends
- **THEN** the saturation and luminance sliders SHALL show the chosen color
