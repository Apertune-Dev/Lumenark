# Export Spec

## Purpose

Rendering and exporting edited images to various formats, sizes, and destinations.

## Requirements

### Requirement: Export Formats

The system SHALL support exporting to: JPEG, TIFF (8/16-bit), PNG, WebP, AVIF,
DNG, and the original RAW format (copy). JPEG, PNG, and TIFF SHALL remain built in.
WebP SHALL support lossy quality 1–100 and lossless mode, with metadata. DNG export SHALL
copy the original RAW file when the source is RAW. Provider rules are stated in
the scenarios below; standalone JPEG XL export is not added.

#### Scenario: Export WebP
- **WHEN** a user exports an image as WebP and the required providers are installed
- **THEN** the edit graph SHALL be rendered at full resolution
- **THEN** the output SHALL be encoded with the chosen quality, or lossless, and with the selected metadata

#### Scenario: WebP encoder missing
- **WHEN** libwebp or libwebpmux is unavailable and the user selects WebP directly or through a preset
- **THEN** the export SHALL NOT start and SHALL explain what to install
- **THEN** an existing destination file SHALL remain unchanged

#### Scenario: AVIF system encoder and compatibility fallback
- **WHEN** a user exports AVIF
- **THEN** a capable libheif encoder SHALL be preferred
- **THEN** operations it cannot preserve SHALL use the existing bundled fallback without dropping alpha, metadata, color, or HDR information

#### Scenario: Export DNG from RAW source
- **WHEN** a user exports a RAW photo as DNG
- **THEN** the original RAW file SHALL be copied to the destination with a .dng extension
- **THEN** the file content SHALL be identical to the original

#### Scenario: Export DNG from non-RAW source
- **WHEN** a user exports a JPEG photo as DNG
- **THEN** the export SHALL fail with an error explaining that DNG requires a RAW source

#### Scenario: Export JPEG
- **WHEN** a user exports an image as JPEG at quality 90
- **THEN** the edit graph SHALL be rendered at full resolution
- **THEN** the output SHALL be encoded as a baseline or progressive JPEG

#### Scenario: Export 16-bit TIFF
- **WHEN** a user exports as 16-bit TIFF
- **THEN** the full dynamic range of the edit SHALL be preserved

### Requirement: Export Resize

The system SHALL support resizing on export by: dimensions (width/height/long
edge/short edge), megapixels, percentage, or preset sizes. Resampling
algorithms SHALL include at minimum: Lanczos, Bicubic, Bilinear, and Nearest.
Resize SHALL be applied in linear light before color space conversion.

#### Scenario: Resize for web
- **WHEN** a user exports with "2048px long edge" and Lanczos resampling
- **THEN** the output SHALL have its longest side at exactly 2048 pixels

#### Scenario: Own size
- **WHEN** a user chooses the long edge, the width, the height, or a percentage, and enters a number
- **THEN** photos SHALL be exported with that size and their proportions, and smaller ones SHALL NOT be enlarged unless **Enlarge with AI** is on
- **THEN** export presets SHALL keep the size

#### Scenario: Size in megapixels
- **WHEN** a user chooses megapixels, enters 2.5, and exports photos with different proportions
- **THEN** each photo SHALL have 2.5 million pixels, as close as whole pixels allow, and keep its proportions
- **THEN** photos with fewer pixels SHALL NOT be enlarged unless **Enlarge with AI** is on
- **THEN** export presets SHALL keep the size

### Requirement: Enlargement in Exports

The system SHALL offer to enlarge exported photos that are smaller than the chosen size with a neural network, to at most four times
the width and height. It SHALL be off by default. It SHALL happen after all edits and the crop, and before output sharpening and the watermark. It SHALL
NOT change the edits, the original, or the library. Export presets SHALL keep the choice.

#### Scenario: Twice the size
- **WHEN** a user turns on **Enlarge with AI**, chooses 200%, and exports a photo
- **THEN** the file SHALL have twice the width and height of the edited photo, with more details than interpolation gives

#### Scenario: Photo that is large enough
- **WHEN** the edited photo is at least as large as the chosen size
- **THEN** it SHALL be exported like without **Enlarge with AI**

#### Scenario: Too large
- **WHEN** the enlarged photo would have more than 400 million pixels, or a side that is too long for the file format
- **THEN** the export of this photo SHALL fail with a message about its size before the enlargement starts

#### Scenario: Stopping
- **WHEN** a user cancels the export while a photo is enlarged
- **THEN** the export SHALL stop soon without a file for this photo, which SHALL be shown as not exported

### Requirement: Exports and Prints of Enlarged Edits

If the edits of a photo enlarge it, exports and prints SHALL do it too, without another setting. Sizes of an export SHALL count from the
enlarged photo. The network SHALL only run if the result has more pixels than the edited photo without it. Together with **Enlarge with
AI**, a photo SHALL be enlarged to at most four times its width and height.

