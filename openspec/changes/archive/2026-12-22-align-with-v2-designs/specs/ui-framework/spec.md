## ADDED Requirements

### Requirement: Module Switcher

The UI SHALL provide a module switcher at the top right with Library, Develop,
Layers, and Export, in that order. The active module SHALL be highlighted with
the accent color.

#### Scenario: Switch module
- **WHEN** a user selects a module
- **THEN** its tools SHALL be shown and the open image SHALL stay open

### Requirement: Theme Legibility

Theme settings SHALL show the contrast ratio of text against its background, and
the system SHALL warn before saving a theme with a ratio below 4.5 to 1.

#### Scenario: Low contrast accent
- **WHEN** a user saves a theme whose accent text has a contrast of 3 to 1
- **THEN** the system SHALL warn that the text is too faint

### Requirement: Zoom Indicator

The canvas SHALL show the zoom as screen pixels per image pixel, and SHALL mark
when the image is fitted to the window.

#### Scenario: Fitted image
- **WHEN** an image is fitted to the window at 11% of its size
- **THEN** the indicator SHALL read "Fit 11%"

## MODIFIED Requirements

- **Keyboard Shortcut System**, culling scenario: keys 6-9 set red, yellow, green
  and blue. The other labels have no default key and can be assigned one.
- **Theme Customization**: the canvas background is a choice of neutral greys,
  because a tinted surround affects how the user judges color.
