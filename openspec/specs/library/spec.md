# Library Spec

## Purpose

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

### Requirement: Full-Text Search

The system SHALL provide full-text search across filenames, keywords, captions,
EXIF data (camera maker, camera model, lens), and custom metadata fields. Each word SHALL be
found as a part of any of them, without regard to upper and lower case.

#### Scenario: Search by camera
- **WHEN** a user searches for "EOS R5"
- **THEN** all images captured with that camera SHALL be returned

#### Scenario: Search by maker and lens
- **WHEN** a user searches for "canon 50mm"
- **THEN** images captured with a camera of that maker and a lens whose name contains "50mm" SHALL be returned

#### Scenario: Camera in the rule of a smart folder
- **WHEN** a user saves a search for a camera as a smart folder
- **THEN** the smart folder SHALL contain the images captured with that camera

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

### Requirement: Shot Details of the Selected Photo

The Library SHALL show how one selected photo was taken without opening it: the capture time, the
camera, the lens, the focal length, the aperture, the ISO value, the shutter speed, the format, the
size, and the name of the place at its location. A value that is not known SHALL NOT be shown as an
empty row. Finding the name of the place SHALL NOT send the location to another computer.

Reading the file SHALL NOT block the window, and SHALL NOT start for photos that are selected only
briefly.

#### Scenario: Photo with camera data
- **WHEN** a user selects one photo whose file contains the camera, the lens, and the exposure
- **THEN** the Library SHALL show them next to the grid, without opening the photo in Develop

#### Scenario: Moving through many photos
- **WHEN** a user moves through photos quickly with the arrow keys
- **THEN** the Library SHALL read only the file of a photo that stays selected

#### Scenario: File is not available
- **WHEN** the file of the selected photo is missing or only on another computer
- **THEN** the Library SHALL show what the catalog knows, such as the camera and the lens
- **THEN** it SHALL omit the exposure

#### Scenario: Location was changed
- **WHEN** a user changes or removes the location of a photo in the Library
- **THEN** the name of the place SHALL be that of the new location, or SHALL be omitted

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
XMP is a projection of catalog state, never a concurrent master: the catalog
remains the single system of record (see "Metadata Conflict Resolution").

Reading SHALL occur only at import. Writing SHALL occur only as an optional
sidecar write-back (default off) after a successful catalog save, and as
embedded metadata on export (see the export spec).

#### Scenario: Write sidecar
- **WHEN** XMP sidecar writing is enabled and a user edits an image
- **THEN** the edit settings SHALL be written to `<filename>.xmp` alongside the original
- **THEN** the sidecar SHALL be written only after the catalog save succeeds

#### Scenario: Read sidecar
- **WHEN** a user imports an image that has an existing XMP sidecar
- **THEN** compatible flat metadata (rating, label, keywords, caption,
  copyright, creator, GPS, capture time) SHALL be imported into the catalog
- **THEN** a Lumenark edit graph in the custom `lumenark:` namespace SHALL be
  imported when present
- **THEN** foreign develop settings (`crs:`, `lr:`) SHALL be reported in an
  import note and SHALL NOT be applied to the edit graph

#### Scenario: Sidecar write-back scope
- **WHEN** sidecar writing is enabled and an image has several virtual copies
- **THEN** only the base (first) variant SHALL be written to `<filename>.xmp`
- **THEN** additional virtual copies SHALL remain catalog-only

### Requirement: Duplicate Photo Detection

The system SHALL detect visually similar or identical photos in the catalog
using perceptual hashing, beyond exact file duplicates. Perceptual hashes SHALL
only suggest photos. The system SHALL NOT delete, replace, or skip a photo
because of its perceptual hash without a decision of the user.

#### Scenario: Find similar images
- **WHEN** a user runs "Find similar photos" on a folder or on filtered photos
- **THEN** groups of visually similar images SHALL be presented for review

#### Scenario: Changed versions of a photo
- **WHEN** a photo was compressed again, made smaller, turned by 90 degrees,
  mirrored, or changed in brightness
- **THEN** it SHALL be similar to the original

#### Scenario: Other metadata
- **WHEN** two files only differ in their metadata
- **THEN** their perceptual hashes SHALL be the same

#### Scenario: Photo without content
- **WHEN** a photo shows nearly nothing, like a black frame or a clear sky
- **THEN** it SHALL NOT be similar to any photo

#### Scenario: Another version of the algorithm
- **WHEN** a stored hash was calculated by another version of the algorithm
- **THEN** it SHALL NOT be compared, and SHALL be calculated again

#### Scenario: Hashes are calculated once
- **WHEN** a photo has virtual copies, or several files have the same content
- **THEN** the hash SHALL be calculated once for all of them
- **THEN** it SHALL be calculated again after the photo got another file

#### Scenario: Cancel the calculation
- **WHEN** the user cancels while hashes are calculated
- **THEN** the finished ones SHALL stay in the catalog
- **THEN** the next search SHALL only calculate the others

#### Scenario: Series of similar photos
- **WHEN** each photo of a series is similar to the next one, but the first one
  is not similar to the last one
- **THEN** each group SHALL have a photo that is similar to all others in it

#### Scenario: Files that cannot be compared
- **WHEN** a file is missing, damaged, or was changed by another program
- **THEN** the search SHALL continue with the other photos
- **THEN** the file SHALL be reported, and tried again by the next search

#### Scenario: Decide about similar photos of the library
- **WHEN** the user looks at a group
- **THEN** each photo SHALL be shown next to the one that stays
- **THEN** the user SHALL be able to remove it, to use its file for the photo
  that stays, or to keep both
- **THEN** both SHALL be kept without a decision

#### Scenario: Go through similar photos of the library
- **WHEN** the user decides about a photo of a group
- **THEN** the next photo without a decision SHALL be shown, and then the next group
- **THEN** a photo that the user calls better SHALL stay instead of the previous one, and the user
  SHALL be asked about the previous one again
- **THEN** removing or keeping the rest of a group SHALL NOT change earlier decisions
- **THEN** the user SHALL be able to take back each decision until the decisions are applied
- **THEN** no photo SHALL be removed or replaced before the user confirmed it

#### Scenario: Sharpest similar photos of the library
- **WHEN** a photo of a group in the library is clearly less sharp than others
- **THEN** the sharpest photos SHALL be marked during the review
- **THEN** one of them SHALL be the one that stays when the user gets to the group, unless the
  sharpness is not known until then or the user decided about the group already
- **THEN** the photo that stays SHALL NOT change by itself while the group is shown
- **THEN** the system SHALL NOT remove a photo because of its sharpness
- **THEN** comparing the sharpness SHALL NOT delay the search noticeably or block the review

#### Scenario: Remember photos to keep
- **WHEN** the user decided to keep similar photos next to each other
- **THEN** later searches SHALL NOT present them together again, unless the user
  asks for them
- **THEN** photos without a decision SHALL be presented again
- **THEN** a new similar photo, or another file for one of them, SHALL be
  presented

#### Scenario: Apply decisions
- **WHEN** the user applies decisions about similar photos
- **THEN** the system SHALL ask for confirmation, and say what happens
- **THEN** files SHALL only be moved to the trash if the user chooses that there
- **THEN** the user SHALL be able to undo it if no file was moved to the trash

#### Scenario: Similar photos before an import
- **WHEN** the import view looks for similar photos, which it does unless the user turned that off
- **THEN** new photos that look like photos of the library SHALL be marked
- **THEN** they SHALL be imported unless the user decides otherwise
- **THEN** the system SHALL NOT offer one choice for all of them

#### Scenario: Similar photos at the same source
- **WHEN** the import view looks for similar photos, and new photos look like each other
- **THEN** the import view SHALL offer to compare them side by side before the import
- **THEN** each SHALL be imported unless the user skips it or it is identical to another one
- **THEN** photos that the user keeps together SHALL NOT be found as similar to each other
  again, also if the import continues after an interruption

#### Scenario: Similar photos on a camera
- **WHEN** the source is a camera that is connected by USB
- **THEN** similar photos SHALL be found with the small previews of the camera, without transferring the photos
- **THEN** black bars around a preview SHALL NOT make photos similar
- **THEN** no photo SHALL be marked as sharper, because small previews do not show that

#### Scenario: Stacks before an import
- **WHEN** the import view found groups of similar new photos
- **THEN** it SHALL show each group as one stack with the number of its photos, unless the user
  turns that off
- **THEN** each stack SHALL say whether its files are identical, a burst, have the same capture
  time, or only look similar
- **THEN** it SHALL say how many photos of the stack are imported
- **THEN** a stack SHALL NOT change which photos are imported

#### Scenario: Compare a group before an import
- **WHEN** the user compares the photos of a group and decides about one
- **THEN** the next photo without a decision SHALL be shown, and then the next group
- **THEN** a photo that the user calls better SHALL become the one that others are compared with,
  and the user SHALL be asked about the previous one again
- **THEN** skipping or keeping the rest of a group SHALL NOT change earlier decisions
- **THEN** the user SHALL be able to take back each decision until the comparison is closed

#### Scenario: Sharpest photos of a group
- **WHEN** a photo of a group of new photos is clearly less sharp than others
- **THEN** the sharpest photos SHALL be marked, and the comparison SHALL start with one of them
- **THEN** the system SHALL NOT skip or deselect a photo because of its sharpness
- **THEN** photos that only differ in light, noise, or slightly in what they show SHALL count as
  about as sharp
- **THEN** no photo SHALL be marked if all are about as sharp

#### Scenario: Import compared photos
- **WHEN** new photos were compared with the library before their import
- **THEN** the import SHALL store their perceptual hashes, also if it continues
  after an interruption