#### Scenario: Export without a size
- **WHEN** a user exports a photo that its edits enlarge 3 times
- **THEN** the file SHALL have three times the width and height of the edited photo

#### Scenario: Small export
- **WHEN** a user exports it with a long edge that is shorter than that of the photo before the enlargement
- **THEN** the file SHALL have this size, and the network SHALL NOT run

#### Scenario: Too large
- **WHEN** the result would have more than 400 million pixels, or a side that is too long for the file format
- **THEN** the export of this photo SHALL fail with a message about its size before the enlargement starts

#### Scenario: JPEG of the camera
- **WHEN** the JPEG of the camera is exported without edits
- **THEN** it SHALL keep its size

#### Scenario: Print
- **WHEN** the place of such a photo on the page needs more pixels than the edited photo has
- **THEN** the network SHALL add them, up to the factor of the edit and 400 million pixels, and the usual interpolation the rest

#### Scenario: Stop an upload
- **WHEN** a user stops publishing a gallery while the network enlarges one of its photos
- **THEN** the network SHALL stop as well

### Requirement: Print Layouts

The system SHALL compose photos on a page for printing. Page setup SHALL
include paper size (built-in sizes and custom dimensions in
millimeters), orientation (portrait/landscape), and margins. Layout
templates SHALL include: Single Image (one photo scaled to fit the
printable area, with alignment and rotate-to-fit options), Contact Sheet
(a rows × columns grid of photos with configurable spacing), and Picture
Package (one photo repeated in several standard sizes on one page). The
layout computation SHALL be pure geometry, independent of rendering. Custom
dimensions SHALL be from 50 to 610 mm, and the orientation SHALL decide which side
is the width. If the margins leave no room, nothing SHALL be saved or printed.

#### Scenario: Single image on A4
- **WHEN** a user prints one landscape photo on A4 portrait with default margins
- **THEN** the photo SHALL be scaled to fit the printable area, keeping its aspect ratio
- **AND** the margins SHALL remain paper white

#### Scenario: Contact sheet
- **WHEN** a user chooses a 3 × 3 contact sheet with nine photos
- **THEN** each photo SHALL fill one cell, scaled to fit while keeping its aspect ratio

#### Scenario: Picture package
- **WHEN** a user chooses a picture package with a large and a small cell
- **THEN** the same photo SHALL appear in both cells at their respective sizes

#### Scenario: Custom paper
- **WHEN** a user chooses **Custom** as paper and enters 100 × 150 mm
- **THEN** the preview, the PDF file, and the print job SHALL have pages of this size

#### Scenario: Photo larger than the page
- **WHEN** a photo's aspect ratio does not fit the printable area at any rotation
- **THEN** the photo SHALL be scaled down to fit; it SHALL NOT be cropped or enlarged beyond the printable area

### Requirement: Captions in Prints

The Single Image layout SHALL offer to print the title, the caption, or the file
name of each photo below it, in a size from 6 to 48 points. It SHALL be off by
default, and print presets SHALL keep the choice. The photo SHALL be made smaller
so that both fit into the printable area. Long text SHALL be broken into lines,
and end with "…" if it needs more than a third of the height. A photo without the
chosen text SHALL be printed like without captions. The Print module SHALL show
how many photos do not have the text, for how many it is too large, and how many have characters that the font
cannot print, which are left out.

#### Scenario: Title below a photo
- **WHEN** a user chooses **Title** as the text below photos, and a photo has the title "Boat"
- **THEN** "Boat" SHALL be below the photo in the preview, the PDF file, and the print, and SHALL NOT cover it

#### Scenario: Turned photo
- **WHEN** a photo in landscape format is turned to fill a page in portrait format
- **THEN** its text SHALL be turned in the same way, so that it is below the photo for somebody who looks at the photo upright

#### Scenario: Photo without a title
- **WHEN** one of several photos has no title
- **THEN** it SHALL be as large as without captions, and the Print module SHALL say that one photo does not have this text

#### Scenario: Characters that the font does not have
- **WHEN** a title has Chinese characters
- **THEN** the Print module SHALL say that they are left out, before the user prints

### Requirement: Print Color Management

Printing SHALL use the same color pipeline as export: the output color
SHALL be sRGB or a user-chosen ICC profile for RGB (`PrinterProfile`) with
rendering intent and black point compensation. Profiles for CMYK SHALL be
refused when they are chosen, with the reason.
Print sharpening SHALL offer the "Print glossy" and "Print matte"
presets with an amount control, applied at the target pixel size after
scaling.

#### Scenario: Print with a printer profile
- **WHEN** a user chooses a printer ICC profile with relative colorimetric intent
- **THEN** each page SHALL be color-converted through that profile before it is sent or saved

#### Scenario: Print sharpening for matte paper
- **WHEN** a user enables "Print matte" sharpening at a chosen amount
- **THEN** each photo SHALL receive output sharpening with the matte preset at its printed pixel size

