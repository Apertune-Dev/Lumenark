# Image Import Spec

## Purpose

Importing images from disk, folders, cameras, and watch folders into the
Lumenark catalog.

## Requirements

### Requirement: Import from Disk

The system SHALL import images from individual files, folders (non-recursive),
and folder trees (recursive) into the catalog.

#### Scenario: Import single file
- **WHEN** a user selects one or more image files and chooses Import
- **THEN** each file SHALL be added to the catalog with metadata extracted
- **THEN** a thumbnail SHALL be generated in the background and cached, at the latest
  when the photo is shown

#### Scenario: Import folder tree
- **WHEN** a user imports a folder with recursion enabled
- **THEN** all supported image files in the tree SHALL be imported
- **THEN** the user SHALL be able to recreate the folder structure as virtual folders

### Requirement: Supported Input Formats

The system SHALL import RAW formats (CR2, CR3, NEF, NRW, ARW, SRW, RAF, DNG,
ORF, RW2, PEF) with built-in `flashraw` and the camera's white balance; built-in
JPEG, TIFF (8/16-bit), and PNG; and provider-dependent WebP, HEIF/HEIC, AVIF,
and standalone JPEG XL when their installed decoder is available.

#### Scenario: Import RAW file
- **WHEN** a user imports a .CR3 file
- **THEN** the RAW data SHALL be decoded and a preview generated
- **THEN** EXIF metadata SHALL be extracted and stored in the catalog

#### Scenario: Unknown compression
- **WHEN** the sensor data of a RAW file cannot be decoded, but it contains a preview in
  full size
- **THEN** the preview SHALL be used

#### Scenario: Damaged RAW file
- **WHEN** a RAW file is damaged
- **THEN** it SHALL be listed as failed, and the import SHALL continue

#### Scenario: Import unsupported format
- **WHEN** a user attempts to import an unsupported file type
- **THEN** the file SHALL be skipped with a clear warning in the import report

#### Scenario: Missing additional-format decoder
- **WHEN** a user imports WebP, HEIC, AVIF, or standalone JPEG XL and its required decoder is not installed
- **THEN** the import report SHALL name the format and explain what to install
- **THEN** the file SHALL NOT be added to the catalog as a successfully decoded photo
- **THEN** other importable files SHALL continue

### Requirement: Tested Cameras

The project SHALL have a public list of the cameras whose RAW photos were tested, with at least one
camera for each RAW format that can be imported. Each photo SHALL be compared with the picture that the camera stored in
its file, in size or shape, orientation, brightness, and color. The list SHALL name known problems.

#### Scenario: Photo like in the camera
- **WHEN** a RAW photo of a tested camera without a known problem is opened
- **THEN** it SHALL have the size or shape that the camera states and be the right way up
- **THEN** its colors SHALL be close to those of the picture that the camera stored
- **THEN** camera, capture time, ISO value, and shutter speed SHALL be read if the file contains them

#### Scenario: New version of the RAW decoder
- **WHEN** the RAW decoder is updated
- **THEN** the check SHALL be repeatable with the same photos

### Requirement: Import from Camera

The system SHALL import images from cameras, phones, and memory cards. Cameras and phones
SHALL be accessed directly via USB with PTP or MTP. Memory cards, and cameras that
appear as a drive, SHALL be recognized by their `DCIM` folder.

The files SHALL always be transferred to a folder on disk that the user gives for the
import. A catalog entry SHALL NOT refer to a file on a camera or memory card.

#### Scenario: Camera detected
- **WHEN** a camera is connected via USB
- **THEN** the camera SHALL appear in the import dialog with its model name
- **THEN** the user SHALL be able to browse thumbnails on the camera

#### Scenario: Camera connected later
- **WHEN** a camera is connected while the import dialog is open
- **THEN** the user SHALL be able to search again

#### Scenario: Import from camera
- **WHEN** a user imports images from a camera or memory card
- **THEN** the user SHALL give the path of the destination folder before the import
  starts. The last or default one SHALL be suggested
- **THEN** the files SHALL be transferred to this folder and added to the catalog
- **THEN** the transfer SHALL run in a background job with progress reporting

#### Scenario: Remove photos from the camera
- **WHEN** the user has chosen to remove photos from the camera after the transfer
- **THEN** each file SHALL be removed only after its copy was compared with it
  successfully
- **THEN** files that were not imported SHALL stay on the camera

#### Scenario: Eject memory card after import
- **WHEN** the source is a memory card or camera that appears as a drive, and the user
  has chosen to eject it after the import
- **THEN** the system SHALL eject every memory card of the source once the import has
  handled all files, including any removal of source files
- **THEN** the card SHALL be gone from the file browser of the system, if its reader can
  eject cards
- **THEN** the card reader SHALL stay usable for the next card
- **THEN** the summary of the import SHALL say that the card can be removed

#### Scenario: Memory card cannot be ejected
- **WHEN** ejecting fails, for example because another program uses the card, another
  volume of it is in use, or the drive has photos of the library on it