- **THEN** a file that changed since then SHALL NOT get the hash

### Requirement: Faces in Similar Photos

The system SHALL help the user to find the photos of a group of similar photos that have sharp faces and open eyes.
The results SHALL only be hints. The system SHALL NOT skip, deselect, rate, or delete a photo because of them. It SHALL
NOT recognize who a person is. Photos and results SHALL NOT leave the computer.

#### Scenario: Blurred face in front of a sharp background
- **WHEN** similar photos show the same face, and it is clearly sharper in one of them
- **THEN** that photo SHALL be marked, even if the background is sharper in another one

#### Scenario: Closed eyes
- **WHEN** a person has closed eyes in one photo of a group, and open eyes in another one
- **THEN** the first photo SHALL have a mark that says how many people seem to have closed eyes

#### Scenario: Narrow eyes
- **WHEN** the eyes of a person are open but narrow in all photos of a group
- **THEN** they SHALL NOT be marked as closed

#### Scenario: Several people
- **WHEN** no photo of a group shows all people with open eyes
- **THEN** the photos with the fewest closed eyes SHALL be preferred

#### Scenario: Start of a comparison
- **WHEN** the user compares a group with people
- **THEN** the comparison SHALL start with a photo that has open eyes and sharp faces, if there is one, unless the
  search did not reach the group until then or the user decided about it already
- **THEN** the user SHALL be able to see the faces of both photos at a large size

#### Scenario: Faces that cannot be judged
- **WHEN** a face is too small, covered, or turned away
- **THEN** there SHALL NOT be a hint about it

#### Scenario: Photos without faces
- **WHEN** a group shows no faces
- **THEN** the sharpness of the whole photo SHALL be compared

#### Scenario: Large imports
- **WHEN** many new photos are searched for faces
- **THEN** the user SHALL be able to select, compare, and import photos during the search
- **THEN** only photos in groups SHALL be searched

#### Scenario: Turned off
- **WHEN** the user turns off hints about faces
- **THEN** photos SHALL NOT be searched for faces because of similar photos

### Requirement: Catalog Backup and Restore

The system SHALL support creating timestamped backups of the catalog file and
restoring from backup. Backups SHALL be checked after they are created, and
SHALL contain the settings and presets of the application.

#### Scenario: Close the application
- **WHEN** the user closes the application, the catalog or the presets changed since the last backup, and the
  chosen interval has passed
- **THEN** the application SHALL ask whether to create a backup
- **THEN** it SHALL close after the backup is created, or without one if the user chooses that
- **THEN** old backups SHALL be pruned according to the retention policy after a new one is created,
  except for manual ones and those from before an update

#### Scenario: No reason to ask
- **WHEN** neither the catalog nor the presets changed since the last backup, contains no photos, or the user turned
  the question off
- **THEN** the application SHALL close without asking

#### Scenario: Backup fails while closing
- **WHEN** the backup cannot be created
- **THEN** the application SHALL stay open, show the reason, and offer to try again or close anyway

#### Scenario: Manual backup
- **WHEN** the user chooses to back up in the window for backups
- **THEN** a backup SHALL be created, and never deleted automatically

#### Scenario: Update of the catalog format
- **WHEN** the application or the MCP server opens a catalog from an older version, whose format it has to change
- **THEN** the catalog SHALL be backed up in its old format before anything in it changes
- **THEN** the latest three of these backups SHALL be kept, no matter how many other backups there are

#### Scenario: Update of the format of saved edits
- **WHEN** the application or the MCP server opens a catalog that was last used by a version with an older format of saved
  edits, also if the format of the catalog is the same
- **THEN** the catalog SHALL be backed up in the same way, because the older version cannot open photos that are imported or
  edited from now on
- **THEN** opening it again with the same version SHALL NOT create another one of these backups

#### Scenario: Backup before an update fails
- **WHEN** the backup before a change of the format of the catalog or of saved edits cannot be created
- **THEN** the application SHALL NOT change the catalog until the user chooses to try again or to continue without a
  backup
- **THEN** the MCP server SHALL stop with the reason

#### Scenario: No backup without consent
- **WHEN** the user did not ask for a backup or agree to one
- **THEN** none SHALL be created, except for the ones before restoring and before a change of the format
  of the catalog or of saved edits

#### Scenario: Restore a backup
- **WHEN** a user restores a backup
- **THEN** the current catalog SHALL be backed up first
- **THEN** the library and all edits SHALL be those of the backup

#### Scenario: Restore settings and presets
- **WHEN** a user restores a backup and chooses to restore settings and presets as well
- **THEN** those of the backup SHALL be used without a restart, except for the settings of backups
- **THEN** the files from before SHALL be kept

#### Scenario: Keep settings and presets
- **WHEN** a user restores a backup without them, or the backup does not contain any
- **THEN** the current settings and presets SHALL NOT change

#### Scenario: Unusable backup
- **WHEN** a user tries to restore a file that is damaged or not a catalog
- **THEN** the current catalog SHALL NOT change

### Requirement: Damaged Catalog

The system SHALL find out whether the catalog, which is the database with the library and all edits, is damaged. It SHALL
offer to repair it, then to restore the latest backup that is intact, and then to start with an empty library. It SHALL
NOT replace the catalog without the consent of the user to repair, restore, or reset it, and SHALL keep the damaged file.

#### Scenario: Catalog cannot be opened
- **WHEN** the catalog cannot be opened at the start because it is damaged
- **THEN** the application SHALL ask whether to try to repair it, show the backups, or close

#### Scenario: Damage that opening does not find
- **WHEN** the catalog was opened, but reading all of it in the background finds damage
- **THEN** the application SHALL ask the same, and the user SHALL be able to continue without repairing it

#### Scenario: Other reasons
- **WHEN** the catalog cannot be opened because something else uses it, it cannot be accessed, or it is from a newer version
- **THEN** the application SHALL show the reason, and SHALL NOT offer to repair or reset it

#### Scenario: Repair without loss
- **WHEN** the user agrees to a repair, and no loss is found
- **THEN** the repaired catalog SHALL be used, and the application SHALL say where the damaged one is

#### Scenario: Repair with loss
- **WHEN** a part of the catalog cannot be read
- **THEN** the application SHALL show how many photos, edits, and other entries are lost at least, the known files of lost
  photos, and the time and the number of photos of the latest intact backup
- **THEN** the user SHALL choose between the repaired catalog and the backup, and nothing SHALL change before
- **THEN** projects that are shared through a Hub SHALL be disconnected in the repaired catalog, so that lost photos are not
  removed for others
- **THEN** existing sidecars SHALL NOT be replaced without asking, because they can contain what is lost

#### Scenario: Repair fails
- **WHEN** no photo can be saved from a catalog that has some, or its structure cannot be read
- **THEN** the application SHALL offer the latest intact backup, and skip damaged ones

#### Scenario: No usable backup
- **WHEN** the catalog cannot be repaired, and no backup in the folder is intact
- **THEN** the application SHALL offer an empty library, and ask again before it creates one

#### Scenario: New tables
- **WHEN** a new version of the catalog format adds a table that repairing does not know
- **THEN** an automatic test SHALL fail

#### Scenario: Crafted schema names
- **WHEN** a catalog contains tables, columns, or indexes whose names have characters that could break out of a quoted
  name, such as a double quote
- **THEN** repairing SHALL treat every name only as a name, and SHALL NOT compile any part of it as SQL
- **THEN** the names SHALL NOT change which rows are saved or what the repair reports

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

A project SHALL be a top-level virtual folder marked with `is_project = true`.
Projects SHALL appear in a dedicated "Projects" section in the sidebar, above
the "Folders" section. Projects SHALL support create, rename, and delete
operations. Projects SHALL be able to contain virtual folders and smart
folders as children. Photos SHALL be assignable to projects the same way as
folders (a photo can be in several projects).

#### Scenario: Create project
- **WHEN** a user clicks "+" in the Projects section and names it "Wedding — Smith 2025"
- **THEN** the project SHALL appear in the Projects section of the sidebar
- **THEN** it SHALL be possible to create subfolders inside it
- **THEN** photos SHALL be draggable onto it

#### Scenario: Project-scoped view
- **WHEN** a user selects a project in the sidebar
- **THEN** the grid SHALL show only photos in the project and its subfolders

#### Scenario: Projects are top-level
- **WHEN** a user tries to drag a project under another folder
- **THEN** the operation SHALL be rejected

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

#### Scenario: Filter by camera and lens
- **WHEN** a user chooses one or more cameras or lenses in the filter bar
- **THEN** the menus SHALL offer those of the photos in the library
- **THEN** the grid SHALL show only photos taken with any of the chosen ones, compared by the complete name

#### Scenario: A rule with a camera that is not in the library
- **WHEN** the rule of a smart folder contains a camera without photos in the library
- **THEN** the menu SHALL still show it, so that the user can remove it

### Requirement: Order of the Library

The library SHALL let the user choose the order of the photos above the grid: by capture time, import time, file name,
rating, or color label, each in both directions. By default, it SHALL show the photos taken last first. Photos that are
equal in the chosen order SHALL have the latest first. A photo without a capture time SHALL use the time of its import.

#### Scenario: Sort by rating
- **WHEN** a user chooses the rating as order
- **THEN** the grid SHALL show the photos with the highest rating first
- **THEN** it SHALL show those with the lowest first once the user chooses the other direction

#### Scenario: Same order everywhere
- **WHEN** a user chooses another order, and then goes to the next photo in the loupe view or in the filmstrip
- **THEN** it SHALL be the photo that is next in the grid

#### Scenario: Selected photos
- **WHEN** photos are selected and the user chooses another order
- **THEN** they SHALL stay selected, and the grid SHALL scroll to the one that was clicked last without Shift
- **THEN** the controls above the grid SHALL stay where they are

