# Spec Changes: UI Framework

## ADDED Requirements

### Requirement: Settings Window

All settings SHALL be in one window with pages that are grouped by topic. Settings that are also shown in a dialog
SHALL be the same in both.

#### Scenario: Change an import setting
- **WHEN** a user changes how files are imported on the Import page
- **THEN** the import view SHALL start with this choice

#### Scenario: Close with the keyboard
- **WHEN** the settings are open and the user presses Escape
- **THEN** the window SHALL close

### Requirement: Ways to Show Photos in the Library

The Library SHALL have buttons next to each other for the grid, the loupe, and the comparison of two photos. Stars,
labels, and flags SHALL be available in all of them.

#### Scenario: Rate while comparing
- **WHEN** a user compares two photos and clicks a star below them
- **THEN** the photo at the right SHALL get this rating

### Requirement: Names of History Steps

The history SHALL say what each step changed.

#### Scenario: Change the exposure
- **WHEN** a user changes the exposure of a photo
- **THEN** the new step SHALL be called "Exposure"

## MODIFIED Requirements

### Requirement: Keyboard Shortcut System

The application SHALL provide a comprehensive, user-customizable keyboard
shortcut system covering all frequently used operations. Shortcuts SHALL be
context-aware (different shortcuts active in different modules/views).

#### Scenario: Culling workflow
- **WHEN** a user reviews images in loupe view
- **THEN** they SHALL be able to flag (P/X), rate (0-5), color label (6-9),
  and advance (Right arrow) using only the keyboard
- **THEN** keys 6-9 SHALL set red, yellow, green, and blue by default, and the
  other labels SHALL be available for custom shortcuts

#### Scenario: Develop module shortcuts
- **WHEN** a user is in the Develop module
- **THEN** they SHALL be able to: toggle before/after (\\), cycle through
  layers (Tab), toggle layer visibility (V), show mask overlay (O),
  and reset current tool (Double-click slider label)

#### Scenario: View navigation shortcuts
- **WHEN** a user is navigating the library
- **THEN** they SHALL be able to: switch to grid (G), loupe (E), compare (C),
  enter focus mode (F), and toggle filmstrip (T)

#### Scenario: Customize shortcuts
- **WHEN** a user opens the keyboard shortcut settings
- **THEN** they SHALL see all available commands grouped by category
- **THEN** they SHALL be able to reassign any shortcut
- **THEN** conflicts SHALL be detected and highlighted
- **THEN** shortcuts SHALL be exportable/importable as a file for sharing

#### Scenario: Shortcut conflict resolution
- **WHEN** a user assigns a shortcut that conflicts with an existing one
- **THEN** the system SHALL warn about the conflict
- **THEN** the user SHALL choose to replace, merge (context-dependent), or cancel

#### Scenario: Same key in different modules
- **WHEN** a user assigns a key for the Library that is used only in Develop
- **THEN** both SHALL keep the key, and no conflict SHALL be shown

#### Scenario: No key
- **WHEN** a user removes the key of an action
- **THEN** the action SHALL have no shortcut, and SHALL stay available as a button
