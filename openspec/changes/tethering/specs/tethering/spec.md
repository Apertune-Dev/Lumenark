## MODIFIED Requirements

### Requirement: Camera Detection

On Linux and macOS, the system SHALL detect cameras connected via USB using libgphoto2 while a session
is open, and offer to connect them. If libgphoto2 is not installed, the system SHALL explain how to
install it, and everything else SHALL keep working.

#### Scenario: Camera connected
- **WHEN** a session is open, and a supported camera is connected via USB and powered on
- **THEN** it SHALL appear in the tethering panel within 3 seconds
- **THEN** its model name and firmware SHALL be displayed once the user has connected it

#### Scenario: Library missing
- **WHEN** the user opens the dialog for a session and libgphoto2 is not installed
- **THEN** the dialog SHALL say so and name the package to install
- **THEN** checking again SHALL NOT need a restart of the app

#### Scenario: Camera unplugged
- **WHEN** a connected camera is unplugged
- **THEN** it SHALL disappear from the panel with a message
- **THEN** the session and its other cameras SHALL continue

### Requirement: Session Folder

The system SHALL support a "session" concept: a designated folder where all
tethered captures are stored, optionally with subfolder organization by
hour or shot number.

#### Scenario: New session
- **WHEN** a user starts a new tethering session named "Product Shoot 2025-01"
- **THEN** a session folder SHALL be created
- **THEN** all captures SHALL be saved there and imported into the catalog

#### Scenario: Continuing a session
- **WHEN** a user starts a session with the name of an existing one
- **THEN** new captures SHALL be saved next to the old ones
- **THEN** no file SHALL be replaced

#### Scenario: Ending while a photo is taken
- **WHEN** the user ends the session or closes the app right after a capture
- **THEN** the photo SHALL still be saved and imported

### Requirement: Next-Capture Adjustments

The system SHALL support applying a develop preset, the adjustments of the previous photo, and keywords
to new captures. They SHALL be changeable during a session, and apply until they are changed again.

#### Scenario: Auto-apply preset on capture
- **WHEN** a user chooses the preset "Studio Base" for the next photos
- **THEN** the next captured image SHALL have that preset applied on import

## ADDED Requirements

### Requirement: Alternative to Tethering

The system SHALL offer to import new photos of a watched folder next to tethering. On Windows, where
tethering is not available, it SHALL be the only choice.

#### Scenario: Windows
- **WHEN** the app runs on Windows
- **THEN** it SHALL offer to watch a folder, and SHALL NOT show controls for tethering