#### Scenario: Numbers in file names
- **WHEN** photos named "IMG_2.jpg" and "img_10.jpg" are sorted by file name
- **THEN** "IMG_2.jpg" SHALL be first

#### Scenario: Photos without a color label
- **WHEN** a user sorts by color label in any direction
- **THEN** photos without a label SHALL be after all others

#### Scenario: Changing what the photos are sorted by
- **WHEN** the library is sorted by rating or color label, and the user rates or labels one photo after another
- **THEN** each photo SHALL stay where it is, so that the next one is the one beside it
- **THEN** the photos SHALL be sorted again once the user chooses the order again, another filter, or another folder, when
  photos are added, and after a restart

#### Scenario: Filters and folders
- **WHEN** a user changes the filter, clears it, or chooses another folder
- **THEN** the order SHALL stay as it was chosen

#### Scenario: Order after a restart
- **WHEN** a user chooses an order and starts the application again
- **THEN** the library SHALL have this order
- **THEN** switching the settings profile, and taking that back, SHALL NOT change it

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
folders. The application SHALL NOT move files after import except through the
explicitly confirmed **Move Photo Files to OS Trash** action. Virtual-folder
operations SHALL NEVER move, copy, rename, or delete a file.

#### Scenario: Show the location
- **WHEN** a user points at a photo in the grid
- **THEN** the path of its file SHALL be shown

#### Scenario: Missing file
- **WHEN** the file of a photo no longer exists at its path
- **THEN** the photo SHALL be displayed with a missing indicator
- **THEN** the user SHALL be able to choose the new location of the file, or of the disk
  folder for all photos in it

#### Scenario: Confirmed trash exception
- **WHEN** a user confirms the separate OS trash action
- **THEN** only the files in the approved deletion units SHALL be moved
- **THEN** no virtual-folder operation SHALL move a file

### Requirement: No Silent Loss of Edits

If edits cannot be saved, the system SHALL tell the user and SHALL try again until
it works.

#### Scenario: Catalog is in use
- **WHEN** another program blocks the catalog while a user edits
- **THEN** the edits SHALL be saved once the catalog is available again

#### Scenario: Open another photo with unsaved edits
- **WHEN** edits still cannot be saved when a user opens another photo
- **THEN** the user SHALL decide whether to lose them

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

### Requirement: Smart Folder Rules

Smart folder rules SHALL support both AND and OR combination of filter
conditions. The `PhotoFilter.match_any` field SHALL control the combination
mode: `false` (default) requires all active conditions to be met (AND);
`true` requires any active condition to be met (OR). The place/membership
check SHALL always be ANDed with the filter result.

#### Scenario: OR mode matches any condition
- **WHEN** a smart folder rule has `match_any = true`, `min_rating = 3`, and `labels = [Red]`
- **THEN** photos rated 3+ SHALL be included (even without the red label)
- **THEN** photos labeled red SHALL be included (even with rating < 3)
- **THEN** photos with rating < 3 and no red label SHALL be excluded

#### Scenario: Empty filter in OR mode
- **WHEN** a filter has `match_any = true` and no active conditions
- **THEN** all photos in the place SHALL be included

#### Scenario: Backward compatibility
- **WHEN** an existing smart folder rule is loaded (no `match_any` field)
- **THEN** it SHALL default to AND mode (`match_any = false`)

### Requirement: Project Settings

A project SHALL have its own settings, stored in a `project_settings` table
keyed by folder id: a default develop preset, an export preset, a
watermark, and a folder on disk. All settings are optional; an unset setting inherits the
application default. The project containing the selected library place is
found by walking up the folder tree.

#### Scenario: Configure project settings
- **WHEN** a user opens "Project settings…" from a project's context menu
- **THEN** the dialog SHALL offer the saved develop presets and the built-in
  and saved export presets as dropdowns, plus the watermark and the folder on disk

#### Scenario: Default develop preset
- **WHEN** a photo without any edits is opened while a place inside a project
  is selected, and the project has a default develop preset
- **THEN** the preset SHALL be applied to the photo
- **THEN** a photo that already has edits SHALL NOT be modified

#### Scenario: Export preset
- **WHEN** a user exports photos while a place inside a project
  is selected, and the project has an export preset
- **THEN** that preset SHALL be preselected

#### Scenario: Watermark
- **WHEN** a project has a watermark configured
- **THEN** it SHALL be stored with the project settings
- **THEN** exports from the project SHALL use it as described in the `export` specification

### Requirement: Metadata Conflict Resolution

The system SHALL resolve conflicts between the catalog and XMP sidecars with
the rule **the database wins**:

1. During a session the catalog SHALL be authoritative; sidecars SHALL NOT be
   read to override catalog state.
2. Sidecars SHALL be read only at import, when a file first enters the catalog.
3. The system SHALL NOT auto-merge based on timestamps; a newer foreign
   sidecar SHALL NOT silently override the catalog entry.
4. Changing existing catalog state from a sidecar SHALL require an explicit
   per-image user action ("Re-import metadata from sidecar").

#### Scenario: Newer foreign sidecar
- **WHEN** a sidecar was modified by another application after the image was
  imported into the catalog
- **THEN** the catalog entry SHALL remain unchanged on the next session
- **THEN** the catalog value SHALL be kept unless the user explicitly
  re-imports from the sidecar

#### Scenario: Explicit re-import
- **WHEN** a user chooses "Re-import metadata from sidecar" for an image
- **THEN** the catalog entry's metadata SHALL be overwritten from the sidecar
- **THEN** the edit graph SHALL be replaced only if the sidecar carries a
  `lumenark:` edit graph

#### Scenario: No mid-session override
- **WHEN** a sidecar changes on disk while the image is open in Lumenark
- **THEN** the open session and the catalog SHALL NOT change

### Requirement: Sidecars of Other Applications

Writing a sidecar SHALL NOT change or remove any content that Lumenark does not manage. The system
SHALL find sidecars named after the whole file name and after the name without its extension.

#### Scenario: Existing sidecar of Lightroom
- **WHEN** Lumenark writes the rating of a photo that has a sidecar from Lightroom
- **THEN** the rating SHALL change in that file
- **THEN** the develop settings and all other properties in it SHALL stay the same

#### Scenario: Damaged sidecar
- **WHEN** a sidecar cannot be read
- **THEN** the system SHALL NOT change it
- **THEN** the system SHALL tell the user which file it is

#### Scenario: Sidecar that was never read
- **WHEN** a photo in the library has a sidecar that Lumenark never read, with metadata that is not
  in the catalog
- **THEN** the system SHALL NOT overwrite it until the user re-imports it or agrees to overwrite it

### Requirement: Sidecars Follow Their Photos

The system SHALL copy sidecars together with the photos of an import, and SHALL NOT overwrite
existing files.

#### Scenario: Move photos from a memory card
- **WHEN** a user moves photos with sidecars to a folder
- **THEN** the sidecars SHALL be in that folder with the names of the photos
- **THEN** each source SHALL be deleted only after it was copied completely

### Requirement: Reliable Sidecar Writing

Every change to a rating, label, flag, keyword, or edit SHALL reach the sidecar if writing is on,
even if the app ends before that. Writing SHALL NOT block the window.

#### Scenario: The drive is not connected
- **WHEN** a photo changes while its drive is not connected
- **THEN** the system SHALL write its sidecar later, when the user tries again or starts the app

### Requirement: Save Sidecars on Request

The user SHALL be able to save the edits and metadata of selected photos to their sidecars, even if
writing after changes is off.

#### Scenario: Save edits while writing is off
- **WHEN** a user edits a photo and saves its sidecar from the menu of the photo
- **THEN** the sidecar SHALL contain the edits, rating, keywords, and texts of the catalog
- **AND** sidecars of other photos SHALL NOT change

#### Scenario: The sidecar was never read
- **WHEN** a user saves the sidecar of a photo, and the file contains metadata that is not in the
  catalog
- **THEN** the system SHALL ask before overwriting it

### Requirement: Sources of Metadata

The system SHALL use the sidecar of a photo before XMP inside of the photo, and XMP before EXIF
data. The system SHALL NOT combine ratings, labels, flags, keywords, or edits of several sources.

#### Scenario: Sidecar and embedded XMP
- **WHEN** a photo has a sidecar with a rating, and XMP inside with another rating and a title
- **THEN** the catalog SHALL contain the rating of the sidecar and the title of the photo

#### Scenario: Import an export with edits
- **WHEN** a user imports a photo that Lumenark exported together with its edits
- **THEN** the edits SHALL NOT be applied again

#### Scenario: First entry was removed
- **WHEN** a user re-imports the sidecar for a virtual copy whose first entry was removed
- **THEN** the copy SHALL keep its own edits

### Requirement: Editing Descriptions

The system SHALL let users change and remove the title, caption, creator, copyright, and location
of all selected photos at once. Original files SHALL NOT change.

#### Scenario: Photos with different values
- **WHEN** the selected photos have different titles
- **THEN** the title field SHALL say so
- **THEN** no title SHALL change unless the user types a new one or removes them

#### Scenario: Replace texts of several photos
- **WHEN** a user changes a value that several of the selected photos have already
- **THEN** the system SHALL ask before it replaces them

#### Scenario: Text that is not a location
- **WHEN** a user types a location that the system does not understand
- **THEN** the system SHALL say what it expects, and the location SHALL stay the same

### Requirement: Removed Descriptions Stay Removed

The system SHALL NOT include removed values in sidecars and exports, and SHALL NOT read them from
the photo again.

