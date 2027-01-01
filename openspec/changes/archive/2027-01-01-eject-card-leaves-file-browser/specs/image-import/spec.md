# Delta for Image Import

## MODIFIED Requirements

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