- **THEN** the import report SHALL list the card with the reason
- **THEN** the import SHALL NOT count as failed

#### Scenario: Import stopped before ejecting
- **WHEN** an import with this choice is stopped or interrupted
- **THEN** the card SHALL NOT be ejected, so that the import can be continued
- **WHEN** it is continued and finishes
- **THEN** the card SHALL be ejected

#### Scenario: Eject not offered
- **WHEN** the source is a camera or phone connected via USB (MTP/PTP), a folder on a
  fixed disk, or a drive that the photos stay on or are copied to
- **THEN** the option to eject SHALL NOT be offered

#### Scenario: Camera is disconnected
- **WHEN** the connection is lost during an import
- **THEN** the import SHALL stop and report how many photos are missing
- **THEN** photos that were imported already SHALL stay in the library

#### Scenario: Camera cannot be used
- **WHEN** another program uses the camera, or it is locked
- **THEN** the user SHALL be told what to do

### Requirement: Watch Folder (Auto-Import)

The system SHALL monitor a folder that the user chose, and automatically import new images as they
appear, until the user stops it or closes the app. It SHALL NOT change the files in this folder.

#### Scenario: New file in watch folder
- **WHEN** a new supported image file was completely written to the watched folder
- **THEN** it SHALL be automatically imported into the catalog within 5 seconds, unless the file does
  not tell whether it is complete
- **THEN** the user SHALL see a non-blocking notification

#### Scenario: File that is still being written
- **WHEN** a file in the watched folder grows
- **THEN** it SHALL NOT be imported before it stopped changing

#### Scenario: Copying a file pauses
- **WHEN** a file in the watched folder stops changing, but the file says that the photo needs more than is there
- **THEN** it SHALL NOT be imported, no matter how long the pause is
- **THEN** the user SHALL see after 30 seconds that it was not imported, and why
- **WHEN** the rest of the file arrives
- **THEN** it SHALL be imported as one photo

#### Scenario: File that does not tell whether it is complete
- **WHEN** nothing in a file shows whether something is missing at its end, for example because its
  space was reserved before its content was written
- **THEN** it SHALL be imported only after it did not change for 30 seconds

#### Scenario: Photos that are there already
- **WHEN** a user starts to watch a folder with photos
- **THEN** these SHALL be imported only if the user chose it

#### Scenario: Show new photos
- **WHEN** a photo is imported while the Library shows its place
- **THEN** it SHALL be shown large, unless the user turned this off or is busy with a dialog, a text,
  or comparing photos

#### Scenario: RAW and JPEG
- **WHEN** the RAW and the JPEG file of a shot appear one after the other, in any order
- **THEN** they SHALL become one photo, if the user chose to combine them

#### Scenario: Folder not available
- **WHEN** the watched folder cannot be read
- **THEN** the user SHALL see it, and watching SHALL continue once it is available again

#### Scenario: Photo that cannot be imported
- **WHEN** importing a photo fails
- **THEN** the user SHALL see why, and the system SHALL try again

### Requirement: Import Presets

The system SHALL let users choose a develop preset and keywords for the photos of an import and of a
watched folder, and save these choices as a named import preset. Creator and copyright from the
settings SHALL be applied as well.

#### Scenario: Apply preset on import
- **WHEN** a user imports with a preset that adds keyword "client-X" and
  applies develop preset "Portrait Base"
- **THEN** all imported images SHALL receive the keyword and the develop settings
- **THEN** the user SHALL be able to undo the develop settings of each photo

#### Scenario: Photo with edits
- **WHEN** a photo has a sidecar with edits of Lumenark
- **THEN** these edits SHALL stay, and the keywords SHALL be added to those of the sidecar

#### Scenario: Photo that is in the library
- **WHEN** an imported photo is in the library already
- **THEN** its edits and keywords SHALL stay as they are

#### Scenario: Same as the previous photo
- **WHEN** a user chose this for a watched folder, adjusted a photo, and a new one appears
- **THEN** the new photo SHALL have the same adjustments

#### Scenario: Missing develop preset
- **WHEN** the develop preset of an import preset does not exist any more
- **THEN** the import SHALL NOT start, and the user SHALL see why

### Requirement: Duplicate Detection on Import

The system SHALL detect duplicate images during import using BLAKE3 content
hashing and SHALL give the user options for handling duplicates. It SHALL also
point out files with other content whose name and capture time are those of a
photo in the library.

#### Scenario: Duplicate detected
- **WHEN** an imported file's hash matches an existing catalog entry
- **THEN** the user SHALL be shown options: skip, keep both, or replace
- **THEN** the file SHALL be skipped if the user chooses nothing

#### Scenario: Another file of the same shot
- **WHEN** a file has the name and capture time of a photo in the library, but
  other content
- **THEN** the user SHALL be shown the same options
- **THEN** the file SHALL be imported as another photo if the user chooses nothing

#### Scenario: Keep both
- **WHEN** the user keeps both
- **THEN** the file SHALL become a photo of its own, without the edits of the other one