#### Scenario: Remove a location before sharing
- **WHEN** a user removes the location of a photo whose original contains one, and exports it
- **THEN** the exported file SHALL NOT contain a location in XMP or EXIF

#### Scenario: DNG copies
- **WHEN** a user exports the original RAW file as DNG
- **THEN** the copy SHALL still contain everything that the original contains

### Requirement: Creator and Copyright of New Photos

The system SHALL add a creator and a copyright from the settings to imported photos that have none,
and to selected photos on request.

#### Scenario: Import with a copyright
- **WHEN** a user imports a photo from 2024 with the copyright "© {year} Ana"
- **THEN** its copyright SHALL be "© 2024 Ana"
- **THEN** a photo that has a copyright already SHALL keep it

### Requirement: Descriptions of Older Libraries

The system SHALL read descriptions of photos that were added by versions without them, without
blocking the window and without changing anything that the user entered.

#### Scenario: Title of the user
- **WHEN** a photo without a read description has a title that the user entered, and its file has another title and a creator
- **THEN** the title of the user SHALL stay
- **THEN** the creator SHALL be read from the file

### Requirement: Search in Descriptions

The search of the Library and rules of smart folders SHALL find words in titles, captions, creators,
and copyright, in addition to file names and keywords.

#### Scenario: Word in a caption
- **WHEN** a user searches for a word that only the caption of a photo contains
- **THEN** the photo SHALL be found

### Requirement: Combine RAW and JPEG Photos

Users SHALL be able to combine selected RAW and JPEG photos with the same name that are in the same
folder or were taken at the same time. The system SHALL NOT change any file.

#### Scenario: Only one photo has metadata
- **WHEN** a user combines a RAW photo with a JPEG photo that has a rating, keywords, and folders
- **THEN** the RAW photo SHALL have them
- **THEN** the JPEG SHALL NOT be a photo of its own any more

#### Scenario: Different metadata or edits
- **WHEN** both photos have different ratings, labels, flags, or texts, or the JPEG has edits
- **THEN** the system SHALL ask which ones to keep
- **THEN** nothing SHALL happen to these photos if the user cancels

#### Scenario: Edits of the JPEG
- **WHEN** the user keeps the edits of the JPEG
- **THEN** the previous edits of the RAW photo SHALL stay in the history

#### Scenario: Virtual copies of the JPEG
- **WHEN** the JPEG photo has virtual copies
- **THEN** the system SHALL NOT combine it

### Requirement: Separate RAW and JPEG Photos

Users SHALL be able to turn the JPEG of a pair into a photo of its own, with the same metadata and
folders but without edits.

#### Scenario: Missing JPEG
- **WHEN** the JPEG file cannot be read
- **THEN** it SHALL stay a part of the pair, and the system SHALL tell the user

### Requirement: Pairs Are One Photo

The library SHALL mark pairs, and SHALL show where both files are. Catalog-only
removal SHALL leave both files on disk. The separate confirmed OS trash action
SHALL include both files and their existing sidecars.

#### Scenario: Remove a pair
- **WHEN** a user removes a pair from the library with the catalog-only action
- **THEN** the library SHALL forget both files, and both SHALL stay on disk

#### Scenario: Trash a pair
- **WHEN** a user confirms the OS trash action for a pair
- **THEN** both files SHALL be moved before their catalog entries are removed

#### Scenario: Open the JPEG
- **WHEN** a user opens the JPEG file of a pair
- **THEN** the system SHALL open the RAW photo

### Requirement: Show the JPEG of a Pair

Users SHALL be able to see the JPEG of a pair instead of the edited RAW photo, without separating them, in the loupe of the
Library, in Develop, and in the focus mode. The system SHALL read it in the background, and SHALL NOT change any file or
edits.

#### Scenario: Look through photos
- **WHEN** a user shows the JPEG and goes to the next photo that is a pair
- **THEN** the system SHALL show the JPEG of that photo

#### Scenario: Edit while the JPEG is shown
- **WHEN** a user changes an edit while the JPEG is shown
- **THEN** the system SHALL show the edited RAW photo again

#### Scenario: JPEG of a pair is missing
- **WHEN** the JPEG file cannot be read
- **THEN** the system SHALL say so instead of showing the RAW photo

### Requirement: Show Missing Files

The system SHALL find out in the background which photos have no file at their path, and SHALL let
users show only these photos.

#### Scenario: Folder moved outside of the application
- **WHEN** a user moves a folder with photos and starts the application
- **THEN** the library SHALL show how many photos are missing, without scrolling to them

#### Scenario: Disk connected again
- **WHEN** the disk with the missing files is connected again and the user returns to the window
- **THEN** the photos SHALL NOT be shown as missing any more

### Requirement: Find Missing Files

Users SHALL be able to choose the new file of a missing photo, or a folder to search for all missing
files. The system SHALL only accept files with the same content, and SHALL NOT change any file.

#### Scenario: Choose one file
- **WHEN** a user chooses the new file of a photo whose folder was moved
- **THEN** the photo SHALL use this file, and SHALL keep its edits, metadata, and virtual folders
- **THEN** other missing photos from the moved folder SHALL be found as well

#### Scenario: Different content
- **WHEN** a user chooses a file with other content
- **THEN** the photo SHALL stay missing, and the system SHALL tell the user why

#### Scenario: File of another photo
- **WHEN** a user chooses a file that belongs to another photo of the library
- **THEN** nothing SHALL change, and the system SHALL tell the user why

#### Scenario: Search a folder
- **WHEN** a user chooses a folder that contains files with the names of missing photos
- **THEN** those with the same content SHALL be connected with their photos
- **THEN** the system SHALL say how many photos were found and how many are still missing

#### Scenario: RAW and JPEG pair
- **WHEN** the RAW file of a pair is found and its JPEG was moved with it
- **THEN** the JPEG SHALL be found as well

### Requirement: Undo Changes in the Library

The system SHALL let users undo and redo changes of ratings, labels, flags, titles, captions,
creators, copyrights, locations, and keywords of photos, and which folders contain them, with
shortcuts and visible controls. It SHALL say what was undone. Steps SHALL be kept until the
application closes.

#### Scenario: Several photos
- **WHEN** a user rates several photos at once and undoes it
- **THEN** every photo SHALL have the rating it had before, after one step

#### Scenario: Redo
- **WHEN** a user undoes a change and redoes it
- **THEN** the photos SHALL be as they were after the change

#### Scenario: Changed by something else
- **WHEN** a value was changed since by something that is not a step, for example by a sidecar
- **THEN** undoing SHALL NOT replace this value

#### Scenario: Deleted folder
- **WHEN** a folder is deleted after photos were added to it or removed from it
- **THEN** undoing SHALL NOT add these photos to any other folder

### Requirement: Undo Removing Photos

The system SHALL let users undo removing photos from the library through the
catalog-only removal action. This SHALL restore their edits, history, metadata,
keywords, folders, and the JPEG file reference of a RAW and JPEG pair.
Filesystem trash deletion SHALL NOT create an undo step. After a successful
trash deletion, library undo/redo history SHALL be cleared so older steps cannot
restore catalog rows whose files are no longer present.

#### Scenario: Restore photos
- **WHEN** a user removes photos with the catalog-only action and undoes it
- **THEN** the photos SHALL be in the library as before, and SHALL be selected

#### Scenario: Imported again
- **WHEN** a removed photo was imported again before the removal is undone
- **THEN** the restored photo SHALL be added as a virtual copy, and both SHALL keep their edits

#### Scenario: Files were moved to trash
- **WHEN** a user successfully moves photos to the OS trash
- **THEN** Lumenark SHALL NOT offer to undo that filesystem action
- **THEN** older undo/redo steps SHALL NOT restore the removed catalog entries

### Requirement: Undo Imports

The system SHALL let users undo and redo an import as one step, through the same shortcuts and
controls as other changes in the library, until the application closes. It SHALL ask before it
undoes an import. Undoing SHALL remove the photos that the import added from the library, and the
folders and keywords that it created and that are empty then. It SHALL NOT change, move, or delete
any file.

#### Scenario: Asked first
- **WHEN** a user chooses undo and the last step is an import
- **THEN** the system SHALL say how many photos would be removed, that their files stay on disk, and how long they can be brought back
- **THEN** nothing SHALL change unless the user confirms it, and closing the question SHALL keep the photos

#### Scenario: Redo
- **WHEN** a user undoes an import and redoes it before another change in the library
- **THEN** the photos SHALL be in the library again with their folders, keywords, ratings, and edits, including those made after the import

#### Scenario: Photos that the library had before
- **WHEN** an import also found photos that the library had already, or gave them another file or a JPEG
- **THEN** undoing SHALL leave these photos as they are

#### Scenario: Continued import
- **WHEN** an import was stopped and continued
- **THEN** each part SHALL be a step of its own, and parts from before the application was started SHALL NOT be steps

#### Scenario: Virtual copies
- **WHEN** a virtual copy of an imported photo was created before the import is undone
- **THEN** it SHALL be removed and brought back together with the photo

### Requirement: Undo Changes of Folders and Keywords

The system SHALL let users undo and redo creating, renaming, moving, merging, and deleting virtual
folders and keywords, changing the rules of smart folders, and changing the settings of projects.

#### Scenario: Deleted folder
- **WHEN** a user deletes a folder and undoes it
- **THEN** the folder, everything inside of it, and its photos SHALL be as before

#### Scenario: Merged keywords
- **WHEN** a user merges a keyword into another one and undoes it
- **THEN** both SHALL exist again, each on the photos that had it before

#### Scenario: Earlier steps
- **WHEN** a user adds photos to a folder, deletes it, and undoes both
- **THEN** the folder SHALL exist without these photos

