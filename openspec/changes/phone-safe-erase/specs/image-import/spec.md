# Delta: Image Import

## MODIFIED Requirements

### Requirement: Import from Camera

The system SHALL import images from cameras, phones, and memory cards. Cameras and phones
SHALL be accessed directly via USB with PTP or MTP. Memory cards, and cameras that
appear as a drive, SHALL be recognized by their `DCIM` folder.

The files SHALL always be transferred to a folder on disk that the user gives for the
import. A catalog entry SHALL NOT refer to a file on a camera or memory card.

#### Scenario: Eject not offered for USB cameras and phones
- **WHEN** the source is a camera or phone connected via USB (MTP/PTP)
- **THEN** the option to eject SHALL NOT be offered, because the device does not
  appear as a drive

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