#### Scenario: Replace
- **WHEN** the user replaces a photo
- **THEN** the photo and its virtual copies SHALL use the new file
- **THEN** edits, ratings, keywords, and folders SHALL stay
- **THEN** the previous file SHALL NOT be deleted

#### Scenario: RAW and other formats
- **WHEN** one of the files is a RAW file and the other one is not
- **THEN** they SHALL NOT replace each other

#### Scenario: Import without a user
- **WHEN** a watched folder or a tethered camera delivers a duplicate
- **THEN** it SHALL be skipped

### Requirement: Background Import Queue

All import operations SHALL run as background jobs with progress reporting,
cancellation support, and persistence across application restarts.

#### Scenario: Cancel import
- **WHEN** a user cancels an in-progress import of 500 files
- **THEN** the import SHALL stop within 2 seconds
- **THEN** already-imported files SHALL remain in the catalog
- **THEN** the job SHALL be marked as cancelled in the job history

#### Scenario: Resume after restart
- **WHEN** the application restarts during a large import
- **THEN** the import queue SHALL persist and offer to resume on next launch

#### Scenario: Work during a large import
- **WHEN** a user works in the app while thousands of photos are imported
- **THEN** reading the catalog SHALL NOT wait for the import, or fail because of it
- **THEN** the library SHALL show the new photos without stopping the window while it reads them

### Requirement: Non-Destructive Guarantee

Import SHALL NEVER modify the content of image files. Files SHALL be referenced
in-place or transferred to a destination folder that the user has given. A transfer
SHALL leave the source file in place, unless the user has explicitly chosen
to remove it after its copy was verified.

#### Scenario: In-place import
- **WHEN** a user imports files without choosing a destination folder
- **THEN** the original files SHALL remain untouched at their original paths
- **THEN** the catalog SHALL reference the original paths

#### Scenario: Copy is damaged
- **WHEN** the content of a copy differs from its source
- **THEN** the copy SHALL be deleted and the source SHALL be kept
- **THEN** the import report SHALL list the file as failed

#### Scenario: File name is taken
- **WHEN** another file with the same name exists in the destination folder
- **THEN** the existing file SHALL NOT be changed
- **THEN** the imported file SHALL get a number after its name

### Requirement: Import Mode and Destination

Each import SHALL either leave files where they are ("reference") or copy them to a
destination folder ("copy"). The mode alone SHALL decide this. The
application SHALL remember the last mode and destination and suggest them for the next
import. Imports from a camera or memory card SHALL always use "copy".

#### Scenario: Import mode — reference
- **WHEN** the import mode is "reference" (default for files on disk)
- **THEN** files SHALL be cataloged in-place without copying

#### Scenario: Import mode — copy
- **WHEN** the import mode is "copy"
- **THEN** files SHALL be copied to the destination folder before cataloging
- **THEN** the catalog SHALL reference the copied files

#### Scenario: Organize by date
- **WHEN** "organize by date" is enabled for a copy
- **THEN** copied files SHALL be placed in a `YYYY/MM/DD` subfolder hierarchy
  under the destination
- **THEN** the date SHALL be derived from EXIF capture time, or from the modification
  time of the file if there is none

### Requirement: Virtual Folders on Import

An import SHALL be able to add its photos to a virtual folder, and to recreate the
folder structure of the source as virtual folders in it.

#### Scenario: Import into a virtual folder
- **WHEN** a user imports photos into the virtual folder "Italy"
- **THEN** all of them SHALL be in "Italy", wherever their files are stored
- **THEN** photos that were in the library already SHALL be added to it as well

### Requirement: AF Point Metadata Extraction

The system SHALL extract camera autofocus point data from EXIF/maker notes during import and store it in
the catalog for later display.

#### Scenario: Extract AF point data
- **WHEN** an image with AF point data is imported
- **THEN** the AF point position(s), selected AF area mode, and focus distance SHALL be extracted and
  stored in the catalog as far as the camera recorded them
- **THEN** the data SHALL be available for the AF point overlay

#### Scenario: Manufacturer-specific AF data
- **WHEN** importing files from Canon, Nikon, Sony, Fujifilm, or other supported manufacturers
- **THEN** manufacturer-specific AF point data (from maker notes) SHALL be parsed where possible
- **THEN** unparseable or unknown AF data SHALL be silently skipped without failing the import

#### Scenario: No AF data in file
- **WHEN** an image has no AF point metadata (e.g. manual focus, scanned film)
- **THEN** the import SHALL succeed normally
- **THEN** the catalog entry SHALL record that no AF data is available

#### Scenario: Photos of earlier versions
- **WHEN** a photo is opened that was imported before AF data was stored
- **THEN** its AF data SHALL be extracted and stored

### Requirement: Upright Photos

Photos SHALL be shown, edited and exported upright, following the orientation
stored by the camera (EXIF).

#### Scenario: Photo taken with a turned camera
- **WHEN** a user opens a portrait photo that is stored sideways
- **THEN** it SHALL be displayed upright
- **THEN** exports SHALL be upright in every viewer

