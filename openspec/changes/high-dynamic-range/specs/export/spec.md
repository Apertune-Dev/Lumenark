# Export Spec Changes

## ADDED Requirements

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