### Requirement: Print to PDF

The system SHALL write composed pages to a PDF file on every platform,
with one PDF page per print page at the correct physical size. This SHALL
work without any printer installed. If the pages have the colors of an ICC
profile, the file SHALL contain it.

#### Scenario: Save as PDF
- **WHEN** a user chooses "Save as PDF" in the Print module
- **THEN** a PDF file SHALL be written with one page per print page
- **AND** each PDF page SHALL have the physical dimensions of the chosen paper size

### Requirement: Direct Print Submission

The system SHALL send composed pages to a printer the operating system
knows. On Linux and macOS, submission SHALL use IPP to the local CUPS
server without linking libcups. On Windows, submission SHALL use the
GDI print API. The submission backend SHALL be behind a platform
abstraction so the layout and rendering code is shared. The job SHALL tell the
printer the paper size and the number of copies, and pages SHALL keep their
size on the paper. The default printer of the system SHALL be chosen at first.

#### Scenario: Choose a printer and print
- **WHEN** a user picks a printer from the system printers and clicks Print
- **THEN** the composed pages SHALL be sent to that printer as a print job
- **AND** the job SHALL appear in the system print queue

#### Scenario: Landscape page on other paper than usual
- **WHEN** a user prints a page of A3 in landscape format on a printer that uses A4 otherwise
- **THEN** the job SHALL ask for A3 paper, and the page SHALL be turned to fill it without changing its proportions

#### Scenario: No printer available
- **WHEN** the system has no printers
- **THEN** the Print module SHALL still offer "Save as PDF"
- **AND** the printer chooser SHALL explain that no printer was found

### Requirement: Enlargement in Prints

The system SHALL offer to enlarge photos that have fewer pixels than their print needs with the network for exports, to at most four times the
width and height. It SHALL be off by default, and print presets SHALL keep the choice. It SHALL happen after all edits and the crop, and
before print sharpening. The preview SHALL NOT use it. The Print module SHALL show how many photos it enlarges.

#### Scenario: Small photo on a large page
- **WHEN** a user turns on **Enlarge with AI** in the Print module and prints a photo with 700 pixels on A4 at 300 DPI
- **THEN** the photo SHALL have more details in the print than interpolation gives

#### Scenario: Enough pixels
- **WHEN** a photo has at least as many pixels as its place on the page needs
- **THEN** it SHALL be printed like without **Enlarge with AI**

#### Scenario: Several times on a page
- **WHEN** a picture package contains a photo in several sizes
- **THEN** the photo SHALL be enlarged only once

### Requirement: Prints in the Background

The system SHALL prepare prints and PDF files without blocking the window, and show the progress in all modules. They SHALL have all pixels of
the chosen resolution, and photos SHALL keep their proportions, also when they are cropped or turned. If the edits remove noise with a
network, prints SHALL do it too.

#### Scenario: Stopping
- **WHEN** a user cancels a print while a photo is enlarged
- **THEN** it SHALL stop soon, nothing SHALL be sent to the printer, and no file SHALL be written or replaced

#### Scenario: Closing the app
- **WHEN** a user closes the app while a print is prepared
- **THEN** the app SHALL ask whether to finish or stop it

#### Scenario: Resolution of a PDF file
- **WHEN** a user saves an A4 page at 300 DPI as a PDF file
- **THEN** its picture SHALL have 2480 × 3508 pixels

### Requirement: Output Sharpening

The system SHALL provide output sharpening applied after resizing, with
presets for "Screen" and "Print" (glossy/matte) and an amount control.

#### Scenario: Sharpen for screen
- **WHEN** a user exports with "Sharpen for Screen" at low amount
- **THEN** the resized image SHALL receive appropriate output sharpening

### Requirement: Color Space Conversion

The system SHALL support exporting in sRGB, Display P3, Adobe RGB (1998), Rec. 2020, and ProPhoto
RGB, and in an RGB or CMYK ICC profile that the user chooses. Every exported JPEG, PNG, TIFF, WebP,
and AVIF file SHALL contain the ICC profile of its colors. The profiles of the color spaces SHALL
follow the ICC specification. A profile of the user SHALL be stored unchanged.

#### Scenario: Export for print lab
- **WHEN** a user exports as Adobe RGB TIFF with embedded profile
- **THEN** the output SHALL be tagged with the Adobe RGB ICC profile

#### Scenario: AVIF in a larger color space
- **WHEN** a user exports the same photo as AVIF in sRGB and in Display P3
- **THEN** both files SHALL have the same colors in another color-managed app, except for those
  that sRGB does not contain

#### Scenario: Profile of a print lab
- **WHEN** a user chooses the ICC file of a print lab and exports a photo
- **THEN** the photo SHALL be converted to this profile with the chosen intent
- **AND** the file SHALL contain the profile