### Requirement: Responsive While Opening

Photos SHALL be loaded in the background. The window SHALL stay usable, and the
open photo SHALL stay open until the next one is ready.

#### Scenario: Open another photo while one is loading
- **WHEN** a user opens a second photo before the first one is ready
- **THEN** only the second one SHALL be shown

#### Scenario: Damaged photo
- **WHEN** a photo cannot be decoded
- **THEN** the photo that was open SHALL stay open, and an error SHALL be shown

### Requirement: Precision of Opened Files

Files SHALL be opened with all bits per channel that they contain, as far as 16-bit floating
point numbers in linear light can store them.

#### Scenario: Open a 16-bit PNG
- **WHEN** a user opens a PNG file with 16 bits per channel
- **THEN** it SHALL NOT be reduced to 8 bits

### Requirement: Color Profiles of Photos

The ICC profile of a photo SHALL be applied when it is opened. Photos without a
profile, or with a damaged one, SHALL count as sRGB.

#### Scenario: Photo from a phone
- **WHEN** a user opens a JPEG file with a Display P3 profile
- **THEN** its colors SHALL not look paler than in other apps

### Requirement: Import RAW and JPEG as One Photo

The system SHALL import a RAW and a JPEG file with the same name in the same folder as one photo,
unless the user turns this off. The RAW file SHALL be the one that is edited.

#### Scenario: Memory card with both files
- **WHEN** a user imports a folder with `IMG_1.CR3` and `IMG_1.JPG`
- **THEN** the library SHALL contain one photo with the RAW file
- **THEN** the JPEG SHALL be copied or moved to the same folder, with the same name

#### Scenario: Name that is taken
- **WHEN** the RAW file gets another name because the destination has a file with its name
- **THEN** the JPEG SHALL get the same new name

#### Scenario: Unclear names
- **WHEN** a folder has several RAW files or several JPEG files with the same name
- **THEN** the system SHALL import each of them as a photo

#### Scenario: Damaged RAW file
- **WHEN** the RAW file cannot be imported
- **THEN** the JPEG SHALL be imported as a photo

#### Scenario: Metadata of the JPEG
- **WHEN** only the JPEG has a rating
- **THEN** the photo SHALL have this rating

#### Scenario: Import again
- **WHEN** a user imports files again that are in the library as a pair or as separate photos
- **THEN** the system SHALL NOT add, combine, or separate anything

#### Scenario: Choose photos
- **WHEN** a user chooses which photos to import
- **THEN** each pair SHALL be shown as one photo with a mark

### Requirement: Hot Pixels

The system SHALL find single pixels of the sensor that are much too bright, and replace them with
their surroundings when it decodes a RAW file. The file SHALL not change.

#### Scenario: Long exposure
- **WHEN** a RAW photo has colored dots from hot pixels
- **THEN** they SHALL not be visible in Develop and in exports

#### Scenario: Stars
- **WHEN** a small light covers more than one pixel
- **THEN** it SHALL stay

### Requirement: Comparing Duplicates

The import view SHALL let the user compare each possible duplicate with the
photos in the library before choosing what to do with it.

#### Scenario: Compare a photo
- **WHEN** the user opens the comparison
- **THEN** the new file and the photo in the library SHALL be shown side by side
- **THEN** zooming or moving one of them SHALL do the same to the other one
- **THEN** name, size, capture time, folder, and edits SHALL be shown, and
  differences SHALL stand out

#### Scenario: Several versions in the library
- **WHEN** the library has virtual copies or several photos that match
- **THEN** thumbnails of all of them SHALL be shown, and the user SHALL be able to
  compare with each

#### Scenario: Preview of a replacement
- **WHEN** the user chooses to replace a photo
- **THEN** the new file SHALL be shown with the edits of the library

#### Scenario: Many duplicates
- **WHEN** there are several duplicates of the same kind
- **THEN** the user SHALL be able to use one choice for all of them
- **THEN** thumbnails of all duplicates SHALL show their choice

#### Scenario: Photos on a camera
- **WHEN** the new file is on a camera
- **THEN** its small preview SHALL be shown, with a note about it, until the photo was copied from the camera
- **THEN** the copy SHALL be temporary, and it SHALL NOT count as an import

### Requirement: Photos with a High Dynamic Range

The system SHALL keep the brighter highlights of JPEG photos that contain a gain map, in the formats
Ultra HDR, ISO 21496-1, and that of iPhones. The original file SHALL NOT change.

#### Scenario: Photo of a phone
- **WHEN** a user opens a JPEG photo with a gain map
- **THEN** the photo SHALL look the same as before while HDR is off
- **THEN** the information about the photo SHALL say how many stops above white it can get

#### Scenario: Damaged gain map
- **WHEN** the gain map is damaged, or is not understood
- **THEN** the photo SHALL open without its brighter highlights

