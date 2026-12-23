# Library Spec

Catalog-based digital asset management: tagging, rating, virtual folders, search,
and metadata — the Lightroom Classic paradigm.

## Requirements

### Requirement: Catalog Database

The system SHALL maintain a catalog stored as a single SQLite database file
containing all image references, metadata, edit graphs, virtual folders, and
application state.

#### Scenario: Create new catalog
- **WHEN** a user creates a new catalog
- **THEN** a single `.lumcat` file SHALL be created at the chosen location
- **THEN** the catalog SHALL be self-contained and portable

#### Scenario: Open existing catalog
- **WHEN** a user opens an existing catalog file
- **THEN** all images, edits, virtual folders, and metadata SHALL be loaded
- **THEN** missing image files SHALL be flagged with their last known path

### Requirement: Catalogs from Before the Rename

The application was called Apertune. It SHALL keep edits saved under that name.

#### Scenario: First start after the rename
- **WHEN** no Lumenark catalog exists and a default Apertune catalog does
- **THEN** the application SHALL start with a copy of the Apertune catalog
- **THEN** the Apertune catalog SHALL NOT be changed

#### Scenario: Copy fails
- **WHEN** the Apertune catalog cannot be copied
- **THEN** the application SHALL report the error
- **THEN** it SHALL NOT create an empty catalog in its place

### Requirement: Catalog Schema Upgrades

The system SHALL upgrade older catalogs to the current schema when they are
opened, and SHALL refuse to open catalogs created by a newer schema version.

#### Scenario: Older catalog
- **WHEN** a catalog with an older schema version is opened
- **THEN** all pending migrations and the version update SHALL be applied atomically

#### Scenario: Newer catalog
- **WHEN** a catalog with a newer, unsupported schema version is opened
- **THEN** the system SHALL report an error and leave the catalog unchanged

### Requirement: Star Ratings

The system SHALL support 0–5 star ratings on every image, filterable and
sortable.

#### Scenario: Rate image
- **WHEN** a user assigns 4 stars to an image
- **THEN** the rating SHALL persist in the catalog
- **THEN** the image SHALL appear when filtering by "4 stars and above"

### Requirement: Color Labels

The system SHALL support assigning one of 7 color labels (red, orange, yellow,
green, blue, purple, magenta) or no label to each image.

#### Scenario: Filter by color label
- **WHEN** a user filters the library by the "green" label
- **THEN** only images with the green label SHALL be displayed

### Requirement: Flags (Pick / Reject)

The system SHALL support pick/reject flagging for culling workflows.

#### Scenario: Culling
- **WHEN** a user flags an image as "pick" or "reject"
- **THEN** the flag SHALL persist and be filterable
- **THEN** a "picks only" filter SHALL be available as a one-click preset

### Requirement: Hierarchical Keywords / Tags

The system SHALL support a hierarchical keyword tree (e.g. `Places > Europe >
France > Paris`) with add, rename, merge, and delete operations.

#### Scenario: Add hierarchical keyword
- **WHEN** a user adds the keyword "Places/Europe/France/Paris" to an image
- **THEN** the full hierarchy SHALL be created if it does not exist
- **THEN** the image SHALL be findable by searching any level of the hierarchy

#### Scenario: Rename keyword
- **WHEN** a user renames "France" to "French Republic"
- **THEN** all images tagged with the old keyword SHALL be updated
- **THEN** child keywords SHALL retain their parent relationship

### Requirement: Virtual Folders

The library SHALL organize photos in virtual folders. A virtual folder exists only
in the catalog. It SHALL be independent of where files are stored, and SHALL
be nestable to any depth. A photo SHALL be able to be in any number of virtual
folders at the same time, or in none. Virtual folders take the place of
collections in other applications.

Adding photos to virtual folders, removing them, and changing the folders
SHALL NEVER move, copy, rename, or delete a file.

#### Scenario: Photo in several folders
- **WHEN** a user adds a photo that is in "Italy" to "Best of 2025" as well
- **THEN** the photo SHALL be shown in both folders
- **THEN** ratings and edits made in one folder SHALL be visible in the other
- **THEN** the file SHALL stay where it is

