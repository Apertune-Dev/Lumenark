# Delta: UI Framework

## ADDED Requirements

### Requirement: Erasing in the Repair Tool

The repair tool SHALL have a mode for erasing objects. Strokes SHALL be shown on the photo until the user starts erasing
with a button or a key. Until then, it SHALL be possible to remove the last stroke or all of them.

#### Scenario: Paint and erase
- **WHEN** a user paints over an object with several strokes, and chooses "Erase"
- **THEN** the network SHALL start only then
- **THEN** the progress SHALL be shown with a way to stop, and the window SHALL stay usable

## MODIFIED Requirements

### Requirement: Repair Tool

The tool bar SHALL have a tool for repairs (Q). While it is active, all repairs SHALL be shown as
outlines on the photo, and their settings SHALL replace the content of the tabs beside it.

#### Scenario: Select a repair
- **WHEN** a user clicks on the outline of a repair or inside it
- **THEN** its source SHALL be shown, and the settings SHALL change this repair

#### Scenario: Move
- **WHEN** a user drags a repair or its source
- **THEN** only the dragged one SHALL move, and the preview SHALL follow

#### Scenario: Erased object
- **WHEN** a user clicks on an erased object
- **THEN** it SHALL be possible to delete it, but not to move it or change its size, and no source SHALL be shown

#### Scenario: Other source
- **WHEN** a user chooses "Other source"
- **THEN** the area SHALL be replaced with a different part of the photo

#### Scenario: Keys
- **WHEN** a user presses the keys for the brush size or for deleting while the tool is active
- **THEN** they SHALL change the repair, and not a brush or layer