#### Scenario: Turned photo
- **WHEN** the camera stored the photo sideways
- **THEN** the brighter highlights SHALL be at the right place in the upright photo

### Requirement: HEIC and AVIF Photos

The system SHALL open and import photos in HEIC files (`.heic`, `.heif`, `.hif`) and AVIF files, with
their metadata, color profile, and all bits per channel. The original file SHALL NOT change.
HEIC SHALL use its existing system provider. AVIF pixels SHALL use dynamically loaded libheif
with an AV1 decoder, while Lumenark SHALL retain container, metadata, orientation, color,
alpha, grid, and gain-map handling. Processing time SHALL grow linearly with the number of
properties, not quadratically. An AVIF grid SHALL decode each of its tiles at most once,
however many cells refer to the same tile, and SHALL refuse a grid with more than 4096 tiles as
damaged before any tile is decoded. A tile SHALL NOT have parts of its own, and no picture
SHALL hand more than 4096 parts to a decoder.

#### Scenario: Photo of an iPhone
- **WHEN** a user imports a HEIC photo that was taken upright
- **THEN** the photo SHALL be upright, with its capture time, camera, and location
- **THEN** its brighter highlights SHALL be visible while HDR is on

#### Scenario: Missing decoder
- **WHEN** the system cannot decode HEIC or AVIF photos
- **THEN** the import report SHALL say what to install for the affected format
- **THEN** the affected photo SHALL NOT be added to the library
- **THEN** formats with an available provider SHALL still open

#### Scenario: RAW and HEIC
- **WHEN** a RAW and a HEIC file with the same name are imported from the same folder, and pairs are combined
- **THEN** they SHALL become one photo, like RAW and JPEG

#### Scenario: Photo with light above white
- **WHEN** a photo is stored in HDR10 or HLG
- **THEN** light above white SHALL be kept, and SHALL be recoverable by making the photo darker

#### Scenario: Many duplicate properties
- **WHEN** a HEIF file contains many items that share many duplicate properties
- **THEN** processing SHALL complete in time linear in the number of property references
- **THEN** no quadratic scan SHALL occur during property deduplication

#### Scenario: Grid with repeated tiles
- **WHEN** an AVIF grid refers to the same tile from several cells
- **THEN** the tile SHALL be decoded only once, and every cell SHALL show it

#### Scenario: Grid with too many tiles
- **WHEN** an AVIF grid has more than 4096 tiles
- **THEN** the decode SHALL fail with an error before any tile is decoded

#### Scenario: Grid whose tile has parts
- **WHEN** a tile of a grid itself refers to other items
- **THEN** the decode SHALL fail with an error before the tile is decoded

#### Scenario: HEIC grid with too many tiles
- **WHEN** a HEIC grid has more than 4096 tiles
- **THEN** the decode SHALL fail with an error before the system decoder receives the grid

### Requirement: WebP and Standalone JPEG XL Photos

The system SHALL open and import still WebP and standalone JPEG XL (`.jxl`) photos when
their installed providers are available, preserving dimensions, orientation, ICC color,
EXIF, and XMP metadata as stored by the format. WebP pixels SHALL use libwebp. JPEG XL
pixels SHALL use libjxl; `jxl-oxide` SHALL be used only for header and metadata parsing.
The original file SHALL NOT change. JPEG XL photos SHALL have at most 65535 pixels per
side, and the decoder SHALL NOT allocate more than 1 GiB of memory.

#### Scenario: Installed WebP provider
- **WHEN** a user imports a still WebP photo and libwebp is installed
- **THEN** the photo SHALL be decoded with its metadata and orientation
- **THEN** its thumbnail SHALL be generated

#### Scenario: Installed JPEG XL provider
- **WHEN** a user imports a supported still JPEG XL photo and libjxl is installed
- **THEN** libjxl SHALL decode the pixels and the photo SHALL retain its color and metadata
- **THEN** ProRAW decoding SHALL remain independent through `flashraw`

#### Scenario: Missing provider
- **WHEN** the required libwebp or libjxl provider is unavailable
- **THEN** the import SHALL report the missing provider and recovery guidance
- **THEN** the photo SHALL NOT be silently replaced by another decoder or preview

#### Scenario: Unsupported JPEG XL variant
- **WHEN** a JPEG XL file is animated, uses an unsupported color model, or requests JPEG reconstruction
- **THEN** the import SHALL explain the unsupported variant rather than presenting a partial image

#### Scenario: JPEG XL with excessive dimensions
- **WHEN** a JPEG XL file declares width or height greater than 65535 pixels
- **THEN** the import SHALL reject the file with an explanation before any pixel decoding
- **THEN** no large allocation SHALL be attempted

#### Scenario: JPEG XL exceeding memory limit
- **WHEN** the decoder reports an output buffer or ICC profile size greater than 1 GiB
- **THEN** the decode SHALL fail with an error rather than attempting the allocation

### Requirement: Codec Provider Inventory