#### Scenario: Name is taken
- **WHEN** an import created a folder with the name of a deleted one before the deletion is undone
- **THEN** both SHALL exist, and the restored one SHALL have a number

#### Scenario: Photos were added by an import
- **WHEN** a user undoes creating a folder that got photos by an import
- **THEN** the folder SHALL stay

### Requirement: Edit Capture Times

The system SHALL let users correct the capture times of selected photos, without changing their
original files. It SHALL show old and new times before the change.

#### Scenario: Wrong time zone
- **WHEN** a user moves the times of photos by two hours
- **THEN** each photo SHALL be two hours later, and the library SHALL be sorted by the new times

#### Scenario: Two cameras
- **WHEN** a user selects the photos of one camera and enters the exact time of one of them
- **THEN** the others SHALL move by the same amount

#### Scenario: Virtual copies
- **WHEN** the time of a photo changes
- **THEN** its virtual copies SHALL move by the same amount

#### Scenario: Undo
- **WHEN** a user undoes the change
- **THEN** all photos SHALL have their previous times and places

#### Scenario: Export
- **WHEN** a photo with a changed time is exported with its camera data
- **THEN** the EXIF and XMP data of the export SHALL contain the new time

#### Scenario: Impossible date
- **WHEN** a photo has no time, or its new one would be outside of the years 1 to 9999
- **THEN** it SHALL stay as it is, and the user SHALL see that before the change

### Requirement: Looks and Plugins in Backups

Backups SHALL contain the imported looks, camera profiles, and plugins of the user. Restoring a
backup SHALL add those that are not on the computer, even if the user keeps the current settings.
It SHALL NOT replace or remove any that are there.

#### Scenario: New computer
- **WHEN** a user restores a backup on a computer without any looks and plugins
- **THEN** photos SHALL look as they did when the backup was created, without a restart
- **THEN** plugins that were switched off SHALL be switched off

#### Scenario: Other version of a plugin
- **WHEN** a plugin in the backup is installed in another version
- **THEN** the installed one SHALL stay, and the application SHALL name it

#### Scenario: Something is missing
- **WHEN** photos of the restored catalog use looks, camera profiles, or plugins that are not on
  the computer
- **THEN** the application SHALL list them with the number of photos, and tell how to add them

#### Scenario: Damaged file
- **WHEN** a look or plugin in the backup is damaged
- **THEN** it SHALL NOT be added, and the application SHALL name it
- **THEN** everything else SHALL be restored

#### Scenario: New look
- **WHEN** a user imported a look or installed a plugin since the last backup
- **THEN** this SHALL count as a change when the application decides whether to ask for a backup

### Requirement: Logos in Backups

Backups SHALL contain the logos that the user added for watermarks. Restoring a backup SHALL add those that are not on
the computer, even if the user keeps the current settings, because projects use them. It SHALL NOT replace or remove any.

#### Scenario: New computer
- **WHEN** a user restores a backup on a computer without the logos
- **THEN** exports from projects with a logo as their watermark SHALL have it

#### Scenario: Damaged logo
- **WHEN** a logo in the backup is damaged
- **THEN** it SHALL NOT be added, and the application SHALL name it

### Requirement: ICC Files in Backups

Backups SHALL contain the ICC files that settings, settings profiles, and export presets refer to.
Restoring the settings of a backup SHALL add those that are not on the computer, and SHALL NOT
replace any.

#### Scenario: New computer
- **WHEN** a user restores a backup with its settings on a computer without the ICC files
- **THEN** exports and soft proofs SHALL use the same profiles as before

#### Scenario: Current settings stay
- **WHEN** a user restores a backup without its settings
- **THEN** no ICC files SHALL be added

#### Scenario: Damaged ICC file
- **WHEN** an ICC file in the backup is damaged
- **THEN** it SHALL NOT be added, and the application SHALL name it

### Requirement: Move Photo Files to OS Trash

The system SHALL provide a separate right-click action for selected photos that
moves files to the OS trash/recycle bin. It SHALL show a warning triangle. The
Delete shortcut and **Remove from the library…** SHALL remain catalog-only. The
system SHALL NEVER fall back to permanent erasure.

#### Scenario: Trash is unavailable
- **WHEN** the operating system rejects a move to trash
- **THEN** the system SHALL NOT permanently delete the file
- **THEN** the affected catalog entries SHALL remain and the error SHALL be reported

### Requirement: Trash Action Confirmation

Confirmation SHALL precede every filesystem operation and SHALL explain the
included originals, existing XMP sidecars in both naming conventions, RAW+JPEG
companions and their sidecars, subsequent catalog removal, lack of application
undo, cleared library history, and possible partial failure. Cancelling or
dismissing SHALL change no files or catalog entries.

#### Scenario: Cancel confirmation
- **WHEN** a user invokes the warning-triangle trash action and cancels or closes the confirmation
- **THEN** no file SHALL be moved and no catalog entry SHALL change

### Requirement: Trash Deletion Unit Safety

All virtual copies sharing an original SHALL form one deletion unit. Any outside
reference to its original or companion SHALL block that unit before moves and
explain that all references must be selected. Missing or inaccessible originals
or cataloged companions SHALL block their unit; optional sidecars MAY be absent.
Ambiguous cataloged sidecars, including sidecars discovered for an unselected
original or companion in any folder, SHALL NOT be moved.

#### Scenario: Shared virtual copy blocks deletion
- **WHEN** a user selects only one virtual copy of an original
- **THEN** no file of that original SHALL be moved
- **THEN** the catalog entries SHALL remain and the explanation SHALL identify the shared reference

#### Scenario: All virtual copies are selected
- **WHEN** a user selects every catalog entry sharing an original and confirms
- **THEN** the original and its companions SHALL be moved once
- **THEN** all selected catalog entries SHALL be removed after success

#### Scenario: Missing primary file
- **WHEN** an original or cataloged companion is missing or inaccessible
- **THEN** no file in that deletion unit SHALL be moved
- **THEN** its catalog entries SHALL remain and the failure SHALL be reported

### Requirement: Trash Alias Safety

Symlink, hard-link, and case-alias references SHALL receive the same protection
as stored paths. Every discoverable sidecar case variant SHALL be included.
Distinct directory entries SHALL NOT be silently deduplicated, and ambiguous
physical collisions SHALL block the affected unit.

#### Scenario: Alias owns the same file
- **WHEN** an unselected catalog entry references the original, companion, or sidecar through a symlink, hard link, or case alias
- **THEN** the affected unit SHALL be blocked before any move
- **THEN** the alias and its catalog entry SHALL remain valid

#### Scenario: Mixed-case sidecars
- **WHEN** a case-sensitive folder contains several sidecar names that differ only by case
- **THEN** every existing variant SHALL be included in the deletion plan
- **THEN** distinct directory entries SHALL NOT be silently deduplicated

### Requirement: Trash Discovery Safety

Sidecar names SHALL be compared as OS strings without lossy Unicode conversion.
Enumeration, metadata, or physical-identity inspection errors SHALL block the
affected unit rather than produce a partial plan or treat files as distinct.

#### Scenario: Sidecar discovery is incomplete
- **WHEN** a sidecar directory or entry cannot be enumerated or inspected
- **THEN** no file in the affected unit SHALL be moved
- **THEN** the catalog entries SHALL remain and the inspection error SHALL be reported

#### Scenario: Linked sidecar names collide
- **WHEN** two planned sidecar paths are links to the same file
- **THEN** the affected unit SHALL be blocked rather than moving only one path

#### Scenario: Distinct non-UTF-8 names
- **WHEN** two OS names have the same lossy Unicode representation but different native bytes
- **THEN** the unrelated name SHALL NOT be included in the deletion plan

#### Scenario: Physical identity cannot be inspected
- **WHEN** comparing two paths for a shared-file check returns an I/O error
- **THEN** every affected unit SHALL be blocked and the inspection error SHALL be reported

### Requirement: Trash Failure and Catalog Consistency

Each unit SHALL be independent. Sidecars and companions SHALL move before the
original. Failures SHALL preserve that unit's catalog IDs, report the reason and
already-moved files, and not stop other units. Catalog IDs SHALL be removed in
one transaction without undo only after every existing file moves successfully.
A later catalog failure SHALL be reported together with the moves.

#### Scenario: Trash a RAW and JPEG pair with sidecars
- **WHEN** a user confirms the trash action for a RAW+JPEG pair with existing XMP sidecars
- **THEN** the original, companion, and their existing sidecars SHALL be moved to the OS trash
- **THEN** the catalog entries SHALL be removed only after every move succeeds

#### Scenario: Partial multi-photo failure
- **WHEN** one photo fails after some of its files moved and another photo can be processed
- **THEN** the failed photo's catalog entries SHALL remain and the report SHALL list its moved files and reason
- **THEN** the other photo SHALL still be processed and reported independently

#### Scenario: Catalog removal fails after moves
- **WHEN** files reached the trash but their catalog transaction fails
- **THEN** the report SHALL state that files were moved and catalog removal failed
- **THEN** the system SHALL NOT claim that the photo was successfully deleted

### Requirement: Trash Concurrent Change Safety

The app SHALL refuse the action while imports, watched-folder workers, exports,
sidecar writers, or photo/thumbnail loads are active, and SHALL tell the user to
retry when they finish. The service SHALL replan each unit and revalidate the
complete catalog file-reference snapshot before every file move and inside the
catalog removal transaction. A concurrent change SHALL keep the affected
entries, stop further moves when detected, and report any files already moved.

#### Scenario: Background work is active
- **WHEN** a user confirms while a watched import, export, sidecar writer, or photo load is active
- **THEN** no file SHALL be moved and no catalog entry SHALL change
- **THEN** the app SHALL explain how to retry

