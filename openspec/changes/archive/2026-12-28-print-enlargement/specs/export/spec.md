# Delta: Export

## ADDED Requirements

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
