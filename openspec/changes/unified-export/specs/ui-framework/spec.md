# Delta: UI Framework

## ADDED Requirements

### Requirement: Export Module

The application SHALL provide a single Export module that contains all
export functionality, for one photo and for batches. The application
SHALL NOT provide separate export dialogs for single photos and batches.

The module SHALL show the photos queued for export with their thumbnails
and names, the export settings (format, quality, bit depth, color space,
resize, output sharpening, destination, and the policy for existing
files), and the available export presets. Selecting a preset SHALL apply
its settings to the shown controls. The export SHALL run as a background
job, like today.

Photos reach the module through a queue: an export action in Develop
queues the open photo, and an export action in the Library queues the
selected photos. The user SHALL be able to remove single photos from the
queue, or all of them, without removing them from the library.

The switch to the Export module SHALL be disabled while there is nothing
to export, and SHALL tell the user why.

#### Scenario: Nothing to export
- **WHEN** the queue is empty and no photo is selected in the Library
- **THEN** the switch to the Export module SHALL be disabled

#### Scenario: Open the module with selected photos
- **WHEN** the queue is empty and a user opens the module from the Library
- **THEN** the selected photos SHALL be queued

#### Scenario: Remove a photo from the queue
- **WHEN** a user removes a photo from the queue
- **THEN** the other queued photos SHALL stay queued
- **AND** the removed photo SHALL stay in the library

#### Scenario: Export one photo from Develop
- **WHEN** a user chooses to export the photo open in the Develop module
- **THEN** the Export module SHALL open with that photo queued
- **AND** the export SHALL use the settings shown in the module

#### Scenario: Export a selection from the Library
- **WHEN** a user chooses to export the selected photos in the Library
- **THEN** the Export module SHALL open with the selection queued
- **AND** all queued photos SHALL be exported with the settings shown in the module

#### Scenario: Apply a preset
- **WHEN** a user selects an export preset in the Export module
- **THEN** the settings shown in the module SHALL change to the preset's settings

#### Scenario: One place for export
- **WHEN** a user looks for export functionality
- **THEN** the Export module SHALL be the only place that offers it
