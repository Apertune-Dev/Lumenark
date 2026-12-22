# Library Spec

Catalog-based digital asset management: tagging, rating, collections, search,
and metadata — the Lightroom Classic paradigm.

## Requirements

### Requirement: Catalog Database

The system SHALL maintain a catalog stored as a single SQLite database file
containing all image references, metadata, edit graphs, collections, and
application state.

#### Scenario: Create new catalog
- **WHEN** a user creates a new catalog
- **THEN** a single `.lumcat` file SHALL be created at the chosen location
- **THEN** the catalog SHALL be self-contained and portable

#### Scenario: Open existing catalog
- **WHEN** a user opens an existing catalog file
- **THEN** all images, edits, collections, and metadata SHALL be loaded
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

### Requirement: Collections and Smart Collections

The system SHALL support user-curated collections (manual image groups) and
smart collections (saved searches that update dynamically).

#### Scenario: Manual collection
- **WHEN** a user creates a collection "Best of 2025" and adds 20 images
- **THEN** the collection SHALL persist and be accessible from the library panel

#### Scenario: Smart collection
- **WHEN** a user creates a smart collection with rule
  "rating >= 4 AND keyword contains 'landscape' AND captured within last 30 days"
- **THEN** the collection SHALL automatically include all matching images
- **THEN** the membership SHALL update as images are added or edited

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
