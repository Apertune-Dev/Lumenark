# UI Framework Spec Changes

## ADDED Requirements

### Requirement: Switches

Settings that are on or off SHALL be shown as switches with a knob that is on the right if the setting is on. The state
SHALL be visible without relying on color. A click on the text SHALL change the setting as well, and the keyboard SHALL
work like for a check box.

#### Scenario: Turn a setting on
- **WHEN** a user clicks on a switch that is off, or on its text
- **THEN** the knob SHALL move to the right, and the switch SHALL get the accent color of the theme

#### Scenario: Different values
- **WHEN** several photos are selected, and only some of them are in a folder
- **THEN** the knob of the switch for this folder SHALL be in the middle