The system SHALL maintain an inventory of supported image formats and their opening and
exporting providers. Each capability SHALL independently report built-in, available system
provider, compatibility fallback, not offered, or missing, with provider details and recovery
guidance where applicable. Provider detection SHALL be refreshable without confusing a missing
codec with a damaged file or missing photo.

#### Scenario: Independent capabilities
- **WHEN** a format has a decoder but no encoder, or an encoder only through compatibility fallback
- **THEN** opening and exporting SHALL report their different states independently

#### Scenario: Rescan after installation
- **WHEN** the user installs a codec and requests a provider rescan
- **THEN** the inventory SHALL use a fresh provider snapshot
- **THEN** affected previews SHALL be retried

### Requirement: Processed RAW Photos

The system SHALL open DNG files that contain finished colors for each pixel, such as Apple ProRAW, also
if they are compressed with JPEG XL.

#### Scenario: New ProRAW photo
- **WHEN** a user imports a ProRAW photo
- **THEN** it SHALL be developed from its full data, not from its preview
- **THEN** it SHALL start without sharpening and noise reduction, because the phone already did both

### Requirement: Import Videos

The system SHALL import videos together with photos from cameras, phones, memory cards, and folders. The
user SHALL be able to leave them out.

#### Scenario: Videos on a camera
- **WHEN** a user imports from a camera or memory card that contains videos
- **THEN** the videos SHALL be offered with the photos, marked with a sign for playing
- **THEN** they SHALL be copied, compared, and added to the library like photos

#### Scenario: Separate folder for videos
- **WHEN** a camera stores videos next to the `DCIM` folder, in `PRIVATE`
- **THEN** these videos SHALL be offered as well, but not their previews and small versions

#### Scenario: Without videos
- **WHEN** the user turns off **Include videos**
- **THEN** only photos SHALL be offered

#### Scenario: Canceling
- **WHEN** the user cancels while a large video is being copied
- **THEN** the import SHALL stop without waiting for the end of this video, and SHALL leave no partial copy

### Requirement: New RAW Photos with a Corrected Lens

The user SHALL be able to choose that new RAW photos start with a corrected lens. This SHALL be off at
first.

#### Scenario: New photo
- **WHEN** the setting is on, and a RAW photo with a known lens is imported or opened for the first time
- **THEN** its lens SHALL be corrected, and it SHALL not count as edited
- **THEN** resetting its edits SHALL return to this

#### Scenario: Other photos
- **WHEN** a photo is in the library already, or is no RAW photo
- **THEN** the setting SHALL not change it

### Requirement: Confirm Stopping an Import

The system SHALL ask before it stops an import that is running, and SHALL continue the import until
the user answers.

#### Scenario: Stop
- **WHEN** a user chooses to stop an import
- **THEN** the system SHALL show how many files are done, and that the others can be imported later
- **THEN** the import SHALL only stop if the user confirms it, and closing the question SHALL NOT stop it

### Requirement: Continue Interrupted Imports

The system SHALL record the progress of imports on this computer. It SHALL NOT continue an import by
itself, and SHALL NOT include the record in backups.

#### Scenario: Application ends during an import
- **WHEN** the application ends unexpectedly and the user continues the import
- **THEN** each file SHALL be in the library exactly once, also if the user chose to keep duplicates
- **THEN** the destination folder SHALL NOT contain incomplete copies under the names of photos

#### Scenario: Application is started again
- **WHEN** an import was interrupted and the user starts the application again
- **THEN** the system SHALL show how many files are left and offer to continue

#### Scenario: Files failed
- **WHEN** files of an import failed and the user tries them again
- **THEN** the system SHALL import only these files and those that are left

#### Scenario: Backup restored
- **WHEN** the user restores a backup of the catalog
- **THEN** the system SHALL forget all recorded imports, and say so before

#### Scenario: Unclear whether a file was imported
- **WHEN** the library, the copy, and the source do not confirm that a photo is safe
- **THEN** the system SHALL keep the source file and list it in the report

#### Scenario: Drive is not connected
- **WHEN** the source or the destination is missing
- **THEN** the import SHALL stay interrupted, and the system SHALL say what is missing
- **THEN** no other files SHALL be reported as failed because of that

#### Scenario: Connection to the camera is lost
- **WHEN** a camera is disconnected during an import
- **THEN** the import SHALL be interrupted, without reporting files as failed because of that
- **THEN** it SHALL be possible to continue when the camera is connected again, also at another port

#### Scenario: Another memory card in the camera
- **WHEN** the user continues an import and the camera has other photos with the same names
- **THEN** the system SHALL NOT import or delete them

#### Scenario: Record from another version
- **WHEN** the record of an import is damaged or from an unknown version
- **THEN** the system SHALL leave it unchanged and report it

### Requirement: Capture Time Metadata Preservation

Import SHALL preserve the source of the effective local capture time together with its numeric
offset, optional named zone, provenance, and original raw value. Import SHALL NOT modify original
image contents.

#### Scenario: EXIF offset
- **WHEN** an image contains EXIF `DateTimeOriginal` and `OffsetTimeOriginal`
- **THEN** the local reading and numeric offset SHALL be stored together
- **THEN** the original lexical value and EXIF provenance SHALL be retained for reset and round-trip

