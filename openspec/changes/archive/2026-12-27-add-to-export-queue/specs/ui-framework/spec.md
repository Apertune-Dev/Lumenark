# UI Framework Delta

## MODIFIED Requirements

### Requirement: Export Module

The application SHALL provide a single Export module that contains all
export functionality, for one photo and for batches. The application
SHALL NOT provide separate export dialogs for single photos and batches.

The module SHALL show the photos queued for export with their thumbnails
and names, the export settings (format, quality, bit depth, color space,
resize, output sharpening, metadata, watermark, destination, and the
policy for existing files), and the available export presets. Selecting a preset SHALL apply
its settings to the shown controls. The export SHALL run as a background
job, like today.

Photos reach the module through a queue: an export action in Develop
adds the open photo, and an export action in the Library queues the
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

#### Scenario: Open the module with an open photo
- **WHEN** the queue is empty and a user opens the module from Develop
- **THEN** the photo that is open there SHALL be queued

#### Scenario: Open the module after an export
- **WHEN** all queued photos are exported, the user saw the result, and opens the module again
- **THEN** the queue SHALL count as empty

#### Scenario: Remove a photo from the queue
- **WHEN** a user removes a photo from the queue
- **THEN** the other queued photos SHALL stay queued
- **AND** the removed photo SHALL stay in the library

#### Scenario: Export photos from Develop
- **WHEN** a user clicks the export button above the photo in the Develop module
- **THEN** that photo SHALL be added to the queue, and the other queued photos SHALL stay queued
- **AND** Develop SHALL stay open, and the user SHALL be told how many photos are queued

#### Scenario: Add a photo during an export
- **WHEN** a user adds a photo from Develop while an export runs
- **THEN** it SHALL wait in the queue, and the next export SHALL leave out the finished photos

#### Scenario: Export a selection from the Library
- **WHEN** a user chooses to export the selected photos in the Library
- **THEN** the Export module SHALL open with the selection queued
- **AND** all queued photos SHALL be exported with the settings shown in the module

While an export runs, the module SHALL show the state of every photo and
the overall progress, and SHALL offer to cancel. Photos of one export
SHALL NOT replace each other, even if their file names are the same.

#### Scenario: Photos with the same file name
- **WHEN** a user exports two photos named `a.jpg` with the policy to overwrite files
- **THEN** both SHALL be written, the second one with a number in its name

#### Scenario: Cancel an export
- **WHEN** a user cancels a running export
- **THEN** it SHALL stop after the current photo, and exported files SHALL stay
- **AND** the user SHALL be able to export the remaining photos

#### Scenario: Retry failed photos
- **WHEN** some photos of an export failed
- **THEN** the module SHALL show why
- **AND** SHALL offer to export only those again

#### Scenario: Apply a preset
- **WHEN** a user selects an export preset in the Export module
- **THEN** the settings shown in the module SHALL change to the preset's settings

Users SHALL be able to save the shown settings as a named preset, and to
update, rename, and delete their presets. The folder SHALL only be saved
if the user chooses it. A preset SHALL NOT have the name of a built-in
one. Backups SHALL contain the presets.

#### Scenario: Save a preset
- **WHEN** a user saves the current settings as "Client" and applies it later
- **THEN** all settings SHALL be the same as when it was saved
- **AND** the folder SHALL only change if the preset contains one

#### Scenario: Change settings after applying a preset
- **WHEN** a user applies a preset and changes a setting
- **THEN** the module SHALL NOT show the preset as the current settings any more
- **AND** SHALL offer to update a preset of the user with them

#### Scenario: Rename a preset that a project uses
- **WHEN** a user renames an export preset that is set in a project
- **THEN** the project SHALL use the preset with its new name

#### Scenario: Preset of a project was deleted
- **WHEN** photos of a project are queued and its export preset does not exist
- **THEN** the settings SHALL stay, and the user SHALL be told

The application SHALL remember the export folder. If it does not exist
when an export starts, the export SHALL fail with a message, and the
folder SHALL NOT be created.

#### Scenario: Export to a drive that is not connected
- **WHEN** the remembered folder does not exist
- **THEN** no photo SHALL be exported, and the user SHALL be told why

#### Scenario: One place for export
- **WHEN** a user looks for export functionality
- **THEN** the Export module SHALL be the only place that offers it