#### Scenario: Nested folders
- **WHEN** a user selects a folder that has subfolders
- **THEN** the grid SHALL show the photos of the folder and of all its subfolders,
  each photo once

#### Scenario: Remove from a folder
- **WHEN** a user removes a photo from a virtual folder
- **THEN** it SHALL stay in its other folders and in "All photos"

#### Scenario: Delete a folder
- **WHEN** a user deletes a virtual folder
- **THEN** its subfolders SHALL be deleted as well, after a confirmation
- **THEN** all of its photos SHALL stay in the library

### Requirement: Smart Folders

The system SHALL support smart folders: saved searches that are shown like virtual
folders and update dynamically.

#### Scenario: Smart folder
- **WHEN** a user creates a smart folder with rule
  "rating >= 4 AND keyword contains 'landscape' AND captured within last 30 days"
- **THEN** the folder SHALL automatically include all matching photos
- **THEN** the membership SHALL update as photos are added or edited

### Requirement: Full-Text Search

The system SHALL provide full-text search across filenames, keywords, captions,
EXIF data (camera model, lens), and custom metadata fields.

#### Scenario: Search by camera
- **WHEN** a user searches for "EOS R5"
- **THEN** all images captured with that camera SHALL be returned

#### Scenario: Combined search
- **WHEN** a user searches for "Paris sunset rating:5"
- **THEN** images matching all criteria SHALL be returned, ranked by relevance

### Requirement: Metadata Viewing and Editing

The system SHALL display and allow editing of EXIF, IPTC, and XMP metadata,
including camera data, capture time, GPS coordinates, copyright, and custom fields.

#### Scenario: Edit IPTC copyright
- **WHEN** a user edits the IPTC copyright field for selected images
- **THEN** the change SHALL be stored in the catalog
- **THEN** the change SHALL optionally be written to XMP sidecars (if enabled)

#### Scenario: Metadata template
- **WHEN** a user applies a metadata template during import or on demand
- **THEN** the template fields SHALL be written to all selected images

### Requirement: Virtual Copies / Variants

The system SHALL support creating multiple independent edit variants of the
same source image without duplicating the file.

#### Scenario: Create variant
- **WHEN** a user creates a virtual copy of an image and applies different edits
- **THEN** both variants SHALL reference the same original file
- **THEN** each variant SHALL maintain its own independent edit graph

### Requirement: XMP Sidecar Support

The system SHALL optionally read from and write to XMP sidecar files alongside
originals, enabling portability with other applications (Lightroom, darktable).

#### Scenario: Write sidecar
- **WHEN** XMP sidecar writing is enabled and a user edits an image
- **THEN** the edit settings SHALL be written to `<filename>.xmp` alongside the original

#### Scenario: Read sidecar
- **WHEN** a user imports an image that has an existing XMP sidecar
- **THEN** compatible edit settings SHALL be imported into the Lumenark edit graph
- **THEN** incompatible settings SHALL be reported in an import note

### Requirement: Duplicate Photo Detection

The system SHALL detect visually similar or identical photos in the catalog
using perceptual hashing, beyond exact file duplicates.

#### Scenario: Find similar images
- **WHEN** a user runs "find duplicates" on a folder
- **THEN** groups of visually similar images SHALL be presented for review

### Requirement: Catalog Backup and Restore

The system SHALL support creating timestamped backups of the catalog file and
restoring from backup.

#### Scenario: Scheduled backup
- **WHEN** catalog backup is enabled with a daily schedule
- **THEN** a backup SHALL be created on exit or at the scheduled time
- **THEN** old backups SHALL be pruned according to the retention policy

### Requirement: Grid, Loupe, and Compare Views

The library SHALL provide grid view (thumbnails), loupe view (single image),
and compare view (two images side by side) with synchronized zoom.

#### Scenario: Compare view
- **WHEN** a user selects two images and enters compare view
- **THEN** both images SHALL be displayed side by side with synchronized
  zoom and pan

### Requirement: Library as Default View on Startup

The application SHALL open to the Library module by default, displaying all
imported photos in the grid view. The user SHALL be able to change the
default module in settings.

#### Scenario: First launch
- **WHEN** the application starts for the first time
- **THEN** the Library module SHALL be displayed with an empty state
  prompting the user to import photos