#### Scenario: XMP offset and zone
- **WHEN** an XMP sidecar supplies a capture date with a numeric offset and Lumenark zone details
- **THEN** the effective local reading SHALL NOT be converted to UTC
- **THEN** the offset, zone name, XMP provenance, and original value SHALL be preserved

#### Scenario: Unknown source zone
- **WHEN** EXIF or XMP contains no numeric offset or named zone
- **THEN** the offset and zone SHALL remain unknown
- **THEN** import SHALL NOT substitute UTC or the host machine's time zone

#### Scenario: Invalid source offset
- **WHEN** a source offset cannot be parsed
- **THEN** the effective offset SHALL be treated as unknown and the raw source value retained
- **THEN** the image import SHALL continue

#### Scenario: File modification fallback
- **WHEN** neither EXIF nor XMP supplies a capture time
- **THEN** the file modification fallback SHALL be marked `FileModified` and not camera-known
- **THEN** no capture offset SHALL be asserted from the host machine

#### Scenario: Hash mismatch
- **WHEN** the file at a catalog path has a different content hash from the catalog row
- **THEN** its capture time, details, and camera metadata SHALL NOT be associated with the old row
- **THEN** background enrichment SHALL leave the row available for a later matching-file retry

#### Scenario: XMP-only replacement
- **WHEN** a replacement file supplies a known capture time only through XMP or its sidecar
- **THEN** that local value, offset, provenance, and original details SHALL be adopted for the new file identity
- **THEN** an estimated replacement value SHALL NOT overwrite an existing known value
- **THEN** each variant SHALL independently preserve a user-owned estimated value or adopt the replacement's estimated value, as applicable

#### Scenario: Original remains unchanged
- **WHEN** capture-time metadata is imported or refreshed
- **THEN** the original file's content hash SHALL remain unchanged

### Requirement: Custom Metadata Interchange Import

The system SHALL map explicitly supported custom field IDs and namespaces when reading
XMP metadata and SHALL preserve unknown XMP properties rather than discarding them.

#### Scenario: Unknown XMP preservation
- **WHEN** a sidecar contains custom or third-party XMP properties that Lumenark does not map
- **THEN** importing and later writing the sidecar SHALL preserve those properties
- **THEN** only explicitly mapped custom values SHALL be changed

#### Scenario: Stable-ID import conflicts
- **WHEN** an incoming field has the same stable ID as a catalog definition
- **THEN** the catalog definition SHALL win and a compatible value SHALL be imported with a
  definition-conflict report
- **WHEN** a different stable ID uses the same normalized name, namespace, and scope
- **THEN** the incoming entry SHALL be skipped and reported rather than assigned by name
- **THEN** valid entries and the new photo SHALL share one atomic catalog transaction

#### Scenario: Explicit custom-value re-import
- **WHEN** a user explicitly re-imports a base variant's sidecar
- **THEN** only custom entries present in that sidecar SHALL change
- **THEN** a present null SHALL clear a value and an absent field SHALL remain untouched
- **THEN** virtual copies SHALL NOT read or overwrite the base variant's sidecar values

#### Scenario: Unsupported envelope and source integrity
- **WHEN** the custom-metadata envelope has an unsupported version, malformed structure, or
  duplicate entries for a current stable ID
- **THEN** the affected entries SHALL be reported and the sidecar SHALL NOT be replaced
- **THEN** original photo and source sidecar bytes SHALL remain unchanged during import

### Requirement: Comment Import and Re-import

The system SHALL read valid Lumenark comment envelopes during initial import and explicit sidecar
re-import. Initial import SHALL store comments atomically with the photo and standard metadata.
Explicit re-import SHALL merge rather than replace the thread. Invalid comment data SHALL be
reported without discarding valid standard metadata or modifying original images.

#### Scenario: New photo with a thread
- **WHEN** a user imports a photo whose sidecar contains active comments and tombstones
- **THEN** the new catalog entry SHALL contain the complete synchronization projection
- **THEN** the Library SHALL show only the active comments

#### Scenario: Merge two catalogs
- **WHEN** the catalog and sidecar contain different comments and different revisions of a shared ID
- **THEN** explicit re-import SHALL preserve comments unique to either side
- **THEN** stable IDs, revisions, deletion state, and deterministic tie-breaks SHALL select the winner

#### Scenario: Existing path
- **WHEN** an imported path is already in the catalog
- **THEN** the import SHALL NOT silently replace its thread with sidecar content
- **THEN** explicit re-import SHALL remain the way to merge that sidecar
### Requirement: Versioned Foreign Develop Import

The system SHALL import only an explicitly versioned subset of global Lightroom/Camera Raw develop settings from XMP. The mapping SHALL record source, mapping-version, process-version, and application-version provenance. Unsupported process versions SHALL fail closed, and unsupported fields SHALL be reported per property rather than guessed.

