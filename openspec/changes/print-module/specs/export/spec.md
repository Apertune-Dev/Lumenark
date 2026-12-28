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
layout computation SHALL be pure geometry, independent of rendering.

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

#### Scenario: Photo larger than the page
- **WHEN** a photo's aspect ratio does not fit the printable area at any rotation
- **THEN** the photo SHALL be scaled down to fit; it SHALL NOT be cropped or enlarged beyond the printable area

### Requirement: Print Color Management

Printing SHALL use the same color pipeline as export: the output color
SHALL be a standard color space or a user-chosen ICC profile
(`PrinterProfile`) with rendering intent and black point compensation.
Print sharpening SHALL offer the "Print glossy" and "Print matte"
presets with an amount control, applied at the target pixel size after
scaling.

#### Scenario: Print with a printer profile
- **WHEN** a user chooses a printer ICC profile with relative colorimetric intent
- **THEN** each page SHALL be color-converted through that profile before compositing

#### Scenario: Print sharpening for matte paper
- **WHEN** a user enables "Print matte" sharpening at a chosen amount
- **THEN** each photo SHALL receive output sharpening with the matte preset at its printed pixel size

### Requirement: Print to PDF

The system SHALL write composed pages to a PDF file on every platform,
with one PDF page per print page at the correct physical size. This SHALL
work without any printer installed.

#### Scenario: Save as PDF
- **WHEN** a user chooses "Save as PDF" in the Print module
- **THEN** a PDF file SHALL be written with one page per print page
- **AND** each PDF page SHALL have the physical dimensions of the chosen paper size

### Requirement: Direct Print Submission

The system SHALL send composed pages to a printer the operating system
knows. On Linux and macOS, submission SHALL use IPP to the local CUPS
server without linking libcups. On Windows, submission SHALL use the
GDI print API. The submission backend SHALL be behind a platform
abstraction so the layout and rendering code is shared.

#### Scenario: Choose a printer and print
- **WHEN** a user picks a printer from the system printers and clicks Print
- **THEN** the composed pages SHALL be sent to that printer as a print job
- **AND** the job SHALL appear in the system print queue

#### Scenario: No printer available
- **WHEN** the system has no printers
- **THEN** the Print module SHALL still offer "Save as PDF"
- **AND** the printer chooser SHALL explain that no printer was found