#### Scenario: Printing press
- **WHEN** a user chooses a CMYK profile and exports a photo as JPEG or TIFF
- **THEN** the file SHALL contain the four inks and the profile

### Requirement: Watermarking

The system SHALL support text and image watermarks with adjustable position
(9-grid + custom offset), opacity, scale, and font selection for text. A
watermark in the settings SHALL apply to every export. The watermark of a
project SHALL replace it for exports from this project.

#### Scenario: Text watermark
- **WHEN** a user applies a "© 2025 Name" text watermark at bottom-right
- **THEN** the watermark SHALL be rendered onto the exported image
- **THEN** the original and the catalog edit SHALL NOT include the watermark

#### Scenario: Logo
- **WHEN** a user chooses a PNG, JPEG, WebP, or TIFF file as the logo and exports a photo
- **THEN** the logo SHALL be rendered onto the exported image with its colors and proportions, and its transparent parts
  SHALL stay invisible
- **THEN** the same SHALL happen after the user moved or deleted that file

#### Scenario: Something of the watermark is missing
- **WHEN** the logo or the font of a watermark is not on the computer, and the user exports a photo
- **THEN** the export of this photo SHALL fail with a message that names what is missing, and there SHALL be no file
  without the watermark
- **THEN** the same SHALL happen if the user wants a logo but did not choose one yet

#### Scenario: Several lines and other fonts
- **WHEN** a user enters a text with two lines, chooses a font of the system, and a position at the right
- **THEN** both lines SHALL have this font and end at the same place at the right

#### Scenario: Characters that the font does not have
- **WHEN** the text has characters that the chosen font does not have
- **THEN** the application SHALL tell the user to choose another font

#### Scenario: Custom offset
- **WHEN** a user drags the watermark in the preview, or changes its offset
- **THEN** it SHALL be at this place in exported images, at any place of the image, and SHALL NOT leave it

#### Scenario: Larger than the image
- **WHEN** the text or the logo does not fit into an exported image
- **THEN** it SHALL be made smaller until it fits

#### Scenario: Preview
- **WHEN** a user changes a watermark
- **THEN** the application SHALL show it on the first photo that is exported or in the project, or on a gray picture
  without one, and as it will be in the file
- **THEN** the preview SHALL follow later edits of this photo
- **THEN** the window SHALL stay responsive

#### Scenario: Global watermark
- **WHEN** a user enables a global watermark in Settings and exports a photo
- **THEN** the watermark SHALL be rendered onto the exported image

#### Scenario: Project overrides global
- **WHEN** a user exports within a project that has its own watermark, and a
  global watermark is also configured
- **THEN** the project watermark SHALL be rendered, not the global one

#### Scenario: No watermark
- **WHEN** a user exports and neither the project nor the global settings
  have a watermark enabled
- **THEN** the exported image SHALL have no watermark

#### Scenario: Watermark configuration
- **WHEN** a user edits a project's watermark in the project settings dialog
- **THEN** they SHALL be able to choose a text or a logo, and to set the 9-grid position, offset, scale, and
  opacity, and for a text the font and color (white or black)
- **THEN** switching between text and logo SHALL NOT lose the other one

### Requirement: Metadata Control

The system SHALL allow controlling which metadata is included in exports:
all, none, or custom selection (EXIF, IPTC, XMP, GPS, camera info, etc.).

Exported files SHALL carry the catalog's current flat metadata (rating,
label, keywords, caption/title, copyright, creator, GPS, capture time) as
embedded XMP/IPTC, so that metadata travels with shared images. The Lumenark
edit graph SHALL NOT be embedded by default; it MAY be included under the
custom selection via the `lumenark:` namespace. DNG export copies the
original unchanged and SHALL NOT rewrite metadata.

#### Scenario: Strip GPS on export
- **WHEN** a user exports with "exclude GPS" enabled
- **THEN** the output file SHALL contain no GPS coordinates

#### Scenario: Keywords travel with the export
- **WHEN** a user exports an image that has keywords and rating in the catalog
- **THEN** the exported file SHALL contain those keywords in `dc:subject` and
  the rating in `xmp:Rating`
- **THEN** the catalog entry SHALL be unchanged by the export

#### Scenario: Edit graph not embedded by default
- **WHEN** a user exports with the default metadata selection
- **THEN** the output file SHALL NOT contain the Lumenark edit graph

### Requirement: Export Presets

The system SHALL support saving export configurations (format, size, quality,
color space, watermark, metadata, destination) as named reusable presets. It
SHALL also provide built-in export presets combining format, quality,
resize, and color space settings for common use cases. Presets SHALL include
at minimum: Instagram (1080px JPEG q80 sRGB), Web (2048px JPEG q85 sRGB),
Web WebP (2048px WebP q80 sRGB), Print (full-res TIFF 16-bit Adobe RGB),
and Email (1024px JPEG q75 sRGB).