#### Scenario: Supported global settings on initial import
- **WHEN** a new photo has Camera Raw Process-2012 global settings and no native Lumenark edit graph
- **THEN** every supported valid field SHALL be mapped into the new photo's edit graph as an import history transition
- **THEN** the import report SHALL identify the mapping provenance and each unsupported or invalid field

#### Scenario: Single photo opened directly
- **WHEN** a new photo is opened directly instead of through a batch import
- **THEN** the same supported global mapping and catalog-wins rules SHALL apply
- **THEN** the application SHALL show the same per-field compatibility report

#### Scenario: Native Lumenark graph exists
- **WHEN** the selected XMP source contains a native Lumenark edit graph and foreign develop settings
- **THEN** the native graph SHALL be used and the foreign mapping SHALL NOT be applied
- **THEN** the foreign settings SHALL remain in the source XMP and be reported as not applied

#### Scenario: Older or unknown process version
- **WHEN** a sidecar declares a process version outside the supported mapping subset
- **THEN** no foreign develop value SHALL be applied
- **THEN** the compatibility report SHALL identify the process-version issue

#### Scenario: Duplicate import of a catalog photo
- **WHEN** a photo already in the catalog is imported again without an explicit re-import action
- **THEN** its catalog metadata and edit graph SHALL remain unchanged
- **THEN** no foreign setting SHALL silently overwrite catalog work

### Requirement: Explicit Re-import Preview and Confirmation

The system SHALL show mapped before/after values and per-field compatibility issues before an explicit sidecar re-import changes foreign develop settings. Confirmation SHALL be bound to the previewed sidecar content, catalog graph, and standard/custom catalog metadata.

#### Scenario: Preview before confirmation
- **WHEN** a user requests re-import for a photo with supported and unsupported foreign develop fields
- **THEN** the confirmation view SHALL list each mapped before/after value and each unsupported or invalid property
- **THEN** cancelling SHALL leave the catalog, original photo, and sidecar unchanged

#### Scenario: Confirmed field-level merge
- **WHEN** the user confirms a current preview for a photo without a native sidecar graph
- **THEN** only the supported mapped global controls SHALL change in the catalog graph
- **THEN** unrelated layers, geometry, repairs, lens corrections, profiles, looks, and other edits SHALL be preserved
- **THEN** the change SHALL be recorded in the existing edit history

#### Scenario: Stale preview
- **WHEN** the sidecar content, current catalog graph, standard catalog metadata, or custom metadata values or definitions change after the preview and before confirmation
- **THEN** the confirmed action SHALL be rejected before any selected photo is changed
- **THEN** the user SHALL be asked to preview the re-import again

### Requirement: Foreign XMP and Original-File Preservation

Third-party develop import SHALL NOT modify original image files or remove unsupported foreign XMP. Later Lumenark sidecar writes SHALL preserve foreign properties and unknown namespaces.

#### Scenario: Unsupported content survives import and write-back
- **WHEN** a sidecar contains unsupported fields, structured foreign XML, and an unknown namespace
- **THEN** import SHALL leave the original photo and source sidecar bytes unchanged
- **THEN** a later Lumenark sidecar write SHALL preserve the unsupported fields, structured XML, and unknown namespace

#### Scenario: Virtual copy re-import
- **WHEN** a user requests sidecar re-import for a virtual copy
- **THEN** the virtual copy SHALL retain its own catalog graph and values
- **THEN** no base-variant sidecar mapping SHALL be collapsed into that virtual copy

### Requirement: Import into a Project Folder

If photos are imported into a project that has a folder on disk, the system SHALL suggest copying them to its folder for
originals. The user SHALL be able to choose another folder, or to leave the files where they are. The suggestion SHALL NOT turn on
deleting source files, and SHALL NOT change what is suggested for imports outside of the project.

#### Scenario: Import from a memory card
- **WHEN** a user imports photos from a memory card into a project with a folder on disk
- **THEN** copying to the folder for originals SHALL be preselected
- **THEN** the source files SHALL stay, unless the user chooses to delete them for this import

#### Scenario: Files that are in the folder already
- **WHEN** a user imports photos that are inside of the folder of the project
- **THEN** they SHALL be added to the library without another copy

#### Scenario: Choose something else once
- **WHEN** a user chooses another folder for one import into the project
- **THEN** the next import into this project SHALL suggest the folder of the project again

#### Scenario: Next import into another project
- **WHEN** a user imports into a project with a folder, and then into one without a folder
- **THEN** the second import SHALL suggest what the user chose before for imports outside of projects with a folder

#### Scenario: Continue an interrupted import
- **WHEN** an import was interrupted, and the folder of the project was changed since
- **THEN** continuing it SHALL use the destination that the import started with

#### Scenario: Exports in the folder
- **WHEN** a user imports or watches a folder that contains the folder for exports of a project
- **THEN** the files in it SHALL be left out, and the system SHALL say so
- **WHEN** the user chooses the folder for exports itself
- **THEN** its files SHALL be offered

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
