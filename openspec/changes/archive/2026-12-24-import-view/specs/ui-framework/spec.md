# Delta: UI Framework

## ADDED Requirements

### Requirement: Import View

The Library module SHALL provide an Import view that opens inside the
main window for importing photos. A close/cancel button and the Esc key
SHALL close the view and return to the Library grid.

The view SHALL let the user choose the source of the photos (a folder,
or a camera / mass storage device, like the current import dialog), the
destination folder the photos are transferred to, and whether photos
are copied or moved. Moving SHALL remove a source file only after its
copy was verified, per the Non-Destructive Guarantee. The view SHALL
also let the user choose to create a new virtual folder in the catalog
that the imported photos are organized into.

The view SHALL show a thumbnail grid of the photos available at the
source, modeled on the Library grid. All listed photos SHALL be
selected by default, and only the selected photos SHALL be imported
when the user clicks Import. The view SHALL provide Select all and
Select none buttons.

The view SHALL offer a filter that shows only photos not yet imported
into the catalog, and a filter by file format (or all formats) when the
source contains photos in multiple formats.

#### Scenario: Open and close
- **WHEN** a user opens the Import view from the Library
- **THEN** the view SHALL open inside the main window
- **WHEN** the user presses Esc or clicks the close/cancel button
- **THEN** the view SHALL close and the Library grid SHALL be shown

#### Scenario: Choose source and destination
- **WHEN** a user chooses a folder or a camera as the source and a destination folder
- **THEN** the view SHALL list the photos found at the source as a thumbnail grid

#### Scenario: Copy or move
- **WHEN** the user chooses to copy the photos
- **THEN** the source files SHALL stay in place
- **WHEN** the user chooses to move the photos
- **THEN** each source file SHALL be removed only after its copy was verified

#### Scenario: Selection gates the import
- **WHEN** the view lists photos
- **THEN** all of them SHALL be selected by default
- **WHEN** the user clicks Select none and then selects some photos and clicks Import
- **THEN** only the selected photos SHALL be imported
- **WHEN** the user clicks Select all
- **THEN** all listed photos SHALL be selected

#### Scenario: Show only new photos
- **WHEN** the user enables the only-new filter
- **THEN** photos already imported into the catalog SHALL be hidden from the grid

#### Scenario: Filter by format
- **WHEN** the source contains photos in multiple formats, such as RAW and JPEG
- **THEN** the user SHALL be able to filter the grid by format or show all formats

#### Scenario: Organize into a virtual folder
- **WHEN** the user chooses to create a virtual folder for the import
- **THEN** the imported photos SHALL be organized into that virtual folder in the catalog