#### Scenario: Apply Instagram preset
- **WHEN** a user selects the "Instagram" export preset
- **THEN** the export SHALL use JPEG format at quality 80
- **THEN** the output SHALL be resized to 1080px on the long edge
- **THEN** the color space SHALL be sRGB

#### Scenario: Apply export preset
- **WHEN** a user selects the "Web Gallery" export preset
- **THEN** all associated settings SHALL be applied to the export dialog

### Requirement: Batch Export Queue

Export operations SHALL run as background jobs in a persistent queue with
progress reporting, cancellation, and retry-on-failure.

#### Scenario: Batch export 200 images
- **WHEN** a user exports 200 images with a preset
- **THEN** a queue job SHALL be created
- **THEN** progress SHALL be visible in a status panel
- **THEN** the queue SHALL survive application restart

### Requirement: Export Destination

The system SHALL support exporting to: a chosen folder, a subfolder hierarchy
mirroring the catalog structure, or the same folder as the original.

#### Scenario: Chosen folder
- **WHEN** a user chooses a folder and starts the export
- **THEN** all exported files SHALL be written to this folder

#### Scenario: Structure of the catalog
- **WHEN** a user exports photos of several virtual folders and chooses to keep the structure
- **THEN** each file SHALL be written to a subfolder named like the virtual folder of its photo

#### Scenario: Folder of the original
- **WHEN** a user exports photos to the folders of their originals
- **THEN** each file SHALL be written next to its original
- **THEN** no original SHALL be overwritten

#### Scenario: Photo in several virtual folders
- **WHEN** a photo is in several virtual folders and the user keeps the structure
- **THEN** it SHALL be exported once, into the folder that the user exports from if it is in there

#### Scenario: Files next to originals
- **WHEN** a file with the name of the export exists in the folder of an original
- **THEN** it SHALL NOT be replaced, even if it is not in the catalog

### Requirement: Non-Destructive Export

Export SHALL NEVER overwrite original files. If an export path collides with
an existing file, the user SHALL be prompted to rename, skip, or overwrite
(the overwrite SHALL only ever target previously exported files, never
originals tracked in the catalog). An original SHALL be recognized by the file
itself, also if the export path is a link to it. Both files of a RAW and JPEG pair
are originals.

#### Scenario: Collision with original
- **WHEN** an export path would overwrite an original image tracked in the catalog
- **THEN** the export SHALL be blocked with an error message

#### Scenario: Link to an original
- **WHEN** an export path is a hard link or symbolic link to an original image
- **THEN** the export SHALL be blocked with an error message

### Requirement: Complete Exports Only

An export SHALL replace an existing file only once the new file is complete.

#### Scenario: Export fails
- **WHEN** exporting over a previous export fails, for example because the disk is full
- **THEN** the previous export SHALL still be there, unchanged

### Requirement: Metadata Is Kept

Until users can choose metadata, exports SHALL contain the EXIF data and the RGB
color profile of the original. The orientation SHALL match the exported pixels,
and an embedded preview of the unedited photo SHALL NOT be shown by viewers.

#### Scenario: Photo with a wide color profile
- **WHEN** a user exports a photo that has an Adobe RGB profile
- **THEN** the export SHALL have the same profile

### Requirement: Responsive While Exporting

Exports SHALL run in the background with the edits at the time of the export.
Closing the app SHALL not cut off a running export.

#### Scenario: Edit during an export
- **WHEN** a user changes the photo while it is being exported
- **THEN** the export SHALL not contain that change

### Requirement: Bits per Channel

The user SHALL be able to choose between 8 and 16 bits per channel for PNG files. JPEG
files have 8.

#### Scenario: Export 16-bit PNG
- **WHEN** a user exports a PNG file with 16 bits
- **THEN** the file SHALL contain tones between those that 8 bits can store

### Requirement: Color Profile in Exports

Every export SHALL contain the profile of its color space: sRGB, Display P3, Adobe RGB, or
ProPhoto RGB. The default SHALL be sRGB.

#### Scenario: Photo in Adobe RGB, export in sRGB
- **WHEN** a user exports a photo in Adobe RGB with the default settings
- **THEN** its colors SHALL be converted to sRGB and look the same

### Requirement: TIFF Export

The user SHALL be able to export TIFF files with 8 or 16 bits per channel, with metadata.

#### Scenario: 16-bit TIFF
- **WHEN** a user exports to a file with the extension `.tif`
- **THEN** it SHALL have the chosen bits per channel, the color profile, and the camera data

### Requirement: Batch Export

The system SHALL support exporting multiple selected photos from the Library
module to a chosen destination folder using a selected preset. Each photo
SHALL be exported as a background task with progress reporting.

#### Scenario: Mass export selected photos
- **WHEN** a user selects 10 photos in the Library and chooses Export with
  the "Web" preset to a folder