#### Scenario: Outside reference appears during deletion
- **WHEN** another catalog entry gains the original, companion, or a planned sidecar after planning or while files are moving
- **THEN** the affected catalog entries SHALL NOT be removed as if the plan had succeeded
- **THEN** the report SHALL identify the concurrent change and any moved files

### Requirement: Trash Refresh Reporting

A post-move library refresh failure SHALL be included in the detailed report,
and removed-photo cleanup SHALL still run. Removed IDs SHALL NOT remain visible
or selected through any stale-model refresh while a failed reload is retried.
A successful reload SHALL clear that pending-removal filter.

#### Scenario: Refresh fails after moves
- **WHEN** files moved but the library reload fails
- **THEN** the detailed report SHALL be retained and shown
- **THEN** removed-photo cleanup SHALL still run and removed IDs SHALL leave the grid and selection
- **THEN** later stale refreshes SHALL keep those IDs hidden and the library SHALL remain marked outdated for a later reload attempt

### Requirement: Trash Recovery and Undo Exclusion

After success, the system SHALL close removed photos, clean selection and
thumbnails, invalidate pending open/read-ahead/compare results, clear library
undo/redo history, and report successful and failed counts. Recovery SHALL use
the OS followed by reimport. This operation SHALL NOT be exposed through MCP.

#### Scenario: No application undo
- **WHEN** at least one photo is moved to trash successfully
- **THEN** the action SHALL NOT create a library undo step
- **THEN** previous library undo/redo steps SHALL be cleared so they cannot restore missing photos

#### Scenario: Queued load finishes after deletion
- **WHEN** an old open, compare, read-ahead, or thumbnail result arrives after its photo was removed
- **THEN** the result SHALL NOT recreate the catalog entry or thumbnail state

### Requirement: Videos in the Library

The library SHALL show videos next to photos. Ratings, labels, keywords, folders, and removing SHALL work
the same for both.

#### Scenario: Open a video
- **WHEN** the user double-clicks a video, or chooses **Open** in its context menu
- **THEN** the default program of the system for its format SHALL play it

#### Scenario: No program for videos
- **WHEN** the system has no program for a video, or the file is missing
- **THEN** a message SHALL say so

#### Scenario: Going through photos
- **WHEN** the user goes to the next photo in the loupe, the comparison, or Develop
- **THEN** videos SHALL be skipped, and no other program SHALL start

#### Scenario: Photos and videos are selected
- **WHEN** the user edits or exports a selection that contains videos
- **THEN** only the photos SHALL be used

### Requirement: Capture Time Zone Details

The system SHALL preserve and display the numeric UTC offset, optional named zone, provenance, and
original file value associated with the effective local capture time. Unknown zones SHALL remain
unknown, and original image files SHALL NOT be modified.

#### Scenario: Offset and zone visible
- **WHEN** a photo with a known numeric offset and named zone is selected
- **THEN** the Library and Develop information views SHALL show its local capture time, offset, and zone name
- **THEN** the named zone SHALL NOT be used to apply unrequested DST conversion

#### Scenario: Unknown zone
- **WHEN** a source contains a local capture time without an offset or zone
- **THEN** the photo SHALL remain sorted by that local value
- **THEN** the application SHALL NOT label it as UTC or assign the computer's zone

#### Scenario: Estimated file time
- **WHEN** no stored capture time exists and the file modification time is used
- **THEN** the value SHALL be marked as estimated file-modification provenance
- **THEN** it SHALL NOT be promoted to a camera-known capture time

#### Scenario: Reset after restart
- **WHEN** a user resets an edited capture time after restarting the application
- **THEN** the original local value, offset, zone, provenance, and known/estimated flag SHALL be restored
- **THEN** virtual copies of the same file SHALL be restored together

#### Scenario: Legacy catalog
- **WHEN** a catalog created before capture-time details existed is opened
- **THEN** existing effective local times SHALL remain readable and sortable
- **THEN** missing details MAY be enriched from a matching-hash file without overwriting a user-edited effective value
- **THEN** a differing legacy user-edited value SHALL NOT inherit the file's old offset automatically
- **THEN** an unknown original value SHALL remain unknown rather than being fabricated from the edited timestamp

#### Scenario: Damaged details
- **WHEN** stored capture-time details are damaged or use an unsupported version
- **THEN** the application SHALL report an error
- **THEN** it SHALL NOT silently discard the details and fabricate replacement zone information

### Requirement: Edit Capture Time Offset

The system SHALL let users edit the numeric offset independently of the local clock reading and
SHALL preserve complete before/after values through batch editing and undo/redo.

#### Scenario: Change offset
- **WHEN** a user changes the numeric offset of selected photos
- **THEN** their local clock readings SHALL NOT change
- **THEN** the represented instants SHALL change by the offset difference
- **THEN** the effective named zone SHALL be cleared unless it can be validated

#### Scenario: Clear offset
- **WHEN** a user clears a known numeric offset
- **THEN** the local capture time SHALL remain unchanged
- **THEN** the offset and effective zone SHALL become explicitly unknown

#### Scenario: Move or align local times
- **WHEN** a user moves or aligns local capture times
- **THEN** the existing batch behavior SHALL be preserved
- **THEN** the pre-edit file value SHALL remain available as the original for reset

#### Scenario: Estimated value
- **WHEN** a user edits the offset of an estimated value or resets to it
- **THEN** the value SHALL remain estimated rather than becoming camera-known
- **THEN** sidecars SHALL replace stale standard dates and preserve the value, details, and estimated flag

#### Scenario: Undo and redo
- **WHEN** a user undoes or redoes a local-time, offset, or reset batch
- **THEN** every affected photo and virtual copy SHALL restore its complete before/after value
- **THEN** the restored values and original details SHALL remain available after a restart

### Requirement: Custom Field Definitions

The system SHALL define custom metadata fields with stable UUID identities, mutable Unicode names,
namespaces, explicit types, and explicit catalog/project scope. The system SHALL accept only
catalog-scoped text fields and SHALL reject unsupported scopes and types rather than silently
converting them.

#### Scenario: Stable rename
- **WHEN** a custom field is renamed or moved to another valid namespace
- **THEN** its stable ID SHALL remain unchanged
- **THEN** existing values and template references SHALL remain assigned to that ID

#### Scenario: Invalid definition
- **WHEN** a definition has an empty name, invalid namespace, unsupported scope, or duplicate
  name within its scope and namespace after Unicode lowercase normalization
- **THEN** the definition SHALL be rejected with a validation error
- **THEN** existing definitions and values SHALL remain unchanged

#### Scenario: Protected delete
- **WHEN** a field with current or historical value/template references is deleted
- **THEN** the deletion SHALL be rejected and the definition, values, and references SHALL remain intact
- **WHEN** a never-referenced field is deleted
- **THEN** it SHALL be physically deletable

#### Scenario: Cross-connection removal restore
- **WHEN** one catalog connection has removed a photo with custom values and another connection
  attempts to delete the field
- **THEN** the deletion SHALL be rejected by the database-visible historical reference guard
- **THEN** the first connection SHALL still restore the photo and all of its custom values

#### Scenario: Historical undo protection
- **WHEN** a value is cleared, its field deletion is attempted, and the change is undone or redone
- **THEN** the deletion SHALL be rejected while historical references exist
- **THEN** both an absent value and an intentionally cleared empty value SHALL round-trip without
  invalidating the history entry
- **WHEN** undo or redo references a definition that is genuinely missing
- **THEN** the catalog SHALL return a field-not-found error rather than report a conditional no-op

### Requirement: Custom Field Values

The system SHALL store custom values as normalized rows keyed by image variant ID and stable field
ID. Values SHALL be variant-scoped like `Description`; creating a virtual copy SHALL copy current
values and subsequent edits SHALL be independent. An absent row SHALL mean unknown, while a present
empty value SHALL mean intentionally cleared.

#### Scenario: Variant independence
- **WHEN** a virtual copy is created after a custom value is assigned
- **THEN** the copy SHALL start with the same value
- **THEN** changing either variant afterward SHALL NOT change the other variant

#### Scenario: Batch partial failure
- **WHEN** a service batch contains valid updates and invalid image, field, or value updates
- **THEN** valid updates SHALL be applied and each invalid item SHALL be reported
- **THEN** a database or race failure SHALL NOT be hidden as a successful partial result

#### Scenario: Persistence and existing undo model
- **WHEN** custom values are written and the catalog is reopened
- **THEN** the values SHALL remain available
- **WHEN** a change is undone or redone through the existing Library session stack
- **THEN** the complete before/after value SHALL be restored without requiring a new persistent
  undo-history system

### Requirement: Custom Metadata Templates

The system SHALL store metadata templates with stable template IDs and field-ID/value references.
Applying a template SHALL fill only unknown values and SHALL NOT overwrite existing or intentionally
cleared values. Template references SHALL survive field renames.

#### Scenario: Template application
- **WHEN** a template containing a field ID and text is applied to a variant with no value for that field
- **THEN** the rendered value SHALL be assigned
- **WHEN** the variant already has a value or an intentionally cleared value
- **THEN** that value SHALL remain unchanged

#### Scenario: Template field rename
- **WHEN** a field referenced by a template is renamed
- **THEN** the template SHALL continue to reference the same stable field ID
- **THEN** applying the template SHALL use the renamed definition

### Requirement: Custom Fields in the Application

The settings SHALL have a list of the custom fields of the library, where the user can create, rename, and delete them.
The Library SHALL show the fields with the other metadata of the selected photos, and change them for all of these
photos.

