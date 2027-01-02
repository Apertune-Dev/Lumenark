# Delta: Export

## ADDED Requirements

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