- **THEN** all 10 photos SHALL be exported as 2048px JPEG q85 sRGB files
- **THEN** progress SHALL be visible in the status bar
- **THEN** existing files SHALL be handled according to the overwrite policy

### Requirement: Export the JPEG of a Pair

Users SHALL be able to export the JPEG of RAW and JPEG pairs instead of the edited RAW photo. It SHALL have no edits, but
the metadata of the photo and all other export settings. Export presets SHALL contain this choice.

#### Scenario: Pairs and other photos
- **WHEN** a user exports the JPEG of pairs, and the queue also contains other photos
- **THEN** the other photos SHALL be exported with their edits

#### Scenario: JPEG to export is missing
- **WHEN** the JPEG file cannot be read
- **THEN** the export of this photo SHALL fail with a message, and SHALL NOT use the RAW photo instead

#### Scenario: Copies of originals
- **WHEN** the export format is DNG
- **THEN** the system SHALL copy the RAW file

### Requirement: Consistent Export Metadata

Metadata in an exported file SHALL NOT contradict the catalog, and SHALL NOT contain excluded values
in any format. This includes metadata blocks inside of the EXIF data of the original.

#### Scenario: Location in several places
- **WHEN** a RAW file has a location in EXIF data and in XMP, and a user excludes the location
- **THEN** the exported file SHALL contain neither of them

#### Scenario: Changed creator
- **WHEN** the catalog has another creator than the EXIF data of the original
- **THEN** the exported file SHALL only contain the creator of the catalog

#### Scenario: Copy of the original
- **WHEN** a user chooses an export format that copies the original
- **THEN** the system SHALL say that the copy keeps all of its metadata

### Requirement: Keep the Export Queue

The system SHALL keep queued photos that are not exported yet when the application closes, with the
reason if they failed. It SHALL NOT start an export by itself.

#### Scenario: Continue after a restart
- **WHEN** an export was stopped and the user starts the application again
- **THEN** the system SHALL show how many photos are left and offer to continue
- **THEN** continuing SHALL export only these photos, with the names they would have had

#### Scenario: Application ended unexpectedly
- **WHEN** the application ends during an export without being closed
- **THEN** the photos without a file SHALL be in the queue after the next start
- **THEN** the destination SHALL NOT contain an incomplete file under the name of a photo

#### Scenario: Photo removed
- **WHEN** a queued photo is not in the library any more
- **THEN** it SHALL NOT be in the queue

### Requirement: Close during an Export

The system SHALL ask what to do when the user closes the application during an export.

#### Scenario: Stop
- **WHEN** the user chooses to stop
- **THEN** the current photo SHALL be finished, the application SHALL close, and the other photos
  SHALL stay in the queue

#### Scenario: Finish first
- **WHEN** the user chooses to finish the export
- **THEN** the system SHALL show the progress and close the application after the last photo

### Requirement: Unsuitable Export Profiles

The system SHALL refuse ICC files that are damaged, neither for RGB nor for CMYK, or without a
conversion to their colors when the user chooses them. If the file cannot be read when an export
starts, the system SHALL name it and SHALL NOT export any photo.

#### Scenario: Profile for gray
- **WHEN** a user chooses a profile for gray
- **THEN** the system SHALL explain that only RGB and CMYK profiles are supported
- **AND** the previous color space SHALL stay selected

#### Scenario: Profile was deleted
- **WHEN** a user starts an export and the chosen ICC file does not exist anymore
- **THEN** the system SHALL show an error with the path of the file

#### Scenario: Format without CMYK
- **WHEN** a user starts an export with a CMYK profile as PNG, WebP, or AVIF
- **THEN** the system SHALL tell to choose JPEG or TIFF, and SHALL NOT export any photo

### Requirement: Black Point Compensation

Exports with an ICC profile of the user SHALL have a switch for black point compensation, which is on
at first. With it, black SHALL become the darkest color of the printer, and white SHALL stay the same.

#### Scenario: Shadows on matte paper
- **WHEN** a user exports a photo with details in very dark shadows, and the switch is on
- **THEN** the details SHALL have different colors in the file

### Requirement: Files with a High Dynamic Range

JPEG and AVIF exports SHALL be able to contain highlights that are brighter than white. This SHALL
be part of export presets, and off by default. Resizing, sharpening, and watermarks SHALL work as in
other exports.

#### Scenario: JPEG
- **WHEN** the user exports a JPEG file with HDR
- **THEN** apps without HDR SHALL show the same photo as in an export without HDR
- **THEN** apps with HDR SHALL show the brighter highlights

#### Scenario: AVIF
- **WHEN** the user exports an AVIF file with HDR
- **THEN** it SHALL contain HDR10 with 10 bits per channel in Rec. 2020

#### Scenario: Format without HDR
- **WHEN** the user chooses another format, or an own ICC profile for JPEG
- **THEN** the file SHALL be written without HDR

### Requirement: Colors of Resized Exports

