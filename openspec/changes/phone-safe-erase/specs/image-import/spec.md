# Delta: Image Import

## MODIFIED Requirements

### Requirement: Import from Camera

The system SHALL import images from cameras, phones, and memory cards. Cameras and phones
SHALL be accessed directly via USB with PTP or MTP. Memory cards, and cameras that
appear as a drive, SHALL be recognized by their `DCIM` folder.

The files SHALL always be transferred to a folder on disk that the user gives for the
import. A catalog entry SHALL NOT refer to a file on a camera or memory card.

#### Scenario: Eject memory card after import
- **WHEN** the source is a memory card or camera that appears as a drive, and the user
  has chosen to eject it after the import
- **THEN** the system SHALL eject every memory card of the source once the import has
  handled all files, including any removal or erasure of source files
- **THEN** the card reader SHALL stay usable for the next card
- **THEN** the summary of the import SHALL say that the card can be removed

#### Scenario: Memory card cannot be ejected
- **WHEN** ejecting fails, for example because another program uses the card, or the drive
  has photos of the library on it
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

#### Scenario: Erase card after import
- **WHEN** the source is a camera or memory card, every photo on it was imported, and
  the user has chosen to erase the whole card
- **THEN** the system SHALL ask for confirmation, naming the card and the number of
  files that will be erased, before the import starts
- **THEN** after all files are transferred and verified, the system SHALL delete every
  file on the card: all files in `DCIM` (and `PRIVATE` for cameras that store videos
  there) on a drive, or every object on every storage of a USB camera
- **THEN** erased files SHALL NOT be recoverable through the application

#### Scenario: Erase on a phone deletes only imported photos
- **WHEN** the source is a phone connected via USB (MTP/PTP), and the user has chosen
  to erase after the import
- **THEN** the system SHALL delete only the files that were imported during this job,
  by their object handles
- **THEN** the system SHALL NOT delete any other data on the phone, including apps,
  documents, downloads, messages, and system files
- **THEN** the system SHALL NOT issue a delete-all or format command to the phone
- **THEN** the confirmation dialog SHALL state that only the imported photos will be
  erased and nothing else on the phone will be touched

#### Scenario: Erase card not offered when photos were not imported
- **WHEN** the source is a memory card or camera, and any photo on it was skipped,
  failed, or left out of the import
- **THEN** the option to erase the whole card SHALL be disabled, with a hint explaining
  why
- **WHEN** the source is a phone connected via USB (MTP/PTP)
- **THEN** the option to erase SHALL always be available, because only imported photos
  are deleted and there is no risk to other data on the phone
