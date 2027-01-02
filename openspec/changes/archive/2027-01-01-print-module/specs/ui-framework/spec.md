# Delta: UI Framework

## MODIFIED Requirements

### Requirement: Module Switcher

The UI SHALL provide a module switcher at the top right with Library, Develop,
Export, and Print, in that order. The active module SHALL be highlighted with
the accent color. Layers SHALL be part of the Develop module. Photos SHALL be
added in the Library module only. If the library is not available, it SHALL
offer to open single photos.

#### Scenario: Switch module
- **WHEN** a user selects a module
- **THEN** its tools SHALL be shown and the open image SHALL stay open

## ADDED Requirements

### Requirement: Print Module

The Print module SHALL show a settings panel (layout template, page setup,
color management, print sharpening, DPI, printer chooser, copies), a page
preview with optional guides (margins, cell borders — never printed), and a
filmstrip of the photos to print. The photos SHALL come from the current
Library selection or the open photo in Develop, with their current edits and
texts whenever the module is opened. Print settings SHALL persist
as named presets, stored like export presets.

#### Scenario: Print the library selection
- **WHEN** a user selects photos in the Library and opens the Print module
- **THEN** the selected photos SHALL appear in the filmstrip and on the page preview

#### Scenario: Print the open photo
- **WHEN** a user opens the Print module from Develop with a photo open
- **THEN** the open photo SHALL be the one composed on the page

#### Scenario: Missing photo
- **WHEN** the original of one of two photos was moved
- **THEN** the Print module SHALL say that one photo could not be loaded and will not be printed

#### Scenario: Back from Develop
- **WHEN** a user opens the Print module, changes the photo in Develop, and opens the Print module again
- **THEN** the preview and the print SHALL have the new edits

#### Scenario: Guides of a later page
- **WHEN** a user looks at the second page with guides, and its photo has another shape than that of the first page
- **THEN** the guides SHALL fit to the photo of the second page

#### Scenario: Guides are not printed
- **WHEN** a user enables margin and cell guides in the preview
- **THEN** the guides SHALL be visible in the preview
- **AND** the printed page or PDF SHALL NOT contain the guides