#### Scenario: Subsequent launches
- **WHEN** the application starts and the catalog contains images
- **THEN** the Library module SHALL be displayed showing all imported photos
  in the grid view
- **THEN** the most recently used filter and sort order SHALL be restored

### Requirement: Assign Photos to Folders and Keywords

The system SHALL support assigning one or more selected photos to virtual folders and
keywords, by dragging them from the grid to the sidebar and with a menu.

#### Scenario: Drag photos to a virtual folder
- **WHEN** a user drags one or more selected photos from the grid onto a folder
- **THEN** all of them SHALL be added to this folder
- **THEN** they SHALL stay in the folders they were in before
- **THEN** a visual indication SHALL confirm the assignment

#### Scenario: Choose several folders
- **WHEN** a user opens the folder menu for the selected photos
- **THEN** it SHALL show for each folder whether all, some, or none of them are in it
- **THEN** the user SHALL be able to change several folders without closing the menu

#### Scenario: Drag photos to a smart folder
- **WHEN** a user drags photos onto a smart folder
- **THEN** this SHALL NOT be allowed (membership is rule-based)

#### Scenario: Drag photos to a keyword
- **WHEN** a user drags one or more photos from the grid onto a keyword
- **THEN** the keyword SHALL be added to all dragged photos

### Requirement: Projects

A project SHALL be a virtual folder at the top level with settings of its own, for a
body of work (e.g. a client engagement or personal series). Everything that applies
to virtual folders SHALL apply to projects: a photo can be in several of them.

#### Scenario: Create project
- **WHEN** a user creates a project "Wedding — Smith 2025"
- **THEN** the project SHALL appear in the sidebar above other folders
- **THEN** it SHALL be able to contain virtual folders and smart folders

#### Scenario: Project-scoped view
- **WHEN** a user selects a project in the sidebar
- **THEN** the grid SHALL show only photos in the project and its folders
- **THEN** the filter bar SHALL scope its facets to the project

#### Scenario: Project settings
- **WHEN** a user configures a project
- **THEN** the project SHALL support its own default develop preset,
  export preset, and watermark
- **THEN** these settings SHALL apply when working within the project

### Requirement: Library Filter Bar

The library SHALL provide a filter bar above the grid view with quick-access
controls for the most common filters.

#### Scenario: Filter by rating
- **WHEN** a user clicks a star rating in the filter bar
- **THEN** the grid SHALL show only photos with that rating or higher
- **THEN** clicking again SHALL clear the filter

#### Scenario: Filter by color label
- **WHEN** a user clicks a color label dot in the filter bar
- **THEN** the grid SHALL show only photos with that color label

#### Scenario: Filter by flag
- **WHEN** a user clicks the pick/reject flag icons in the filter bar
- **THEN** the grid SHALL show only photos with that flag state

#### Scenario: Combined filters
- **WHEN** a user applies multiple filters (e.g. 4+ stars AND green label)
- **THEN** the grid SHALL show only photos matching ALL active filters
- **THEN** the active filter count SHALL be displayed
- **THEN** a "clear all filters" button SHALL reset the view

#### Scenario: Filter by date range
- **WHEN** a user selects a date range in the filter bar
- **THEN** the grid SHALL show only photos captured within that range

### Requirement: Folder Tree Panel

The library SHALL provide a panel in the sidebar with the tree of virtual folders.

#### Scenario: Browse by folder
- **WHEN** a user clicks a folder in the folder tree
- **THEN** the grid SHALL show only photos in that folder and its subfolders
- **THEN** subfolders SHALL be expandable and collapsible

#### Scenario: Folder context menu
- **WHEN** a user right-clicks a folder in the tree
- **THEN** options SHALL include: import into folder, new subfolder, rename, and delete

### Requirement: File Locations

The library SHALL show where the file of a photo is stored, separate from virtual
folders. The application SHALL NOT move files after the import.

#### Scenario: Show the location
- **WHEN** a user points at a photo in the grid
- **THEN** the path of its file SHALL be shown

#### Scenario: Missing file
- **WHEN** the file of a photo no longer exists at its path
- **THEN** the photo SHALL be displayed with a missing indicator
- **THEN** the user SHALL be able to choose the new location of the file, or of the disk
  folder for all photos in it