Resizing SHALL NOT change colors that are outside of sRGB.

#### Scenario: Small file in Display P3
- **WHEN** a photo with saturated colors is exported in Display P3 with a smaller size
- **THEN** its colors SHALL be the same as in the full size

### Requirement: Capture Time Export Preservation

When capture metadata is included, export SHALL write the effective local capture time and its
known numeric offset without inventing zone information. Lumenark XMP output SHALL preserve
additional details needed for a lossless Lumenark round-trip.

#### Scenario: Known offset
- **WHEN** a photo with an effective local time and numeric offset is exported with capture metadata
- **THEN** existing supported EXIF offset fields and XMP fields SHALL contain that same local reading and offset
- **THEN** the instant represented by the export SHALL match the catalog value

#### Scenario: Missing EXIF offset field
- **WHEN** the source EXIF has no offset field to replace safely in place
- **THEN** the export SHALL NOT move manufacturer-note data to add one
- **THEN** XMP SHALL still contain the numeric offset and Lumenark details

#### Scenario: Unknown offset
- **WHEN** a photo with an unknown offset is exported
- **THEN** the export SHALL leave the offset unknown or omit it as the format permits
- **THEN** it SHALL NOT write UTC or the host machine's offset as a substitute

#### Scenario: Lumenark details round-trip
- **WHEN** a Lumenark XMP sidecar or export contains zone, provenance, or original-value details
- **THEN** a versioned Lumenark extension SHALL preserve those details alongside standard date fields
- **THEN** stale or malformed extension details SHALL NOT override a disagreeing standard date

#### Scenario: Edited value
- **WHEN** a user moves, aligns, or changes the offset of a capture time and exports the photo
- **THEN** the export SHALL contain the edited effective value
- **THEN** the original file SHALL remain byte-identical

#### Scenario: Estimated value
- **WHEN** an estimated or file-modification value, including a user-edited offset, is exported
- **THEN** XMP SHALL carry the value, details, and an explicit estimated flag
- **THEN** EXIF capture-date fields SHALL NOT present the value as camera-known
- **THEN** reimport SHALL preserve the estimated state

#### Scenario: DNG copy
- **WHEN** a DNG export is a copy of the original
- **THEN** its capture metadata and content SHALL remain byte-identical to the source

### Requirement: Custom Metadata Export

The system SHALL support exporting all, none, or an explicitly selected set of custom
metadata fields. Export SHALL NOT modify original image files and SHALL preserve the variant scope
of custom values.

#### Scenario: Export selection
- **WHEN** a user chooses all, none, or selected custom fields for an export
- **THEN** only the chosen custom values SHALL be written to supported metadata destinations
- **THEN** unselected custom values SHALL NOT be emitted into a newly generated embedded export

#### Scenario: Unknown source properties
- **WHEN** an existing sidecar is updated after an export/metadata choice
- **THEN** unknown source XMP properties SHALL be preserved and only explicitly mapped properties SHALL change
- **WHEN** a new embedded export is generated
- **THEN** unknown source XMP SHALL NOT be copied, preserving the existing metadata-stripping privacy rule

#### Scenario: Virtual-copy export
- **WHEN** a virtual copy with a different custom value is exported
- **THEN** the exported metadata SHALL describe that variant
- **THEN** another variant's value SHALL NOT be substituted silently

#### Scenario: All none and selected custom fields
- **WHEN** metadata choice is All
- **THEN** every present custom value SHALL be emitted, including intentional empty strings
- **WHEN** metadata choice is None
- **THEN** no custom definition or value SHALL be emitted
- **WHEN** metadata choice is Custom
- **THEN** only enabled fields whose stable IDs are selected SHALL be emitted
- **THEN** unknown values and unselected stable IDs SHALL NOT be emitted

#### Scenario: Original-copy export
- **WHEN** export format is DNG or another original-copy path
- **THEN** source and destination bytes SHALL be identical regardless of metadata selection
- **THEN** custom metadata choices SHALL NOT rewrite the copy or the original

### Requirement: Publish to a Gallery

While the owner of a Hub is connected, the Export module SHALL offer a gallery as a destination, instead of files or in
addition to them. Published photos SHALL go through the same steps as exported files, with the edits, size, output sharpening,
metadata, and watermark. They SHALL be reduced JPEG or WebP pictures in sRGB, with a size and quality of their own.
Originals SHALL NOT be sent to a gallery.

#### Scenario: Watermark of the project
- **WHEN** a user publishes photos from a project with a watermark
- **THEN** the published photos SHALL have this watermark

#### Scenario: No watermark
- **WHEN** neither the project nor the settings have a watermark
- **THEN** the photos SHALL be published without one
- **AND** the dialog SHALL have said so before

#### Scenario: Files and gallery
- **WHEN** a user exports TIFF files and publishes the same photos
- **THEN** the files SHALL be TIFF, and the gallery SHALL get JPEG or WebP

