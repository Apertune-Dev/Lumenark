# Export Spec Changes

## ADDED Requirements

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
