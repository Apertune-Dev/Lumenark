## MODIFIED Requirements

### Requirement: Drag and Drop Import

The system SHALL let the user drag files from the file browser of the operating
system onto the Library module and SHALL open the import view with exactly these
files as the source of the import. This SHALL work on Windows, macOS, and Linux, with
both Wayland and X11. It SHALL NOT import anything before the user
starts the import there. Dropping SHALL never modify, move, or delete an original
file.

#### Scenario: Drop files on the Library
- **WHEN** a user drops one or more image files on the Library module
- **THEN** the import view SHALL open with exactly these files as its source
- **THEN** the photos SHALL be shown there like the photos of a scanned folder, with
  thumbnails, duplicate checks, and RAW+JPEG pairs combined as usual
- **THEN** the import SHALL start only when the user confirms it in the import view

#### Scenario: Dropped files from several folders
- **WHEN** the dropped files lie in different folders
- **THEN** each file SHALL keep its own path
- **THEN** referencing SHALL catalog each file in place, and copying SHALL copy each
  file to the chosen destination like a folder import does

#### Scenario: Drop a single folder
- **WHEN** a user drops exactly one folder on the Library module
- **THEN** the import view SHALL open with this folder as its source, like typing its
  path does

#### Scenario: Drop on a folder
- **WHEN** a user drops files on a virtual folder or project in the sidebar that photos can be added to
- **THEN** the import view SHALL suggest this folder for the photos
- **WHEN** the user drops them on "All photos" or "In no folder"
- **THEN** the import view SHALL suggest no folder
- **WHEN** the user drops them anywhere else in the Library, or the system does not tell where
- **THEN** the import view SHALL suggest the selected folder

#### Scenario: Files above the window
- **WHEN** files of another program are above the Library
- **THEN** the folder that would receive them, or else the Library, SHALL be highlighted

#### Scenario: Drop that mixes files and folders
- **WHEN** a drop contains both files and folders, or more than one folder
- **THEN** nothing SHALL be imported
- **THEN** the user SHALL see a message that asks for files or a single folder

#### Scenario: Drop while an import runs
- **WHEN** a user drops files while an import is running
- **THEN** the running import SHALL continue unchanged
- **THEN** the user SHALL be asked to wait until it is finished

#### Scenario: Drop on another module
- **WHEN** a user drops files on a module other than the Library
- **THEN** nothing SHALL happen

#### Scenario: Files that cannot be imported
- **WHEN** a dropped file does not exist, is in an unsupported format, or cannot be
  read
- **THEN** it SHALL be listed as failed or unsupported in the import view and the
  import report, like such files of a folder import
- **THEN** the other dropped files SHALL continue normally

#### Scenario: Dropped file on a camera or memory card
- **WHEN** a dropped file lies on a camera or memory card
- **THEN** copying to a destination folder SHALL be required, like for a camera
- **THEN** the catalog SHALL NOT reference the file on the card

#### Scenario: Continue an interrupted import of dropped files
- **WHEN** the application ends during an import of dropped files and the user
  continues it
- **THEN** each file SHALL be in the library exactly once
- **THEN** files whose drive is not connected SHALL stay interrupted, and the system
  SHALL say which file is missing

#### Scenario: Recreate folders of dropped files
- **WHEN** the user lets the import recreate the folder structure as virtual folders
- **THEN** each dropped file SHALL be filed under the name of its own parent folder