#### Scenario: Create a field
- **WHEN** the user adds a field with a new name
- **THEN** it SHALL appear next to the selected photos at once
- **WHEN** the name is used already
- **THEN** the reason SHALL be shown, and the text that the user typed SHALL stay

#### Scenario: Field that is used
- **WHEN** photos or templates use a field, or did once
- **THEN** the list SHALL show how many photos have a value, and SHALL only offer to rename the field

#### Scenario: Several photos
- **WHEN** the selected photos have different values
- **THEN** the field SHALL say so instead of showing one of them
- **WHEN** the user changes a field that several of the photos have a different value for
- **THEN** the application SHALL ask first
- **THEN** the change SHALL be one step that can be undone

#### Scenario: Remove a value
- **WHEN** the user empties a field
- **THEN** photos with a value SHALL remember that it was removed, and photos without one SHALL NOT change

### Requirement: Templates in the Application

The settings SHALL have a list of the templates, where the user can create, change, and delete them. The user SHALL be
able to apply one to the selected photos.

#### Scenario: Apply to several photos
- **WHEN** the user applies a template to the selected photos
- **THEN** only fields without a value SHALL be filled in, as one step that can be undone
- **THEN** the application SHALL tell how many photos changed

#### Scenario: Change or delete a template
- **WHEN** the user changes or deletes a template
- **THEN** photos SHALL keep the values that they got from it

### Requirement: Custom Field Search

The text search of the Library, of smart folders, and of the MCP server SHALL include custom values without regard to
the case of Unicode letters.

#### Scenario: Unicode search
- **WHEN** a user searches for a Unicode value or field name with different letter casing
- **THEN** matching variants SHALL be found without losing the original text
- **THEN** the name of a field SHALL only find variants with a value in it

### Requirement: Feedback of Visitors

The Library SHALL show the feedback of galleries that the user brings back, with the name that the visitor entered. It
SHALL NOT change the user's own ratings, labels, or comments, unless the user takes over a value. Feedback that was not
taken over SHALL NOT be written into sidecars or exports.

#### Scenario: Visitor rates a photo
- **WHEN** a visitor gives a photo two stars that the user rated with four
- **THEN** the photo SHALL keep four stars, and the two stars SHALL be shown with the name of the visitor

#### Scenario: Take over a value
- **WHEN** a user takes over the color of a visitor
- **THEN** the label of the photo SHALL change, and the user SHALL be able to undo it

#### Scenario: Comment of a visitor
- **WHEN** a visitor comments a photo
- **THEN** the comment SHALL be in the thread of the photo, marked as coming from the gallery
- **AND** the user SHALL be able to hide it for all visitors

#### Scenario: New feedback
- **WHEN** a visitor adds something while the application is connected to the Hub
- **THEN** it SHALL appear without an action of the user
- **AND** the photos SHALL be marked until the user has seen it

### Requirement: Share a Project

The owner of a Hub SHALL be able to share any project through it. Before, the application SHALL show how many photos
are shared, whether others get the originals or only previews, and that whoever runs the Hub can read everything.
Originals SHALL be the default, and the dialog SHALL name this before anything is sent. Smart folders, watermarks, and presets of the project SHALL NOT be shared.

#### Scenario: Share an existing project
- **WHEN** a user shares a project with 200 photos
- **THEN** its photos, virtual folders, edits, ratings, labels, flags, keywords, descriptions, custom values, and comments
  SHALL be synced in the background

#### Scenario: Previews instead of originals
- **WHEN** a user chooses previews in the dialog
- **THEN** no original of the project SHALL be sent

#### Scenario: Stop sharing
- **WHEN** the owner stops sharing a project
- **THEN** it SHALL become a normal project with all photos and edits
- **AND** no originals SHALL be deleted on any computer

#### Scenario: Photo is in another project
- **WHEN** a photo in a shared project is also in one that is not shared
- **THEN** its edits SHALL be synced, and the other project SHALL NOT be sent

### Requirement: Join a Project

The user SHALL be able to join a project that somebody else shares with an invitation code, and one of their own computers
from a list. Joining SHALL NOT change photos that are already in the library.

#### Scenario: Join with a code
- **WHEN** a user enters a valid invitation code
- **THEN** the project SHALL appear in the Projects section with its photos, and fill while it is synced

#### Scenario: Code is not valid
- **WHEN** a code was used, has ended, or is wrong
- **THEN** the application SHALL say that a new one is needed

#### Scenario: Photo is already in the library
- **WHEN** a joined project has a photo with the same content as one in the library
- **THEN** the project SHALL get a virtual copy, and the photo and its edits SHALL stay as they are

#### Scenario: Leave a project
- **WHEN** a user leaves a project
- **THEN** they SHALL choose whether to keep it as a normal project or to remove what came from others
- **AND** photos that they added themselves SHALL stay in their library

### Requirement: Permissions of Members

The owner SHALL choose "View", "Comment and rate", or "Edit" for each invitation, and SHALL be able to
change it and to remove members. The Hub SHALL enforce this. If it cannot, the application SHALL say before inviting that
members can change everything.

#### Scenario: Member may only comment and rate
- **WHEN** such a member opens a photo of the project in Develop
- **THEN** the tools SHALL be disabled with the reason
- **AND** the member SHALL be able to make a virtual copy outside of the project, if they have the original

#### Scenario: Remove a member
- **WHEN** the owner removes a member
- **THEN** the member SHALL NOT receive or send changes any more
- **AND** the dialog SHALL have said that files they received cannot be taken back

### Requirement: New Photos in Shared Projects

Photos that are added to a shared project SHALL be shared, no matter how they were added.

#### Scenario: Import into a shared project
- **WHEN** a user imports, drags, or captures photos into a shared project, or a watched folder adds them
- **THEN** they SHALL appear in the project on the other computers without a further action

#### Scenario: Remove a photo
- **WHEN** a member removes a photo from the shared project
- **THEN** the other members SHALL keep the photo and its file, and be told who removed it
- **AND** its shared edits and metadata SHALL be reset as a step in the history, which they SHALL be able to take back

#### Scenario: Remove a photo with files for everyone
- **WHEN** "Delete files for everyone" is on, and a member with edit rights removes a photo
- **THEN** the files of it that other members received SHALL be moved to the trash of their system
- **AND** the photo of the member who added it SHALL NOT be deleted from their library or disk

#### Scenario: Remove a photo that somebody else removed
- **WHEN** a photo was removed by another member
- **THEN** the application SHALL offer to remove it here as well

### Requirement: Received Files Are Kept

The application SHALL keep files that it received from others, without an expiration. It SHALL only delete them for a change of
another member if the owner turned on "Delete files for everyone", which SHALL be off by default. Deleting a file on one
computer SHALL otherwise never delete it on another.

#### Scenario: File is deleted on one computer
- **WHEN** a member deletes a received file, and "Delete files for everyone" is off
- **THEN** the file SHALL stay on all other computers

#### Scenario: Setting is turned on later
- **WHEN** the owner turns on "Delete files for everyone" after photos were removed
- **THEN** the files of those photos SHALL be kept

#### Scenario: Access has ended
- **WHEN** the Hub confirms that the user has no access to a project any more
- **THEN** the application SHALL keep the received files and offer to delete them

#### Scenario: Hub cannot be reached
- **WHEN** the Hub does not answer or does not know the project
- **THEN** the application SHALL NOT treat it as the end of access

### Requirement: Originals and Previews

Files of shared photos SHALL come from a member who has them. The application SHALL verify originals with their hash.
Files from others SHALL be in a folder of their own. A photo without its original SHALL be shown with a preview, and its
edits SHALL NOT be changeable.

#### Scenario: Photo without a file
- **WHEN** a photo was added and nobody who has the file is online
- **THEN** it SHALL be shown with its name and that it waits for the file
- **AND** it SHALL be loaded as soon as somebody is online

#### Scenario: Edit with originals
- **WHEN** another member edits a photo whose original is on this computer
- **THEN** it SHALL be rendered here with the new edits

#### Scenario: Edit with previews
- **WHEN** another member edits a photo of which only a preview is on this computer
- **THEN** the application SHALL request a new preview, and mark the present one as old until it arrives

#### Scenario: Damaged file
- **WHEN** the hash of a received original does not match
- **THEN** it SHALL NOT be used, and SHALL be requested again

### Requirement: Sync of Changes

Changes to photos in shared projects SHALL be sent when an edit is finished, and those of others SHALL be shown without
an action of the user. Without a connection, changes SHALL be kept and sent later. The sync SHALL NOT block the user interface.

#### Scenario: Edit on another computer
- **WHEN** both computers are connected, the original is on both, and a photo is edited on one of them
- **THEN** the edit SHALL be shown on the other within 5 seconds, also if the photo is open there

#### Scenario: Slider is dragged
- **WHEN** a user drags a slider
- **THEN** the values in between SHALL NOT be sent one by one

#### Scenario: Large painted mask
- **WHEN** the edits of a photo are larger than the Hub accepts
- **THEN** the project SHALL need attention, and the other changes SHALL still be sent
- **AND** no value SHALL be shortened

#### Scenario: Offline
- **WHEN** a user edits photos without a connection, restarts the application, and is connected again
- **THEN** all changes SHALL be synced

#### Scenario: Go back to the own edit
- **WHEN** an edit of another member was applied
- **THEN** it SHALL be a step in the history with their name, and the user SHALL be able to go back

#### Scenario: Edit of a newer version
- **WHEN** a photo was edited with a newer Lumenark that this one cannot read
- **THEN** the application SHALL say that it must be updated
- **AND** it SHALL NOT replace that edit