#### Scenario: Photo is too large
- **WHEN** an encoded photo is larger than the Hub accepts
- **THEN** it SHALL be reported with the reason and what to change
- **AND** the other photos SHALL still be published

### Requirement: Permissions of a Gallery

Before a gallery is created, the application SHALL ask what visitors may do: "View", "Comment", or "Comment and rate".
Each one includes those before it, and rating includes stars and color marks. Visitors SHALL NOT be able to edit. It SHALL also ask which of these come back into Lumenark, and when the link ends. The user SHALL be
able to change the permissions and the end later, and to end the link at once.

#### Scenario: View only
- **WHEN** a user chooses that visitors may only view
- **THEN** the choices for what comes back SHALL be disabled

#### Scenario: Comments but no ratings come back
- **WHEN** visitors may comment and rate, and the user only brings back comments
- **THEN** ratings of visitors SHALL NOT be shown on the photos in the Library

#### Scenario: End of the link
- **WHEN** a user creates a gallery
- **THEN** it SHALL have an end, with 30 days as the suggestion

#### Scenario: End the link now
- **WHEN** a user ends the link of a gallery
- **THEN** visitors SHALL NOT be able to open it any more
- **AND** feedback that was received SHALL stay in the Library

### Requirement: Metadata of a Gallery

The user SHALL choose which metadata visitors see. Metadata that is not chosen SHALL NOT be sent. The location SHALL be off
for each new gallery, no matter what was chosen for the last one.

#### Scenario: Location is off
- **WHEN** a user publishes a photo with a location and does not turn the location on
- **THEN** neither the request nor the published file SHALL contain it

### Requirement: Publishing in the Background

Publishing SHALL run in the background with progress, and SHALL be able to be canceled. It SHALL continue after a lost
connection, after a restart, and when the Hub limits the number of requests. The link SHALL only be created after the
photos were sent.

#### Scenario: Hub limits requests
- **WHEN** the Hub answers that there were too many requests
- **THEN** the application SHALL wait and continue, and show that it waits
- **AND** no photo SHALL count as failed because of it

#### Scenario: Restart
- **WHEN** the application is closed while photos are published, and started again
- **THEN** the remaining photos SHALL be published

#### Scenario: Finished
- **WHEN** all photos were sent
- **THEN** the user SHALL be able to copy and open the link, also later

#### Scenario: Publish a photo again
- **WHEN** a user publishes a photo in a gallery that already has it
- **THEN** its picture SHALL be replaced, and the feedback SHALL be kept

### Requirement: Comment Metadata in Exports

The system SHALL offer active photo comments as an independent embedded-XMP metadata choice.
All SHALL include them, None SHALL exclude them, and Custom SHALL provide a Comments checkbox.
Deletion tombstones SHALL NOT be exported. Exporting comments SHALL NOT change the catalog or the
original file, and DNG/original-copy export SHALL remain byte-identical.

#### Scenario: Comments travel
- **WHEN** a user exports a commented photo with metadata All or Custom Comments enabled
- **THEN** the exported XMP SHALL contain every active comment with its author, body, ID, and revision
- **THEN** importing that export as a new photo SHALL restore the active thread

#### Scenario: Comments excluded
- **WHEN** a user exports with metadata None or Custom Comments disabled
- **THEN** the exported file SHALL NOT contain the Lumenark comment envelope
- **THEN** the catalog thread SHALL remain unchanged

#### Scenario: Deleted comments stay private
- **WHEN** a thread contains deletion tombstones
- **THEN** exported XMP SHALL contain only active comments
- **THEN** sidecar synchronization SHALL retain the tombstones separately

### Requirement: Export into a Project Folder

If photos are exported from a project that has a folder on disk, the system SHALL suggest its folder for exports. A folder
that the user chooses for this export, or that an export preset contains, SHALL be used instead. The system SHALL show the
destination before the export starts. The suggestion SHALL NOT change what is suggested for exports outside of the project.

#### Scenario: Export from a project
- **WHEN** a user exports photos from a project with a folder on disk, and the export preset contains no destination
- **THEN** the files SHALL be written to the folder for exports of the project

#### Scenario: Preset with a folder
- **WHEN** the chosen export preset contains a folder
- **THEN** the files SHALL be written to the folder of the preset

#### Scenario: Structure of the library
- **WHEN** a user keeps the structure of the library in an export from the project
- **THEN** the subfolders SHALL be created inside of the folder for exports of the project

#### Scenario: Photos of several projects
- **WHEN** the queue contains photos of several projects
- **THEN** the project of the first photo SHALL decide the destination, as it does for the watermark
- **THEN** the system SHALL say so when a photo of another project is added

#### Scenario: Continue after a restart
- **WHEN** a user continues an export from the project after restarting the application
- **THEN** the remaining files SHALL be written to the same destination as the first ones
