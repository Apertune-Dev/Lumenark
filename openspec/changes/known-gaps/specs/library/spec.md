# Delta: Library

## ADDED Requirements

### Requirement: Remove Photos from the Library

The system SHALL allow removing the selected photos from the library, with a
visible control. This catalog-only action deletes their edits, ratings, and
keywords from the catalog. Files SHALL stay on disk and SHALL NOT be changed by
this action. Filesystem deletion SHALL require the separate **Move Photo Files
to OS Trash** action.

#### Scenario: Remove photos
- **WHEN** a user removes selected photos from the library
- **THEN** the system SHALL ask for a confirmation that says what is lost and that
  the files stay on disk
- **THEN** the photos SHALL disappear from all folders after it

#### Scenario: Virtual copies
- **WHEN** a user removes a photo that has virtual copies
- **THEN** copies that are not selected SHALL stay with their edits

#### Scenario: Open photo
- **WHEN** a removed photo is open in another module
- **THEN** it SHALL be closed

### Requirement: Move Virtual Folders

The system SHALL allow moving a virtual folder with its content into another one
or to the top level, by dragging it and with a menu.

#### Scenario: Move a folder
- **WHEN** a user drags the folder "Italy" onto "Trips"
- **THEN** "Italy" SHALL be a subfolder of "Trips", with its photos and subfolders
- **THEN** no file SHALL be moved

#### Scenario: Impossible target
- **WHEN** the target is the folder itself, inside of it, or a smart folder
- **THEN** moving SHALL NOT be possible

#### Scenario: Name is taken
- **WHEN** the target already has a folder with the same name
- **THEN** nothing SHALL change and the user SHALL be told why

## MODIFIED Requirements

### Requirement: Hierarchical Keywords / Tags

The system SHALL support a hierarchical keyword tree (e.g. `Places > Europe >
France > Paris`) with add, rename, move, merge, and delete operations. Upper and
lower case SHALL be the same when keywords are compared.

#### Scenario: Add hierarchical keyword
- **WHEN** a user adds the keyword "Places/Europe/France/Paris" to an image
- **THEN** the full hierarchy SHALL be created if it does not exist
- **THEN** the image SHALL be findable by searching any level of the hierarchy

#### Scenario: Rename keyword
- **WHEN** a user renames "France" to "French Republic"
- **THEN** all images tagged with the old keyword SHALL be updated
- **THEN** child keywords SHALL retain their parent relationship

#### Scenario: Merge keywords
- **WHEN** a user merges "Frankreich" into "France"
- **THEN** all photos with "Frankreich" SHALL have "France" instead
- **THEN** keywords inside of "Frankreich" SHALL be moved, and merged with those of
  the same name

#### Scenario: Delete keyword
- **WHEN** a user deletes a keyword
- **THEN** it and all keywords inside of it SHALL be removed from all photos, after a
  confirmation

### Requirement: Smart Folders

The system SHALL support smart folders: saved searches that are shown like virtual
folders and update dynamically. A rule consists of a place (all photos, photos in no
folder, a virtual folder, or a keyword) and the conditions of the filter bar, which
must all be met.

#### Scenario: Smart folder
- **WHEN** a user creates a smart folder with rule
  "rating >= 4 AND keyword contains 'landscape' AND captured within last 30 days"
- **THEN** the folder SHALL automatically include all matching photos
- **THEN** the membership SHALL update as photos are added or edited

#### Scenario: Create from the filter
- **WHEN** a user saves the active filter as a smart folder
- **THEN** the folder SHALL contain the photos that are shown, and later all others
  that match

#### Scenario: Change the rule
- **WHEN** a user edits the rule of a smart folder
- **THEN** the filter bar SHALL show it, and the change SHALL apply when it is saved

#### Scenario: Nesting
- **WHEN** a rule would be based on another smart folder
- **THEN** this SHALL NOT be allowed

#### Scenario: Place of the rule is deleted
- **WHEN** the folder or keyword that a rule is based on is deleted
- **THEN** the smart folder SHALL be empty until its rule is changed