#### Scenario: Hub asks to wait too long
- **WHEN** the Hub answers 429 with a `Retry-After` header, also with a very large number of seconds
- **THEN** the application SHALL wait before it asks again, but never longer than 15 minutes
- **AND** syncing and file transfer SHALL continue after that wait, and SHALL NOT stop until the application is restarted

### Requirement: Conflicts Are Decided by the User

If the same value of a photo was changed on two computers without knowing of each other, the application SHALL keep both
and ask. It SHALL NOT choose silently. Comments SHALL be merged without a question. For keywords, the folders of a photo, and
the names of folders, the last change SHALL count.

#### Scenario: Two edits of one photo
- **WHEN** two members edit the same photo while one of them is offline
- **THEN** the application SHALL show both versions as pictures with name and time, and ask which one to use
- **AND** the user SHALL be able to decide later

#### Scenario: Different values
- **WHEN** one member changes the rating and another the title of a photo
- **THEN** both SHALL be applied without a question

#### Scenario: Many conflicts
- **WHEN** there are several conflicts
- **THEN** the user SHALL be able to decide each one, or all at once

#### Scenario: Version that was not chosen
- **WHEN** a user takes the edits of the other member
- **THEN** their own SHALL stay in the history of the photo

### Requirement: Photo Comment Threads

The system SHALL maintain an authored discussion thread for each photo variant. Every comment
SHALL have a stable UUID, author display name, multiline body, UTC creation time, monotonic
revision, and deletion state. Users SHALL be able to add, read, edit, and delete comments. Author
and creation time SHALL remain immutable; edits and deletion SHALL increment the revision.

#### Scenario: Add a comment
- **WHEN** a user adds a nonempty comment to one photo
- **THEN** the comment SHALL be stored with the current Collaboration name and UTC creation time
- **THEN** it SHALL appear in the photo's thread after the catalog is reopened

#### Scenario: Edit and delete
- **WHEN** a user edits a comment body or confirms its deletion
- **THEN** the operation SHALL increment that comment's revision
- **THEN** deletion SHALL hide the comment without discarding its synchronization tombstone

#### Scenario: Invalid comment
- **WHEN** an author or body is blank, too long, or contains unsupported control characters
- **THEN** the operation SHALL be rejected with a clear validation error
- **THEN** the existing thread SHALL remain unchanged

### Requirement: Comment Variant Scope

Comments SHALL be variant-scoped. Creating a virtual copy SHALL copy the current thread with
unchanged comment IDs and revisions before later changes become independent. Explicitly combining
companion photos in the Library SHALL merge both threads before the companion variant is removed.

#### Scenario: Virtual copy
- **WHEN** a user creates a virtual copy of a photo with comments
- **THEN** the copy SHALL start with the same thread and comment IDs
- **THEN** later edits in either variant SHALL NOT change the other variant

#### Scenario: Combine companion photos
- **WHEN** a user explicitly combines a RAW photo and JPEG companion that have different threads
- **THEN** the Library combine SHALL preserve comments unique to either thread
- **THEN** shared stable IDs SHALL keep the deterministic winning revision

### Requirement: Comment Sidecar Synchronization

The system SHALL project complete comment threads, including deletion tombstones, into a
versioned `lumenark:Comments` XMP envelope. The catalog SHALL remain the system of record.
Automatic sidecar writing SHALL NOT overwrite an unknown comment or a sidecar entry that would
win the deterministic revision merge. Explicit re-import SHALL merge comments by stable ID and
revision so entries unique to either side survive. Original image files SHALL NOT be modified.

#### Scenario: Collaborator added a comment
- **WHEN** a sidecar contains a comment ID absent from the catalog
- **THEN** automatic writing SHALL leave that sidecar unchanged and request explicit re-import
- **THEN** explicit re-import SHALL merge the missing comment into the catalog

#### Scenario: Newer sidecar revision
- **WHEN** a sidecar and catalog contain the same comment ID with different revisions
- **THEN** automatic writing SHALL NOT replace the sidecar entry that would win the merge
- **THEN** explicit re-import SHALL keep the winning revision deterministically

#### Scenario: Delete travels
- **WHEN** a user deletes a comment and sidecar writing succeeds
- **THEN** the sidecar SHALL retain a tombstone with a newer revision
- **THEN** another catalog SHALL hide that comment after merging the sidecar

#### Scenario: Damaged envelope
- **WHEN** the comment envelope is malformed, duplicated, or from an unsupported version
- **THEN** import SHALL report the comment problem without discarding valid standard metadata
- **THEN** automatic writing SHALL fail closed rather than erase the envelope

### Requirement: Comments Survive Library Removal

Catalog-only photo removal and its undo SHALL preserve the complete comment projection, including
tombstones, author names, IDs, and revisions. Comment add/edit/delete operations SHALL NOT be
added to the session-only Library undo stack in this increment.

#### Scenario: Undo removal
- **WHEN** a user removes a commented photo from the catalog and undoes the removal
- **THEN** the restored photo SHALL have the same active comments and synchronization tombstones

#### Scenario: Comment edit undo boundary
- **WHEN** a user adds, edits, or deletes a comment
- **THEN** the operation SHALL persist immediately
- **THEN** the Library undo shortcut SHALL NOT be presented as undoing that comment operation
### Requirement: Catalog Wins During Foreign Develop Import

The catalog SHALL remain the system of record when foreign develop settings are read. Native Lumenark graphs and existing catalog edits SHALL NOT be overwritten implicitly by sidecar content.

#### Scenario: Existing catalog work
- **WHEN** a sidecar contains foreign develop values that differ from the current catalog graph
- **THEN** the differences SHALL be shown in an explicit re-import preview
- **THEN** no difference SHALL be applied before confirmation and a current preflight check

#### Scenario: Report provenance survives import resume
- **WHEN** an import with foreign develop compatibility results is interrupted and resumed
- **THEN** the persisted import-job report SHALL retain the per-image source, mapping provenance, counts, and field issues
- **THEN** resuming SHALL NOT apply the foreign mapping a second time

### Requirement: Merge Selected Photos
The system SHALL offer to merge the selected photos in the Library. Merging SHALL run in the background with its progress, and
the user SHALL be able to stop it. The result SHALL be saved in the folder of the photo with the middle exposure, or in the middle of a panorama, SHALL be
added to the library and to the folders of that photo, and SHALL be selected.

#### Scenario: Merge three photos
- **WHEN** the user selects three RAW photos and chooses *Merge to HDR…*
- **THEN** a window asks whether to align them and to remove movement
- **AND** the merged photo appears in the grid afterwards, and is selected

#### Scenario: Merge a panorama
- **WHEN** the user selects overlapping RAW photos and chooses *Merge to Panorama…*
- **THEN** a window asks for the projection, and whether to crop empty edges
- **AND** the panorama appears in the grid afterwards, and is selected

#### Scenario: Nothing to merge
- **WHEN** fewer than two photos are selected
- **THEN** the action cannot be chosen

### Requirement: Folder of a Project on Disk

A project SHALL be able to have one folder on disk, with a subfolder for originals and one for exports whose names the user
can change. The folder SHALL be optional, and SHALL only decide where new files go. The system SHALL NOT move, copy,
rename, or delete existing files because a folder is chosen, changed, or removed. The folder SHALL NOT be the one of another
project, inside of it, or around it. It SHALL NOT be sent to a Hub or be a part of settings profiles.

#### Scenario: Choose a folder
- **WHEN** a user chooses a folder on disk in the settings of a project
- **THEN** new imports, tethered sessions, and exports of the project SHALL suggest it
- **THEN** the photos that the project already has SHALL stay where they are

#### Scenario: Choose a folder with files
- **WHEN** the chosen folder already contains files
- **THEN** they SHALL NOT be changed or imported because of this

#### Scenario: Folder of another project
- **WHEN** a user chooses a folder that is the one of another project, inside of it, or around it
- **THEN** the system SHALL reject it and name the other project

#### Scenario: Rename or delete the project
- **WHEN** a user renames or deletes a project that has a folder on disk
- **THEN** the folder and its files SHALL stay as they are
- **THEN** undoing the deletion SHALL bring back the setting

#### Scenario: Project without a folder
- **WHEN** a project has no folder on disk
- **THEN** imports, sessions, and exports SHALL suggest what the user chose the last time

#### Scenario: Shared project
- **WHEN** a project with a folder on disk is shared through a Hub
- **THEN** the other members SHALL NOT see the folder, and SHALL be able to choose their own

#### Scenario: What the folder contains
- **WHEN** a user chooses a folder for a project
- **THEN** the system SHALL say that the folder contains the files, and that the edits are in the library

### Requirement: Photos Outside of the Project Folder

The system SHALL show how many photos of a project are stored outside of its folder on disk, and SHALL be able to show these
photos. It SHALL find them without blocking the interface.

#### Scenario: Photos in several places
- **WHEN** 20 of 300 photos of a project are stored in another folder
- **THEN** the settings of the project SHALL show this number
- **THEN** the user SHALL be able to show these 20 photos in the grid

### Requirement: Missing Project Folder

If the folder of a project is not there, the system SHALL say so before it writes files, and SHALL let the user choose
its new place. It SHALL NOT create the folder again at the old place, and SHALL NOT use another folder without asking.

#### Scenario: Drive is not connected
- **WHEN** a user starts an import, a session, or an export into a project whose folder is on a drive that is not connected
- **THEN** the system SHALL name the missing folder, and SHALL NOT write any file
- **THEN** the user SHALL be able to choose another folder for this time

#### Scenario: Folder was moved
- **WHEN** a user chooses the new place of the folder
- **THEN** the project SHALL use it
- **THEN** the photos of the library in the old folder SHALL use the files with the same content in the new one
- **THEN** photos whose file is not found or has another content SHALL stay missing, and the system SHALL say how many
